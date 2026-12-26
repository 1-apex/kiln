//! Settings screen: sections at the side, a search box on top and a footer that stays on screen.
//! The rows come from the tables in [`registry`].

use std::collections::HashMap;
use std::path::PathBuf;

use gpui::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, Global,
    IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Window, div, prelude::*, px,
};
use gpui_base::ScrollBounce;
use gpui_component::Disableable;
use gpui_component::checkbox::Checkbox;
use gpui_component::input::{Escape, Input, InputState};
use gpui_component::scroll::ScrollableElement;
use kiln_core::kit::AgentUse;
use kiln_core::settings::PanelSides;
use kiln_core::settings::ThemeChoice;
use kiln_core::{Dirs, ReviewerCli, Settings};

use crate::tokens::{HIT_TARGET, space, text};
use crate::top_bar::TopItem;
use crate::ui::{error_text, paint_probe, screen};

mod nav;
mod preview;
mod registry;
mod save;
mod sections;
#[cfg(test)]
mod test_access;

use preview::{PANEL_FROM, Previews};
#[cfg(test)]
use registry::SECTIONS;
use registry::{Errors, Setting};

pub enum SettingsEvent {
    Saved(Box<Settings>),
    Cancelled,
    /// The accounts were changed and written, without Save.
    AccountsChanged {
        accounts: Vec<kiln_core::settings::Account>,
        folder_accounts: std::collections::BTreeMap<String, String>,
        first_account_name: String,
    },
}

impl EventEmitter<SettingsEvent> for SettingsView {}

#[cfg(test)]
pub(crate) fn has_row(key: &str) -> bool {
    registry::shown().any(|(row, _)| row.key == key)
}

/// How many buttons the section list has.
#[cfg(test)]
pub(crate) fn listed_sections() -> usize {
    SECTIONS
        .iter()
        .filter(|s| s.shown().next().is_some())
        .count()
}

/// The section last shown, kept while Kiln runs.
#[derive(Clone, Copy, Default)]
struct ChosenSection(usize);

impl Global for ChosenSection {}

/// Under this window width the list of sections is a row on top.
const NARROW_BELOW: f32 = 820.0;
/// The width of the list of sections at the side.
const LIST_WIDTH: f32 = 200.0;
/// The widest a row gets.
const ROW_WIDTH: f32 = 640.0;

struct PrefixRow {
    prefix: Entity<InputState>,
    template: Entity<InputState>,
}

pub struct SettingsView {
    dirs: Dirs,
    settings: Settings,
    /// What the page would save as it opened; unsaved changes are measured against it.
    baseline: Settings,
    baseline_errors: HashMap<&'static str, Errors>,
    workspace_path: Option<PathBuf>,
    /// Prefix of the open Workspace (read-only here).
    workspace_prefix: String,
    agent: Entity<InputState>,
    retention: Entity<InputState>,
    /// Terminal text size, changed with the minus and plus buttons.
    font_size: u32,
    reviewer_command: Entity<InputState>,
    editor_command: Entity<InputState>,
    review_timeout: Entity<InputState>,
    reviewer: ReviewerCli,
    theme: ThemeChoice,
    shell: Entity<InputState>,
    /// The shells on this PC, looked up once.
    shells: Vec<&'static str>,
    /// The status bar items switched off, in the order of the page.
    status_hidden: Vec<String>,
    status_text: u32,
    top_order: Vec<TopItem>,
    top_hidden: Vec<String>,
    top_reset: bool,
    browser_command: Entity<InputState>,
    result_cards: bool,
    tickets_enabled: bool,
    notifications: bool,
    notify_when_finished: bool,
    claude_scrollback: bool,
    keep_awake: bool,
    phone_on: bool,
    phone_keep_awake: bool,
    /// The kinds of notification switched off.
    phone_notify_off: Vec<String>,
    idle_minutes: Entity<InputState>,
    sounds: bool,
    sound_permission: bool,
    sound_idle: bool,
    sound_finished: bool,
    rows: Vec<PrefixRow>,
    no_comment_repos: Vec<PathBuf>,
    /// Folders still being looked up in git; saving waits for them.
    checking_repos: usize,
    errors: Errors,
    banner: Option<String>,
    keys: sections::shortcuts::Editor,
    panel_sides: PanelSides,
    search: Entity<InputState>,
    /// The search text at the last change, to scroll back to the top when it changes.
    query: SharedString,
    preview: Previews,
    accounts: sections::accounts::Accounts,
    agents_in_use: Option<(PathBuf, Vec<AgentUse>)>,
    retro: sections::retro::State,
    ghosts: sections::ghosts::State,
    tokens: sections::tokens::State,
    scroll: ScrollHandle,
    /// The row to open and scroll to on the next draw.
    reveal: Option<&'static str>,
    /// Whether the footer is asking about unsaved changes.
    asking: bool,
    keep_editing: FocusHandle,
    focus: FocusHandle,
    #[cfg(test)]
    footer: std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
}

