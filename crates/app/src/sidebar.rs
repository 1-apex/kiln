//! The ticket sidebar (6.1): a light list of Tickets (Todo, In Progress, Done), a
//! quick-create line and a detail view with short comments. Data comes from the SQLite index
//! (loaded off the UI thread) and is refreshed when the `tickets/` watcher, a poll of Session
//! events or one of our own writes says something changed. All writes go through `kiln-core`.
//! The grouping logic lives in [`crate::tickets_model`].

use crate::motion::busy_after;
use crate::terminal_area::AreaEvent;
use crate::terminal_area::TerminalArea;
use crate::tickets_model::Group;
use crate::tickets_model::Groups;
use crate::tickets_model::Item;
use crate::tickets_model::Snapshot;
use crate::tokens::space;
use crate::tokens::text;
use crate::ui::Pulses;
use crate::ui::paint_probe;
use crate::writes::QUIT_LIMIT;
use crate::writes::Writes;
use detail::Detail;
use gpui::App;
use gpui::Context;
use gpui::Entity;
use gpui::FocusHandle;
use gpui::Focusable;
use gpui::IntoElement;
use gpui::KeyBinding;
use gpui::Pixels;
use gpui::Render;
use gpui::ScrollStrategy;
use gpui::Subscription;
use gpui::UniformListScrollHandle;
use gpui::Window;
use gpui::actions;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::input::Escape as InputEscape;
use gpui_component::input::InputEvent;
use gpui_component::input::InputState;
use kiln_core::Dirs;
use kiln_core::Workspace;
use kiln_core::index::IndexService;
use kiln_core::session::workspace_key_of;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

mod detail;
mod detail_view;
mod edits;
mod list;
mod open;
mod repo;

pub(crate) use open::open_in_default_app;

actions!(
    kiln_sidebar,
    [
        ToggleSidebar,
        FocusQuickCreate,
        FocusFilter,
        ListUp,
        ListDown,
        ListOpen,
        ListBack
    ]
);

/// Key bindings that only apply while the sidebar has focus.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", ListUp, Some("TicketList")),
        KeyBinding::new("down", ListDown, Some("TicketList")),
        KeyBinding::new("enter", ListOpen, Some("TicketList")),
        KeyBinding::new("escape", ListBack, Some("TicketsSidebar")),
    ]);
}

/// Two lines: the ID, then the title.
const ROW_HEIGHT: Pixels = px(44.0);
const COMMENTS_SHOWN: usize = 12;
/// How often the UI checks whether the watcher flagged a change (an atomic read, not file I/O).
const WATCH_CHECK: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusTarget {
    Quick,
    Filter,
    List,
}

pub struct TicketsSidebar {
    ws: Workspace,
    dirs: Dirs,
    ws_key: String,
    area: Entity<TerminalArea>,
    retention_days: u32,
    snapshot: Snapshot,
    groups: Groups,
    items: Vec<Item>,
    collapsed: HashSet<Group>,
    show_all_done: bool,
    selected: Option<String>,
    detail: Option<Detail>,
    quick: Entity<InputState>,
    filter: Entity<InputState>,
    title: Entity<InputState>,
    comment: Entity<InputState>,
    label: Entity<InputState>,
    reason: Entity<InputState>,
    list_focus: FocusHandle,
    scroll: UniformListScrollHandle,
    notice: Option<String>,
    pulses: Pulses,
    writes: Writes,
    /// Reads of the open Ticket's repository and approval started so far.
    ghost_reads: u64,
    loading: bool,
    reload: bool,
    loaded_once: bool,
    scroll_to_selected: bool,
    /// Input values to set at the next render (setting one needs the window).
    pending_values: Vec<(Entity<InputState>, String)>,
    focus_request: Option<FocusTarget>,
    dirty: Arc<AtomicBool>,
    /// Keeps the `tickets/` watcher alive.
    service: Option<IndexService>,
    _subs: Vec<Subscription>,
}

impl TicketsSidebar {
    /// Waits for the writes still queued, before this view is let go.
    pub(crate) fn drain_writes(&self) {
        self.writes.drain(QUIT_LIMIT);
    }

