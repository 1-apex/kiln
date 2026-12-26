//! The card panel (19.1): the one panel that grows out of a status bar chip. Its views are the
//! chips' contents (Sessions that need you, cards, Tickets awaiting you).
//! [`render_card`] is the reusable card component: Session and
//! Ticket with the age, the title, the answer (or the body from the core markdown block model,
//! condensed), a row per option of a Decision, the folded evidence, one button per option and
//! "Open". A Decision is answered in place: choose a row, add a note, send; or something else,
//! later, decline. Put-aside cards wait under a fold. Keyboard: a card takes focus (Tab), 1 to 3
//! choose, Enter sends (an Info card: picks its primary option), L puts aside, Esc closes an
//! expansion and then the panel; in the text box Ctrl+Enter (Cmd+Enter) sends. A Script
//! card (11.2) draws the whole command, uncondensed and as plain text, and offers "Save Script"
//! only once it does. A pull request card (53.2) has Merge, Chat and Discard: `M` twice (or `M`,
//! Enter) merges, `C` chats; its checks are asked every 30 s while it is drawn.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Action, AnyElement, App, Bounds, Context, Entity, FocusHandle, IntoElement, KeyBinding, Pixels,
    Point, Render, ScrollHandle, Subscription, Window, actions, div, prelude::*, px,
};
use gpui_component::input::InputState;
use gpui_component::{ActiveTheme, Theme};
use kiln_core::pr_card::{self, Seen};
use kiln_core::proposals;
use kiln_core::scripts::card::{self as script, Step};
use kiln_core::windows::WindowId;

use crate::cards_model::{CardFilter, PanelState, PanelTarget, Preview, is_save};
use crate::live_card::LivePanel;
use crate::retro_view::RetroPanel;
use crate::terminal_area::TerminalArea;
use crate::terminal_view::OpenPath;
use crate::tokens::{radius, space, text};
use crate::ui::Pulses;
use crate::wide_view::Look;

mod answer;
mod answering;
mod card;
mod card_views;
mod commands;
mod copy;
mod drafts;
mod evidence;
mod export;
mod list;
mod panel_view;
mod pr;
mod pr_actions;
mod proposal;
mod result;
mod tabs;
mod viewer;

pub(crate) use card::markdown;
pub use card::{CardUi, render_card};
pub use commands::CardCmd;
pub(crate) use list::scrolling;

actions!(
    kiln_cards,
    [
        CardPrimary,
        CardLater,
        CardEscape,
        CardChat,
        CardCopy,
        CardWide,
        ViewerBack,
        ClosePanel
    ]
);

#[derive(Clone, PartialEq, Eq, Action)]
#[action(namespace = kiln_cards, no_json)]
struct ViewerMove(i32);

/// An arrow or page key on a proposal card: how far its draft moves, in pixels.
#[derive(Clone, PartialEq, Eq, Action)]
#[action(namespace = kiln_cards, no_json)]
struct CardScroll(i32);

/// How far an arrow and a page key move a draft.
const LINE_STEP: i32 = 40;
const PAGE_STEP: i32 = 240;

/// The platform's copy key, for a focused card.
const COPY_KEY: &str = if cfg!(target_os = "macos") {
    "cmd-c"
} else {
    "ctrl-c"
};

/// The config folder "All projects" saves to, in place of the one the environment names (tests).
pub struct UserConfig(pub PathBuf);

impl gpui::Global for UserConfig {}

/// How often the checks of a pull request card on screen are asked.
pub const CHECKS_EVERY: Duration = Duration::from_secs(30);

/// A number key on a card: the row to choose, from 0.
#[derive(Clone, PartialEq, Eq, Action)]
#[action(namespace = kiln_cards, no_json)]
struct CardChoose(usize);

/// Width of the panel; the status bar keeps it inside the window.
pub const PANEL_WIDTH: f32 = 460.0;

const LIST_HEIGHT: f32 = 440.0;

/// The inside of a card: the panel less its padding and border and the card's. An image needs
/// this as a definite width, or GPUI leaves its height at its pixels.
pub(crate) fn image_width() -> gpui::Pixels {
    px(PANEL_WIDTH) - (space::SM + space::LG) * 2.0 - px(4.0)
}

