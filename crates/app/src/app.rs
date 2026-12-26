//! Root view: owns Settings and the open Workspace and switches between screens.

use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    Context, Entity, FocusHandle, Focusable, FontWeight, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, Render, Subscription, Task, Window, actions, div, prelude::*,
};
use gpui_component::{ActiveTheme, Theme, TitleBar};
use kiln_core::settings::{Side, ThemeChoice};
use kiln_core::ui_state::{
    DiffSidebarState, PanelWidths, SidebarState, WindowState, load_panel_order,
};
use kiln_core::{Dirs, Settings, Workspace};

use crate::background;
use crate::bar_menu::BarMenu;
use crate::diff_sidebar::{DiffSidebar, ToggleDiffPanel};
use crate::first_run::{FirstRunView, Opened};
use crate::ghosts_panel::GhostsPanel;
use crate::motion::settle;
use crate::notifications::watch_input;
use crate::panel_sides::{Column, Panel, opening_order};
use crate::restore_bar::RestoreBar;
use crate::session_bar::SessionBar;
use crate::settings_view::SettingsView;
use crate::sidebar::{FocusFilter, FocusQuickCreate, FocusTarget, TicketsSidebar, ToggleSidebar};
use crate::terminal_area::TerminalArea;
use crate::terminal_view::TerminalFontSize;
use crate::terminal_window::TerminalWindow;
use crate::todo_panel::TodoPanel;
use crate::tokens::{space, text};
use crate::toolbar::COMPACT_BELOW;
use crate::top_bar;
use crate::ui::{paint_probe, screen};
use crate::window_state;
use crate::writes::{QUIT_LIMIT, Writes};
use kiln_core::windows::MAIN_WINDOW;

mod panels;
mod settings_flow;
mod side_panels;
mod terminals;

use panels::{Drag, slot};

actions!(kiln, [OpenSettings]);

/// The window is written this long after it last moved or was resized.
const WINDOW_SAVE_AFTER: std::time::Duration = std::time::Duration::from_millis(500);
/// Room a divider stretches into past its least or greatest width.
pub(crate) const DIVIDER_STRETCH: f32 = 96.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScreenKind {
    FirstRun,
    Main,
    Settings,
}

pub struct AppView {
    dirs: Dirs,
    pub(crate) settings: Settings,
    workspace: Option<Workspace>,
    screen: ScreenKind,
    first_run: Entity<FirstRunView>,
    settings_view: Option<Entity<SettingsView>>,
    pub(crate) terminals: Option<Entity<TerminalArea>>,
    pub(crate) main_terminals: Option<Entity<TerminalWindow>>,
    pub(crate) top_drag: Option<top_bar::Drag>,
    pub(crate) top_focus: Vec<FocusHandle>,
    pub(crate) bar_menu: Entity<BarMenu>,
    pub(crate) top_bounds: Rc<RefCell<HashMap<top_bar::TopItem, gpui::Bounds<gpui::Pixels>>>>,
    #[cfg(test)]
    pub(crate) renders: usize,
    session_bar: Option<Entity<SessionBar>>,
    restore_bar: Option<Entity<RestoreBar>>,
    /// Only while Settings has Tickets on.
    sidebar: Option<Entity<TicketsSidebar>>,
    pub(crate) todo_panel: Option<Entity<TodoPanel>>,
    todo_subs: Option<[Subscription; 2]>,
    /// Not remembered: the Todo panel starts closed.
    todo_open: bool,
    ghosts_panel: Option<Entity<GhostsPanel>>,
    ghosts_subs: Option<[Subscription; 2]>,
    /// Not remembered: the Ghosts panel starts closed.
    ghosts_open: bool,
    /// The Workspace the diff panel, Todo panel and ticket sidebar were made for.
    sidebar_root: Option<PathBuf>,
    sidebar_state: SidebarState,
    diff_panel: Option<Entity<DiffSidebar>>,
    diff_sub: Option<Subscription>,
    diff_state: DiffSidebarState,
    panel_widths: PanelWidths,
    drag: Option<Drag>,
    handle_focus: [FocusHandle; 4],
    /// Tickets, diff, Todo and Ghosts, the one opened longest ago first.
    panel_order: Vec<Panel>,
    /// What holds each of them, by [`slot`], to see whether one that gives way has the keyboard.
    panel_focus: [FocusHandle; 4],
    /// The panels drawn last.
    drawn_panels: Vec<Panel>,
    /// The main window's width as last drawn; endless before that.
    window_width: f32,
    /// The Session bar's width as last drawn.
    bar_width: Rc<Cell<f32>>,
    panel_sub: Option<Subscription>,
    area_sub: Option<Subscription>,
    /// The main window as last seen, until it is written.
    window_state: Option<WindowState>,
    window_save: Task<()>,
    focus: FocusHandle,
    /// Writes of the settings file from outside the Settings page.
    writes: Writes,
    _quit: Subscription,
    _window_subs: [Subscription; 5],
    _subs: Vec<Subscription>,
    /// Shells are being looked at before the window closes.
    pub(crate) closing_window: bool,
}