fn take_name(list: &mut Vec<String>, saved: &[String], name: &str) {
    list.retain(|h| h != name);
    if saved.iter().any(|h| h == name) {
        list.push(name.to_owned());
    }
}

/// A check box that carries the name of its setting.
fn switch(
    row: &Setting,
    checked: bool,
    enabled: bool,
    cx: &mut Context<SettingsView>,
    set: impl Fn(&mut SettingsView, bool, &mut Context<SettingsView>) + 'static,
) -> Div {
    div().child(
        Checkbox::new(SharedString::from(format!("setting-{}", row.key)))
            .min_h(HIT_TARGET)
            .py(space::XS)
            .label(row.name)
            .checked(checked)
            .disabled(!enabled)
            .on_click(cx.listener(move |this, on: &bool, _, cx| set(this, *on, cx))),
    )
}

impl SettingsView {
    pub fn new(
        dirs: Dirs,
        settings: Settings,
        workspace_prefix: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let agent_value = settings.agent_command.clone();
        let days = settings.done_retention_days.to_string();
        let reviewer_command_value = settings.reviewer_command.clone().unwrap_or_default();
        let timeout_value = settings.review_timeout_secs.to_string();
        let editor_value = settings.editor_command.clone();
        let idle_value = settings.idle_alert_minutes.to_string();
        let shell_value = settings.shell.clone();
        let browser_value = settings.playwright_mcp_command.clone();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search settings"));
        let mut view = Self {
            dirs,
            workspace_path: settings.workspace_path.clone(),
            workspace_prefix,
            agent: cx.new(|cx| InputState::new(window, cx).default_value(agent_value)),
            retention: cx.new(|cx| InputState::new(window, cx).default_value(days)),
            reviewer_command: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(reviewer_command_value)
                    .placeholder("Default: the built-in command of the chosen reviewer")
            }),
            editor_command: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(editor_value)
                    .placeholder("Default: the system's application for the file")
            }),
            review_timeout: cx.new(|cx| InputState::new(window, cx).default_value(timeout_value)),
            font_size: settings.terminal_font_size,
            reviewer: settings.reviewer_cli,
            theme: settings.theme,
            shell: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(shell_value)
                    .placeholder("Default: the system's shell")
            }),
            shells: crate::terminal_area::found_shells(),
            status_hidden: sections::status_bar::in_order(settings.status_bar_hidden.clone()),
            status_text: settings.status_bar_text,
            top_order: crate::top_bar::ordered(&settings.top_bar.order),
            top_hidden: sections::layout::in_top_order(settings.top_bar.hidden.clone()),
            top_reset: false,
            browser_command: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(browser_value)
                    .placeholder("Off")
            }),
            result_cards: settings.result_cards,
            tickets_enabled: settings.tickets_enabled,
            notifications: settings.notifications,
            notify_when_finished: settings.notify_when_finished,
            claude_scrollback: settings.claude_scrollback,
            keep_awake: settings.keep_awake,
            phone_on: settings.phone.on,
            phone_keep_awake: settings.phone.keep_awake,
            phone_notify_off: settings.phone.notify_off.clone(),
            panel_sides: settings.panel_sides.clone(),
            keys: sections::shortcuts::Editor::new(&settings.shortcuts, cx),
            idle_minutes: cx.new(|cx| InputState::new(window, cx).default_value(idle_value)),
            sounds: settings.sounds,
            sound_permission: settings.sound_permission,
            sound_idle: settings.sound_idle,
            sound_finished: settings.sound_finished,
            rows: Vec::new(),
            no_comment_repos: settings.no_comment_repos.clone(),
            checking_repos: 0,
            errors: HashMap::new(),
            banner: None,
            search,
            query: SharedString::default(),
            preview: Previews::new(cx),
            retro: sections::retro::State::new(&settings, window, cx),
            ghosts: sections::ghosts::State::new(&settings, window, cx),
            tokens: sections::tokens::State::new(&settings, window, cx),
            accounts: Default::default(),
            agents_in_use: None,
            scroll: ScrollHandle::new(),
            reveal: None,
            asking: false,
            keep_editing: cx.focus_handle(),
            focus: cx.focus_handle(),
            #[cfg(test)]
            footer: Default::default(),
            baseline: settings.clone(),
            baseline_errors: HashMap::new(),
            settings,
        };
        for input in [
            &view.agent,
            &view.retention,
            &view.reviewer_command,
            &view.editor_command,
            &view.review_timeout,
            &view.idle_minutes,
            &view.shell,
            &view.browser_command,
        ] {
            Self::watch(input, cx);
        }
        cx.observe(&view.search, |this, search, cx| {
            let query = search.read(cx).value();
            if query != this.query {
                this.query = query;
                this.scroll.set_offset(Default::default());
            }
            cx.notify();
        })
        .detach();
        for p in view.settings.external_prefixes.clone() {
            view.add_row(&p.prefix, &p.url_template, window, cx);
        }
        let mut baseline = view.settings.clone();
        for (row, control) in registry::shown() {
            let mut errors = Errors::new();
            (control.store)(&view, &mut baseline, &mut errors, cx);
            view.baseline_errors.insert(row.key, errors);
        }
        view.baseline = baseline;
        view.watch_rows(window, cx);
        Self::watch_phone(cx);
        view.watch_accounts(window, cx);
        view.watch_retro(cx);
        view.watch_ghost_rules(cx);
        cx.on_focus_lost(window, |this, window, cx| this.focus_search(window, cx))
            .detach();
        view.focus_search(window, cx);
        view
    }

    /// Redraws the page, and with it the count of changes, when `input` changes.
    fn watch(input: &Entity<InputState>, cx: &mut Context<Self>) {
        cx.observe(input, |_, _, cx| cx.notify()).detach();
    }
}