/// Key bindings that apply while the panel or a card in it has focus. `M` is not one of them:
/// a binding cannot tell a held key from a new press, so the card reads it itself. `KilnCardKeys` is on a
/// card only while it has the focus itself, so these never take a key from its text box or from
/// a button in it.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", CardPrimary, Some("KilnCardKeys")),
        KeyBinding::new("1", CardChoose(0), Some("KilnCardKeys")),
        KeyBinding::new("2", CardChoose(1), Some("KilnCardKeys")),
        KeyBinding::new("3", CardChoose(2), Some("KilnCardKeys")),
        KeyBinding::new("l", CardLater, Some("KilnCardKeys")),
        KeyBinding::new("c", CardChat, Some("KilnCardKeys")),
        KeyBinding::new(COPY_KEY, CardCopy, Some("KilnCardKeys")),
        KeyBinding::new("up", CardScroll(-LINE_STEP), Some("KilnCardKeys")),
        KeyBinding::new("down", CardScroll(LINE_STEP), Some("KilnCardKeys")),
        KeyBinding::new("pageup", CardScroll(-PAGE_STEP), Some("KilnCardKeys")),
        KeyBinding::new("pagedown", CardScroll(PAGE_STEP), Some("KilnCardKeys")),
        KeyBinding::new("escape", CardEscape, Some("KilnCard")),
        KeyBinding::new("escape", ClosePanel, Some("KilnPanel")),
        KeyBinding::new("w", CardWide, Some("KilnCardKeys")),
        KeyBinding::new("escape", ViewerBack, Some("KilnViewer")),
        KeyBinding::new("left", ViewerMove(-5), Some("KilnViewer")),
        KeyBinding::new("right", ViewerMove(5), Some("KilnViewer")),
        KeyBinding::new("home", ViewerMove(-100), Some("KilnViewer")),
        KeyBinding::new("end", ViewerMove(100), Some("KilnViewer")),
    ]);
}

/// Handler type of [`render_card`]: one entry point for everything a card can ask for.
pub type CardHandler<V> = fn(&mut V, CardCmd, &mut Window, &mut Context<V>);

/// The panel: a tab per view that has something, then the view.
pub struct CardsPanel {
    area: Entity<TerminalArea>,
    window: WindowId,
    retro: Entity<RetroPanel>,
    live: Entity<LivePanel>,
    view: PanelTarget,
    /// The chip the panel grew from, when it grew from one.
    origin: Option<&'static str>,
    /// Where the element of a [`SESSION_BAR`] panel was pressed, in window coordinates.
    pressed_at: Option<Point<Pixels>>,
    state: PanelState,
    /// The card order on screen, kept while a card has the focus.
    shown: Vec<String>,
    card_focus: HashMap<String, FocusHandle>,
    focus: FocusHandle,
    /// What had focus before the panel opened; Esc gives it back.
    prior: Option<FocusHandle>,
    /// Take the keyboard at the next render (the panel just opened).
    focus_first: bool,
    /// A card that was asked for: it leads the list and takes the keyboard at the next draw.
    asked: Option<String>,
    was_open: bool,
    pulses: Pulses,
    /// The text box of each open agent card, kept while the panel is closed; never saved.
    notes: HashMap<String, (Entity<InputState>, Subscription)>,
    /// Typed text whose card was answered or replaced elsewhere, until dismissed.
    lost: Vec<String>,
    /// The text of Script cards, read off the UI thread.
    scripts: HashMap<String, Result<Vec<Step>, String>>,
    reading: HashSet<String>,
    /// What each proposal card shows, with the card's `meta` it was read from.
    previews: HashMap<String, (serde_json::Value, Preview)>,
    /// The preview of each card whose end was on screen.
    seen: HashMap<String, u64>,
    scrolls: HashMap<String, ScrollHandle>,
    /// The new name of each proposal whose name is taken; never saved.
    names: HashMap<String, (Entity<InputState>, Subscription)>,
    /// Proposal cards with a save or an undo running.
    saving: HashSet<String>,
    /// The Tickets whose usage line is grown into its counts.
    usage_open: HashSet<String>,
    /// Pull request cards with a button's call to GitHub running.
    answering: HashSet<String>,
    paging: HashSet<String>,
    /// When each pull request card's checks were last asked, and why that failed.
    checked: HashMap<String, (Instant, Option<String>)>,
    /// A redraw is due for the next check.
    recheck: bool,
    look: Look,
    drawn_width: f32,
    viewer_focus: FocusHandle,
    dragging: bool,
    fitted: Rc<Cell<Bounds<Pixels>>>,
    _sub: Subscription,
}