impl AppView {
    /// At `let living = background::take_area(cx);`: The terminals that went on without a window,
    /// if Kiln had none (ADR-0016).
    ///
    /// At `let area = area.read(cx);`: What the terminals already run in wins over a file that no
    /// longer reads.
    ///
    /// At `_quit: cx.on_app_quit(|this: &mut Self, _|`: Quitting waits for a write of the settings
    /// still queued.
    pub fn new(dirs: Dirs, window: &mut Window, cx: &mut Context<Self>) -> Self {
        background::register(dirs.clone(), window, cx.weak_entity(), cx);
        let living = background::take_area(cx);
        let (mut settings, mut notice) = match Settings::load_from(&dirs) {
            Ok(s) => (s, None),
            Err(e) => (
                Settings::default(),
                Some(format!("Could not read settings: {e}")),
            ),
        };
        let mut workspace = None;
        if let Some(area) = &living {
            let area = area.read(cx);
            workspace = area.workspace().cloned();
            if notice.take().is_some()
                && let Some(kept) = area.settings()
            {
                settings = kept;
            }
        }
        cx.set_global(TerminalFontSize(settings.terminal_font_size));
        crate::terminal_area::apply_shortcuts(cx, &settings.shortcuts);
        if settings.theme != ThemeChoice::System {
            crate::tokens::apply_theme(settings.theme, cx);
        }
        if workspace.is_none()
            && let Some(path) = &settings.workspace_path
        {
            match Workspace::open(path) {
                Ok(ws) => workspace = Some(ws),
                Err(e) => {
                    notice = Some(format!(
                        "The saved Workspace ({}) could not be opened: {e}",
                        path.display()
                    ));
                }
            }
        }
        let first_run = cx.new(|cx| FirstRunView::new(&settings.id_prefix, notice, window, cx));
        let sub = cx.subscribe_in(&first_run, window, |this, _, ev: &Opened, window, cx| {
            this.workspace_opened(ev.0.clone(), window, cx);
        });
        let screen = if workspace.is_some() {
            ScreenKind::Main
        } else {
            ScreenKind::FirstRun
        };
        let mut seen = window.appearance();
        let bar_menu = cx.new(BarMenu::new);
        let window_subs = [
            cx.subscribe_in(&bar_menu, window, |this, _, entry, window, cx| {
                this.choose_bar_entry(entry.clone(), window, cx);
            }),
            cx.observe_window_bounds(window, Self::window_moved),
            // gpui also calls this once as the window opens, where nothing has changed.
            cx.observe_window_appearance(window, move |this: &mut Self, window, cx| {
                let changed = std::mem::replace(&mut seen, window.appearance()) != seen;
                if changed && this.settings.theme == ThemeChoice::System {
                    Theme::sync_system_appearance(Some(window), cx);
                }
            }),
            cx.observe_window_activation(window, |this: &mut Self, window, cx| {
                if !window.is_window_active() {
                    this.top_abandon(cx);
                }
            }),
            cx.on_app_quit(|this: &mut Self, _| {
                this.save_window_state();
                std::future::ready(())
            }),
        ];
        crate::phone::sync(&dirs, &mut settings, cx);
        let sidebar_state = SidebarState::load(&dirs);
        let diff_state = DiffSidebarState::load(&dirs);
        let panel_order = opening_order(&load_panel_order(&dirs));
        let panel_widths = PanelWidths::load(&dirs);
        let mut this = Self {
            dirs,
            settings,
            workspace,
            screen,
            first_run,
            settings_view: None,
            terminals: None,
            main_terminals: None,
            session_bar: None,
            restore_bar: None,
            sidebar: None,
            todo_panel: None,
            top_drag: None,
            top_focus: top_bar::TOP_ITEMS
                .iter()
                .map(|_| cx.focus_handle().tab_index(0).tab_stop(true))
                .collect(),
            bar_menu,
            top_bounds: Default::default(),
            #[cfg(test)]
            renders: 0,
            todo_subs: None,
            todo_open: false,
            ghosts_panel: None,
            ghosts_subs: None,
            ghosts_open: false,
            sidebar_root: None,
            sidebar_state,
            diff_panel: None,
            diff_sub: None,
            diff_state,
            panel_widths,
            drag: None,
            handle_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            panel_order,
            panel_focus: std::array::from_fn(|_| cx.focus_handle()),
            drawn_panels: Vec::new(),
            window_width: f32::INFINITY,
            bar_width: Rc::new(Cell::new(0.0)),
            panel_sub: None,
            area_sub: None,
            window_state: None,
            window_save: Task::ready(()),
            focus: cx.focus_handle(),
            writes: Writes::default(),
            _quit: cx.on_app_quit(|this: &mut Self, _| {
                this.writes.drain(QUIT_LIMIT);
                std::future::ready(())
            }),
            _window_subs: window_subs,
            _subs: vec![sub],
            closing_window: false,
        };
        let reattach = living.is_some();
        if let Some(area) = living {
            this.attach_terminals(area, window, cx);
        }
        this.ensure_terminals(window, cx);
        this.ensure_sidebar(window, cx);
        if reattach && let Some(area) = &this.terminals {
            area.update(cx, |a, acx| a.leave_background(acx));
        }
        this
    }

