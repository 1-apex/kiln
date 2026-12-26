use std::path::PathBuf;

#[cfg(test)]
use gpui::Entity;
use gpui::{App, Context, Pixels, Point, Window};
use kiln_core::terminal::TerminalId;
use kiln_core::time::OffsetDateTime;

use super::{CardsPanel, PANEL_WIDTH};
use crate::cards_model::{CardFilter, PanelTarget, card_view, is_put_aside, visible};
#[cfg(test)]
use crate::live_card::LivePanel;
use crate::motion::settle;
use crate::retro_view::RetroPanel;
use crate::terminal_view::OpenPath;
use crate::wide_view::{Look, Shot, panel_width};

#[derive(Default)]
pub(super) struct State {
    /// The chip the panel grew from, when it grew from one.
    pub(super) origin: Option<&'static str>,
    /// Where the element of a [`SESSION_BAR`] panel was pressed, in window coordinates.
    pub(super) pressed_at: Option<Point<Pixels>>,
    pub(super) was_open: bool,
}

impl CardsPanel {
    pub(super) fn area_changed(&mut self, cx: &mut Context<Self>) {
        let open = self.is_open(cx);
        if open && !self.panel_view.was_open {
            self.focus_first = true;
        }
        self.panel_view.was_open = open;
        if !open {
            self.state.answered.clear();
            self.state.armed = None;
            self.look = Look::default();
        }
        cx.notify();
    }