impl CardsPanel {
    pub fn new(area: Entity<TerminalArea>, window: WindowId, cx: &mut Context<Self>) -> Self {
        let sub = cx.observe(&area, |this, _, cx| {
            let open = this.is_open(cx);
            if open && !this.was_open {
                this.focus_first = true;
            }
            this.was_open = open;
            if !open {
                this.state.answered.clear();
                this.state.armed = None;
                this.look = Look::default();
            }
            cx.notify();
        });
        let live = cx.new(|cx| LivePanel::new(area.clone(), window, cx));
        let retro = cx.new(|_| RetroPanel::new(area.clone()));
        Self {
            retro,
            area,
            window,
            live,
            pressed_at: None,
            view: PanelTarget::Cards(CardFilter::All),
            origin: None,
            state: PanelState::default(),
            shown: Vec::new(),
            card_focus: HashMap::new(),
            focus: cx.focus_handle(),
            prior: None,
            focus_first: false,
            asked: None,
            was_open: false,
            pulses: Pulses::default(),
            notes: HashMap::new(),
            lost: Vec::new(),
            scripts: HashMap::new(),
            reading: HashSet::new(),
            previews: HashMap::new(),
            seen: HashMap::new(),
            scrolls: HashMap::new(),
            names: HashMap::new(),
            saving: HashSet::new(),
            usage_open: HashSet::new(),
            answering: HashSet::new(),
            paging: HashSet::new(),
            checked: HashMap::new(),
            recheck: false,
            look: Look::default(),
            drawn_width: PANEL_WIDTH,
            viewer_focus: cx.focus_handle(),
            dragging: false,
            fitted: Rc::default(),
            _sub: sub,
        }
    }