    /// At `self.window_save = cx.spawn(async move |this, cx|`: Replacing the task cancels the one
    /// waiting.
    fn window_moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_state = Some(window_state::current(window, cx));
        self.window_save = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WINDOW_SAVE_AFTER).await;
            let _ = this.update(cx, |this, _| this.save_window_state());
        });
    }

    /// At `let _ = state.save(&self.dirs);`: A convenience only: a failed write loses the
    /// remembered window.
    fn save_window_state(&mut self) {
        if let Some(state) = self.window_state.take() {
            let _ = state.save(&self.dirs);
        }
    }

    /// The active terminal takes the keyboard, or the window itself when there is none.
    fn focus_terminal(&self, window: &mut Window, cx: &mut Context<Self>) {
        let terminal = self.terminals.as_ref().and_then(|a| {
            let a = a.read(cx);
            a.view(a.active_terminal(MAIN_WINDOW)?).cloned()
        });
        match terminal {
            Some(view) => window.focus(&view.focus_handle(cx), cx),
            None => window.focus(&self.focus, cx),
        }
    }

    /// The main window's view (its cards popover is reachable through it).
    #[cfg(test)]
    pub fn session_bar(&self) -> Option<&Entity<SessionBar>> {
        self.session_bar.as_ref()
    }

    pub fn main_window(&self) -> Option<&Entity<TerminalWindow>> {
        self.main_terminals.as_ref()
    }

    pub fn terminals(&self) -> Option<&Entity<TerminalArea>> {
        self.terminals.as_ref()
    }

    pub fn screen(&self) -> ScreenKind {
        self.screen
    }

    pub fn workspace(&self) -> Option<&Workspace> {
        self.workspace.as_ref()
    }

    pub fn settings_view(&self) -> Option<&Entity<SettingsView>> {
        self.settings_view.as_ref()
    }

    /// Make `ws` the current Workspace: save its path to Settings and show the main screen.
    pub fn workspace_opened(&mut self, ws: Workspace, window: &mut Window, cx: &mut Context<Self>) {
        let mut next = self.settings.clone();
        next.workspace_path = Some(ws.root().to_path_buf());
        next.id_prefix = ws.prefix().to_string();
        if let Err(e) = next.save_to(&self.dirs) {
            let msg = format!("Could not save settings: {e}");
            self.first_run.update(cx, |v, cx| v.set_error(msg, cx));
            return;
        }
        self.settings = next;
        self.workspace = Some(ws);
        self.screen = ScreenKind::Main;
        self.ensure_terminals(window, cx);
        self.ensure_sidebar(window, cx);
        cx.notify();
    }

    /// Whether the app may quit now; unsaved File tabs and running work ask first.
    ///
    /// At `if !quit && area.read(cx).asking_to_quit()`: The question is above the terminals.
    pub fn confirm_quit(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(area) = self.terminals.clone() else {
            return true;
        };
        let quit = area.update(cx, |a, cx| a.confirm_quit(cx));
        if !quit && area.read(cx).asking_to_quit() {
            self.show_main(cx);
        }
        quit
    }

    pub(crate) fn show_main(&mut self, cx: &mut Context<Self>) {
        self.screen = ScreenKind::Main;
        cx.notify();
    }

    /// Lets the window go and Kiln go on: what only this view holds is written out, and the
    /// terminals move to [`background`].
    pub(crate) fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(area) = self.terminals.clone() else {
            return;
        };
        self.window_state = Some(window_state::current(window, cx));
        self.save_window_state();
        self.writes.drain(QUIT_LIMIT);
        if let Some(sidebar) = &self.sidebar {
            sidebar.read(cx).drain_writes();
        }
        if let Some(todo) = &self.todo_panel {
            todo.read(cx).drain_writes();
        }
        area.update(cx, |a, acx| {
            a.enter_background(acx);
            a.announce_background(acx);
        });
        background::keep_area(area, cx);
    }
}