    /// At `subs.push(cx.on_app_quit(|this: &mut Self, _|`: Quitting waits for the Ticket writes
    /// still queued.
    pub fn new(
        ws: Workspace,
        dirs: Dirs,
        area: Entity<TerminalArea>,
        retention_days: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = |window: &mut Window, cx: &mut Context<Self>, hint: &'static str| {
            cx.new(|cx| InputState::new(window, cx).placeholder(hint))
        };
        let quick = input(window, cx, "New ticket title...  #label !high");
        let filter = input(window, cx, "Filter by ID, title or label");
        let title = input(window, cx, "Title");
        let comment = input(window, cx, "Add a comment...");
        let label = input(window, cx, "Add label");
        let reason = input(window, cx, "Close reason (one line)");
        let mut subs = Vec::new();
        for state in [&quick, &filter, &title, &comment, &label, &reason] {
            subs.push(cx.subscribe_in(
                state,
                window,
                |this: &mut Self, input, ev: &InputEvent, _, cx| this.input_event(input, ev, cx),
            ));
        }
        subs.push(cx.subscribe(
            &area,
            |this: &mut Self, area, ev: &AreaEvent, cx| match ev {
                AreaEvent::TicketsChanged => {
                    // An approval of agent-ready changes no Ticket, so the snapshot misses it.
                    this.refresh_ghost(cx);
                    this.refresh(cx);
                }
                AreaEvent::SessionsChanged => {
                    let all = area.read(cx).sessions().to_vec();
                    this.set_sessions(&all, cx);
                }
                AreaEvent::OpenTicket(id) => this.open_detail(id, cx),
                AreaEvent::UsageRead => cx.notify(),
                AreaEvent::ShowDiff
                | AreaEvent::AskingToQuit
                | AreaEvent::ShowCard(_)
                | AreaEvent::ShowSessionCard(_)
                | AreaEvent::FocusSessionBar(_)
                | AreaEvent::OpenStartBox(_)
                | AreaEvent::Folders(_)
                | AreaEvent::StatusBarText(_)
                | AreaEvent::BarChoice(_) => {}
            },
        ));
        subs.push(cx.on_app_quit(|this: &mut Self, _| {
            this.writes.drain(QUIT_LIMIT);
            std::future::ready(())
        }));
        let dirty = Arc::new(AtomicBool::new(false));
        let mut this = Self {
            ws_key: workspace_key_of(&ws),
            ws,
            dirs,
            area,
            retention_days,
            snapshot: Snapshot::default(),
            groups: Groups::default(),
            items: Vec::new(),
            collapsed: HashSet::new(),
            show_all_done: false,
            selected: None,
            detail: None,
            quick,
            filter,
            title,
            comment,
            label,
            reason,
            list_focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            notice: None,
            pulses: Pulses::default(),
            writes: Writes::default(),
            ghost_reads: 0,
            loading: false,
            reload: false,
            loaded_once: false,
            scroll_to_selected: false,
            pending_values: Vec::new(),
            focus_request: None,
            dirty,
            service: None,
            _subs: subs,
        };
        this.start_watching(cx);
        this.refresh(cx);
        this
    }
}

impl Focusable for TicketsSidebar {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.list_focus.clone()
    }
}

impl Render for TicketsSidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for (input, value) in std::mem::take(&mut self.pending_values) {
            input.update(cx, |s, cx| s.set_value(value, window, cx));
        }
        if let Some(target) = self.focus_request.take() {
            match target {
                FocusTarget::Quick => self.quick.update(cx, |s, cx| s.focus(window, cx)),
                FocusTarget::Filter => self.filter.update(cx, |s, cx| s.focus(window, cx)),
                FocusTarget::List => window.focus(&self.list_focus, cx),
            }
        }
        if self.scroll_to_selected && self.detail.is_none() {
            self.scroll_to_selected = false;
            if let Some(sel) = &self.selected
                && let Some(ix) = self
                    .items
                    .iter()
                    .position(|i| matches!(i, Item::Row(r) if r.id.eq_ignore_ascii_case(sel)))
            {
                self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
            }
        }
        let body = if self.detail.is_some() {
            self.render_detail(window, cx)
        } else {
            self.render_list(cx).into_any_element()
        };
        let mut root = div()
            .id("tickets-sidebar")
            .relative()
            .key_context("TicketsSidebar")
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().sidebar)
            .text_color(cx.theme().foreground)
            .on_action(cx.listener(|this, _: &ListBack, _, cx| this.close_detail(cx)))
            .on_action(cx.listener(|this, _: &InputEscape, _, cx| {
                if this.detail.is_some() {
                    this.close_detail(cx);
                } else {
                    this.focus_request = Some(FocusTarget::List);
                    cx.notify();
                }
            }))
            .child(body)
            .child(paint_probe("sidebar"));
        if self.writes.busy() {
            root = root.child(busy_after(
                div()
                    .flex_none()
                    .px(space::SM)
                    .py(space::XS)
                    .text_size(text::SMALL)
                    .text_color(cx.theme().muted_foreground)
                    .child("Saving\u{2026}"),
                "sidebar-saving",
            ));
        }
        if let Some(n) = &self.notice {
            root = root.child(
                div()
                    .flex_none()
                    .px(space::SM)
                    .py(space::XS)
                    .text_size(text::SMALL)
                    .text_color(cx.theme().danger)
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(n.clone()),
            );
        }
        root
    }
}