    /// At `if std::mem::take(&mut self.focus_first)`: No card took the keyboard: the panel does, so
    /// that Esc closes it.
    pub(super) fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.focus_first) {
            self.prior = window.focused(cx);
            window.focus(&self.focus, cx);
        }
    }

    pub(super) fn close_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.look.back() {
            cx.notify();
        } else {
            self.dismiss(window, cx);
        }
    }

    pub(super) fn open_live_session(&mut self, session: String, cx: &mut Context<Self>) {
        self.live.update(cx, |l, lcx| l.open_session(session, lcx));
        self.switch(PanelTarget::Sessions, cx);
    }

    pub(super) fn open_file(&self, path: PathBuf, line: Option<u32>, cx: &mut Context<Self>) {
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

    pub(super) fn open_diff(&self, id: String, cx: &mut Context<Self>) {
        self.area.update(cx, |a, acx| {
            a.show_card_diff(&id, acx);
            a.set_cards_open(false, acx);
        });
    }

    pub(super) fn focus_terminal(&self, terminal: TerminalId, cx: &mut Context<Self>) {
        self.area.update(cx, |a, acx| {
            a.activate(terminal, acx);
            a.set_cards_open(false, acx);
        });
    }

    pub(super) fn open_card(&self, id: String, cx: &mut Context<Self>) {
        self.area.update(cx, |a, acx| {
            // The panel stays open beside a Ticket.
            if !a.open_card(&id, acx) {
                a.set_cards_open(false, acx);
            }
        });
    }

    pub(super) fn escape(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.look.back() && self.state.armed.take().is_none() && !self.state.collapse(&id) {
            self.close(cx);
        }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        let a = self.area.read(cx);
        a.cards_open() && a.cards_window() == self.window
    }

    /// The chip the panel hangs from.
    pub fn origin(&self) -> Option<&'static str> {
        self.panel_view.origin
    }

    /// Open and showing this view.
    pub fn showing(&self, target: PanelTarget, cx: &App) -> bool {
        self.is_open(cx) && self.view.same_view(target)
    }

    /// Opens the panel on `target`, growing out of the chip `origin`.
    pub fn show(
        &mut self,
        target: PanelTarget,
        origin: Option<&'static str>,
        cx: &mut Context<Self>,
    ) {
        self.panel_view.origin = origin;
        self.switch(target, cx);
        let window = self.window;
        self.area.update(cx, |a, acx| a.open_cards_in(window, acx));
    }

    /// At `if target == PanelTarget::Retro && …`: The facts are read each time the view comes up,
    /// not while it stays.
    pub(super) fn switch(&mut self, target: PanelTarget, cx: &mut Context<Self>) {
        if target == PanelTarget::Retro && !self.showing(target, cx) {
            self.retro.update(cx, RetroPanel::refresh);
        }
        if let PanelTarget::Cards(filter) = target {
            self.state.filter = filter;
            self.shown.clear();
        }
        self.view = target;
        self.look = Look::default();
        let on = target == PanelTarget::Sessions;
        self.live.update(cx, |l, lcx| l.set_active(on, lcx));
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn look(&self) -> &Look {
        &self.look
    }

    pub fn width(&self, window: f32) -> f32 {
        if self.look.wide.is_some() {
            panel_width(window)
        } else {
            PANEL_WIDTH
        }
    }

    pub fn settle_width(&mut self, window: &mut Window, cx: &mut Context<Self>) -> f32 {
        self.drop_hidden_look(cx);
        let target = self.width(window.viewport_size().width.as_f32());
        self.drawn_width = settle("cards-width", target, window, cx);
        self.drawn_width
    }

    pub(super) fn drop_hidden_look(&mut self, cx: &App) {
        if self.look.wide.is_none() && self.look.grown.is_none() && self.look.open.is_none() {
            return;
        }
        let a = self.area.read(cx);
        let ticket = a.detail_ticket().filter(|_| a.tickets_enabled());
        let shown = visible(a.cards(), &self.state, ticket);
        let listed = |id: &str| {
            shown
                .iter()
                .any(|c| c.id == id && (self.state.show_put_aside || !is_put_aside(c)))
        };
        let widens = |id: &str| {
            a.cards().iter().filter(|c| c.id == id).any(|c| {
                let view = card_view(c, false, OffsetDateTime::now_utc());
                view.result.is_some() || !view.rows.is_empty()
            })
        };
        self.look.wide.take_if(|id| !listed(id) || !widens(id));
        let wide = self.look.wide.as_deref();
        let drawn = |s: &mut Shot| wide.is_none_or(|w| w == s.card) && listed(&s.card);
        self.look.grown.take_if(|s| !drawn(s));
        self.look.open.take_if(|s| !drawn(s));
    }

    /// Where the panel grown from a Session bar button hangs.
    pub fn pressed_at(&self) -> Option<Point<Pixels>> {
        self.panel_view.pressed_at
    }

    #[cfg(test)]
    pub fn view(&self) -> PanelTarget {
        self.view
    }

    /// Puts the keyboard on a card (tests).
    #[cfg(test)]
    pub fn focus_card(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.card_focus.get(id).expect("a drawn card").clone();
        window.focus(&focus, cx);
    }

    /// The Retro view (tests).
    #[cfg(test)]
    pub fn retro(&self) -> &Entity<RetroPanel> {
        &self.retro
    }

    /// The Sessions view (tests).
    #[cfg(test)]
    pub fn live(&self) -> &Entity<LivePanel> {
        &self.live
    }

    /// A button of `session`, pressed at `at`: opens its live card, or collapses it back.
    pub fn toggle_session(
        &mut self,
        session: String,
        origin: &'static str,
        at: Option<Point<Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let same = self.showing(PanelTarget::Sessions, cx)
            && self.panel_view.origin == Some(origin)
            && self.live.read(cx).opened(cx).as_ref() == Some(&session);
        if same {
            self.dismiss(window, cx);
            return;
        }
        self.panel_view.pressed_at = at;
        self.live.update(cx, |l, lcx| l.open_session(session, lcx));
        self.show(PanelTarget::Sessions, Some(origin), cx);
    }

    /// The Sessions view on the card of `session`, with the keyboard on it.
    pub fn show_asked(&mut self, session: String, cx: &mut Context<Self>) {
        self.panel_view.pressed_at = None;
        self.live.update(cx, |l, lcx| l.ask(session, lcx));
        self.show(PanelTarget::Sessions, None, cx);
    }

    /// The Cards view with the keyboard on the card `id`, open, put aside or answered.
    ///
    /// At `Some(c) if !c.is_open() =>`: Listed although it is resolved, like one answered here.
    pub fn show_card(&mut self, id: String, cx: &mut Context<Self>) {
        self.panel_view.pressed_at = None;
        self.show(PanelTarget::Cards(CardFilter::All), None, cx);
        let card = self.area.read(cx).cards().iter().find(|c| c.id == id);
        match card {
            Some(c) if is_put_aside(c) => self.state.show_put_aside = true,
            Some(c) if !c.is_open() => {
                self.state.answered.insert(id.clone());
            }
            _ => {}
        }
        self.asked = Some(id);
    }

    pub(super) fn close(&mut self, cx: &mut Context<Self>) {
        self.area.update(cx, |a, acx| a.set_cards_open(false, acx));
    }

    pub fn close_from(
        &mut self,
        origin: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let open = self.is_open(cx) && self.panel_view.origin == Some(origin);
        if open {
            self.dismiss(window, cx);
        }
        open
    }

    /// Closes on the user's own request: the keyboard goes back where it was.
    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prior) = self.prior.take() {
            window.focus(&prior, cx);
        }
        self.close(cx);
    }

    pub fn set_filter(&mut self, filter: CardFilter, cx: &mut Context<Self>) {
        self.switch(PanelTarget::Cards(filter), cx);
    }

    pub fn set_show_resolved(&mut self, on: bool, cx: &mut Context<Self>) {
        self.state.show_resolved = on;
        cx.notify();
    }

    pub fn set_ticket_only(&mut self, on: bool, cx: &mut Context<Self>) {
        self.state.ticket_only = on;
        cx.notify();
    }
}