impl Focusable for SettingsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(key) = self.reveal.take() {
            self.show_row(key, window, cx);
        }
        self.watch_rows(window, cx);
        let width = window.viewport_size().width.as_f32();
        let narrow = width < NARROW_BELOW;
        let beside = width >= PANEL_FROM;
        let draft = self.draft(cx);
        let header = div()
            .flex()
            .flex_none()
            .flex_col()
            .gap(space::SM)
            .px(space::XL)
            .py(space::MD)
            .child(
                div()
                    .text_size(text::HEADING)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Settings"),
            )
            .child(
                div()
                    .max_w(px(ROW_WIDTH))
                    .child(Input::new(&self.search).cleanable(true)),
            )
            .children(self.refused_notice().map(|text| error_text(&text, cx)));
        let content = self.content((!beside).then_some(&draft), cx);
        let area = div()
            .id("settings-scroll")
            .size_full()
            .flex()
            .flex_col()
            .gap(space::LG)
            .px(space::XL)
            .py(space::MD)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(content);
        let body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .map(|body| {
                if narrow {
                    body.flex_col()
                } else {
                    body.flex_row()
                }
            })
            .child(self.section_list(narrow, cx))
            .child(
                div()
                    .id("settings-rows")
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .on_hover(cx.listener(|this, over: &bool, _, cx| {
                        if !*over {
                            this.preview.hovered = None;
                            cx.notify();
                        }
                    }))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .child(
                                ScrollBounce::new("settings-bounce", &self.scroll, area)
                                    .enabled(true),
                            )
                            .vertical_scrollbar(&self.scroll),
                    )
                    .children(beside.then(|| self.preview_panel(&draft, cx))),
            );

        screen(cx)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Escape, window, cx| this.escape(window, cx)))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let key = &ev.keystroke;
                if key.key == "escape" {
                    cx.stop_propagation();
                    this.escape(window, cx);
                } else if key.key == "s"
                    && key.modifiers.secondary(cx)
                    && !key.modifiers.shift
                    && !key.modifiers.alt
                {
                    cx.stop_propagation();
                    this.request_save(cx);
                }
            }))
            .child(header)
            .child(body)
            .child(self.footer(cx))
            .child(paint_probe("settings"))
    }
}