impl Focusable for AppView {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for AppView {
    /// At `.occlude()`: Keeps clicks here from moving the window.
    ///
    /// At `.on_close_window`: Linux draws this button itself and skips `on_window_should_close`.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        if self.screen == ScreenKind::FirstRun && !self.focus.contains_focused(window, cx) {
            // Let first-run inputs take focus themselves; only claim it when nothing has it.
            if window.focused(cx).is_none() {
                window.focus(&self.focus, cx);
            }
        }
        let stretches = [Panel::Tickets, Panel::Diff, Panel::Todo, Panel::Ghosts].map(|panel| {
            let held = self.drag.as_ref().filter(|d| d.panel == panel);
            let over = held.map_or(0.0, |d| d.over);
            settle(("panel-stretch", slot(panel)), over, window, cx)
        });
        self.window_width = window.viewport_size().width.as_f32();
        let columns = self.columns();
        let drawn: Vec<Panel> = columns.all().map(|c| c.panel).collect();
        let gave_way = self.drawn_panels.iter().any(|&p| {
            !drawn.contains(&p)
                && p != Panel::Sessions
                && (self.panel_focus[slot(p)].contains_focused(window, cx)
                    || self.handle_focus[slot(p)].is_focused(window))
        });
        if gave_way {
            self.focus_terminal(window, cx);
        }
        self.drawn_panels = drawn;
        self.sync_visible(&columns, cx);
        let stretch = |list: &[Column], at: usize| {
            let own = |c: &Column| match c.panel {
                Panel::Sessions => 0.0,
                panel => stretches[slot(panel)],
            };
            own(&list[at]) - at.checked_sub(1).map_or(0.0, |outer| own(&list[outer]))
        };
        let mut heading = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(space::MD)
            .text_size(text::SMALL)
            .child(div().font_weight(FontWeight::BOLD).child("Kiln"));
        let mut actions = None;
        let body = match self.screen {
            ScreenKind::FirstRun => div().size_full().child(self.first_run.clone()),
            ScreenKind::Settings => {
                let mut d = div().size_full();
                if let Some(v) = &self.settings_view {
                    d = d.child(v.clone());
                }
                d
            }
            ScreenKind::Main => {
                let path = self
                    .workspace
                    .as_ref()
                    .map_or(String::new(), |w| w.root().display().to_string());
                let compact = window.viewport_size().width.as_f32() < COMPACT_BELOW;
                heading = heading.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(cx.theme().muted_foreground)
                        .child(path),
                );
                actions = Some(self.top_actions(&columns, compact, cx));
                let mut body = screen(cx);
                let mut main = div().flex().flex_1().min_h_0();
                for (at, &column) in columns.left.iter().enumerate() {
                    let over = stretch(&columns.left, at);
                    main = main.children(self.column(column, Side::Left, over, cx));
                }
                if let Some(t) = &self.main_terminals {
                    main = main.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .children(self.restore_bar.clone())
                            .child(div().flex_1().min_h_0().child(t.clone())),
                    );
                }
                for (at, &column) in columns.right.iter().enumerate().rev() {
                    let over = stretch(&columns.right, at);
                    main = main.children(self.column(column, Side::Right, over, cx));
                }
                body = body.child(main);
                body.child(paint_probe("main"))
            }
        };
        let root = div()
            .id("kiln-root")
            .key_context("KilnApp")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.open_settings(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .on_action(cx.listener(|this, _: &ToggleDiffPanel, _, cx| this.toggle_diff_panel(cx)))
            .on_action(cx.listener(|this, _: &FocusQuickCreate, _, cx| {
                this.focus_sidebar(FocusTarget::Quick, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusFilter, _, cx| {
                this.focus_sidebar(FocusTarget::Filter, cx);
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, window, cx| {
                this.drag_panel(ev, window, cx);
                this.top_drag_move(ev, None, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    this.end_drag(cx);
                    this.top_release(window, cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseUpEvent, window, cx| {
                    this.top_release_outside(ev, window, cx);
                }),
            )
            .size_full()
            .flex()
            .flex_col()
            .child(
                TitleBar::new()
                    .bg(cx.theme().title_bar)
                    .on_close_window({
                        let view = cx.entity();
                        move |_, window, cx| {
                            if view.update(cx, |v, cx| v.close_main(window, cx)) {
                                window.remove_window();
                            }
                        }
                    })
                    .when(actions.is_some(), |bar| {
                        bar.child(self.with_top_menu(div().absolute().inset_0(), None, cx))
                    })
                    .child(heading)
                    .children(actions),
            )
            .child(div().flex_1().min_h_0().child(body))
            .child(self.bar_menu.clone());
        if self.bar_menu.read(cx).is_open() {
            let settings = self.settings.clone();
            self.bar_menu.update(cx, |menu, _| menu.sync(settings));
        }
        match &self.terminals {
            Some(area) => watch_input(root, area),
            None => root,
        }
    }
}