    /// Runs what a card button or key asked for.
    ///
    /// At `let shown = matches!(self.scripts.remove(&id), …`: Read again next time, so a refused
    /// save shows what is there now.
    ///
    /// At `this.pulses.fire("counts");`: The card usually leaves the list, so the open count
    /// confirms it.
    pub fn handle(&mut self, cmd: CardCmd, cx: &mut Context<Self>) {
        match cmd {
            CardCmd::Option { id, key } if self.pr_of(&id, cx).is_some() => {
                self.answer_pr(id, &key, Seen::default(), cx);
            }
            CardCmd::Merge { id, seen } => self.press_merge(id, seen, true, cx),
            CardCmd::Confirm { id, seen } => self.press_merge(id, seen, false, cx),
            CardCmd::MergeShown { id, seen } => self.answer_pr(id, pr_card::MERGE, seen, cx),
            CardCmd::Released(key) => {
                self.state.held.remove(key);
            }
            CardCmd::Pressed { key, held } => {
                if held || !self.state.held.insert(key) {
                    cx.stop_propagation();
                }
                return;
            }
            CardCmd::Seen { id, fingerprint } => {
                self.seen.insert(id, fingerprint);
            }
            CardCmd::Scroll { id, by } => self.scroll_draft(&id, by),
            CardCmd::Save {
                id,
                key,
                fingerprint,
            } => self.save(id, key, fingerprint, cx),
            CardCmd::Undo(id) => self.undo(id, cx),
            CardCmd::CopyText(id) => self.copy_text(&id, cx),
            CardCmd::SavePage(id) => self.save_page(id, cx),
            CardCmd::OpenMock(path) => {
                if let Err(e) = crate::webview::open_mock(&path) {
                    self.area.update(cx, |a, acx| {
                        a.set_notice(format!("Could not open the mock-up: {e}"), acx);
                    });
                }
            }
            CardCmd::Chat(id) => self.chat(id, cx),
            CardCmd::Option { id, key } => {
                let proposed = self.area.read(cx).cards().iter().any(|c| {
                    c.id == id && proposals::is_proposed(c) && (is_save(&key) || !c.is_open())
                });
                if proposed || self.saving.contains(&id) {
                    return;
                }
                if key == script::SAVE {
                    let shown = matches!(self.scripts.remove(&id), Some(Ok(_)));
                    if !shown {
                        return;
                    }
                }
                let resolved = self
                    .area
                    .update(cx, |a, acx| a.resolve_card_option(&id, &key, acx));
                cx.spawn(async move |this, cx| {
                    if resolved.recv_async().await == Ok(true) {
                        let _ = this.update(cx, |this, cx| {
                            this.pulses.fire("counts");
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            CardCmd::Choose { id, key } => {
                self.state.chosen.insert(id, key);
            }
            CardCmd::Send(_) | CardCmd::SendText(_) | CardCmd::Other(_) | CardCmd::Decline(_) => {
                if let Some((id, key, text)) = self.answer_of(&cmd, cx) {
                    self.send(id, &key, text, cx);
                }
            }
            CardCmd::Later(id) => self.area.update(cx, |a, acx| {
                if let Some(c) = a.cards().iter().find(|c| c.id == id) {
                    let on = !c.put_aside;
                    a.put_card_aside(&id, on, acx);
                }
            }),
            CardCmd::SendNow(id) => self.area.update(cx, |a, acx| a.send_delivery_now(&id, acx)),
            CardCmd::CancelDelivery(id) => {
                self.area.update(cx, |a, acx| a.cancel_delivery(&id, acx));
            }
            CardCmd::ToggleExpand(id) => self.state.toggle_expanded(&id),
            CardCmd::ToggleEvidence(id) => self.state.toggle_evidence(&id),
            CardCmd::OpenFile { path, line } => {
                self.area.update(cx, |a, acx| {
                    let target = OpenPath {
                        path,
                        line,
                        column: None,
                    };
                    a.open_at(&target, acx);
                    a.set_cards_open(false, acx);
                });
            }
            CardCmd::OpenDiff(id) => {
                self.area.update(cx, |a, acx| {
                    a.show_card_diff(&id, acx);
                    a.set_cards_open(false, acx);
                });
            }
            CardCmd::Escape(id) => {
                if !self.look.back()
                    && self.state.armed.take().is_none()
                    && !self.state.collapse(&id)
                {
                    self.close(cx);
                }
            }
            CardCmd::Widen(id) => self.look.widen(&id),
            CardCmd::Press(shot) => self.look.press(shot),
            CardCmd::TogglePart { id, index } => {
                self.look
                    .grown
                    .take_if(|s| s.card == id && s.index >= result::PART_SHOTS);
                self.state.toggle_part(&id, index);
            }
            CardCmd::OpenTicket(ticket) => {
                self.area.update(cx, |a, acx| a.open_ticket(&ticket, acx));
            }
            CardCmd::ShowSession(session) => {
                self.live.update(cx, |l, lcx| l.open_session(session, lcx));
                self.switch(PanelTarget::Sessions, cx);
            }
            CardCmd::Focus(terminal) => {
                self.area.update(cx, |a, acx| {
                    a.activate(terminal, acx);
                    a.set_cards_open(false, acx);
                });
            }
            CardCmd::Open(id) => {
                self.area.update(cx, |a, acx| {
                    // The panel stays open beside a Ticket.
                    if !a.open_card(&id, acx) {
                        a.set_cards_open(false, acx);
                    }
                });
            }
        }
        cx.notify();
    }
}

impl Render for CardsPanel {
    /// At `if std::mem::take(&mut self.focus_first)`: No card took the keyboard: the panel does, so
    /// that Esc closes it.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let listed = self.listed(cx);
        let tabs = self.render_tabs(!listed.is_empty(), cx);
        let body = match self.view {
            PanelTarget::Cards(_) => self.render_cards(&listed, window, cx),
            PanelTarget::NeedsYou => {
                let mut rows = self.render_needs(cx);
                if rows.is_empty() {
                    rows.push(quiet("Nothing needs you.", &theme));
                }
                scrolling(rows).into_any_element()
            }
            PanelTarget::Tickets => {
                let mut rows = self.render_tickets(cx);
                if rows.is_empty() {
                    rows.push(quiet("No Tickets await you.", &theme));
                }
                scrolling(rows).into_any_element()
            }
            PanelTarget::Retro => self.retro.clone().into_any_element(),
            PanelTarget::Sessions => self.live.clone().into_any_element(),
        };
        if std::mem::take(&mut self.focus_first) {
            self.prior = window.focused(cx);
            window.focus(&self.focus, cx);
        }

        div()
            .id("cards-panel")
            .key_context("KilnPanel")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ClosePanel, window, cx| {
                if this.look.back() {
                    cx.notify();
                } else {
                    this.dismiss(window, cx);
                }
            }))
            .occlude()
            .flex()
            .flex_col()
            .gap(space::SM)
            .p(space::SM)
            .w(px(self.drawn_width))
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .shadow_lg()
            .child(tabs)
            .child(body)
            .child(crate::ui::paint_probe("cards-panel"))
    }
}

pub(crate) fn quiet(message: &'static str, theme: &Theme) -> AnyElement {
    div()
        .text_size(text::BODY)
        .text_color(theme.muted_foreground)
        .child(message)
        .into_any_element()
}
