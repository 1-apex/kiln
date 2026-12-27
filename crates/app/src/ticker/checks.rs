use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, Deferred, Entity, Pixels, SharedString, Window,
    deferred, div, prelude::*, px,
};
use gpui_component::ActiveTheme;
use kiln_core::windows::WindowId;

use super::layout::{button_height, icon_side, measure, text_width};
use super::{CHECKS_PRIORITY, SharedIcon, Ticker};
use crate::checks_panel::{self, CHECKS_WIDTH, ChecksPanel, RunEnds};
use crate::motion::{IconSwap, grow, pulse};
use crate::status_bar_model::RESET_PRIORITY;
use crate::terminal_area::TerminalArea;
use crate::tokens::{radius, space};

/// Its scope goes first, then the changed count: both before the reset times.
const SCOPE_PRIORITY: u8 = RESET_PRIORITY - 2;
const CHANGED_PRIORITY: u8 = RESET_PRIORITY - 1;
/// The check button, which opens its log.
const CHECKS: &str = "checks";

#[derive(Default)]
pub(super) struct State {
    run_ends: RunEnds,
}

pub(super) fn new_checks_panel(
    area: &Entity<TerminalArea>,
    window: WindowId,
    bounds: &Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    cx: &mut Context<Ticker>,
) -> Entity<ChecksPanel> {
    let openers = bounds.clone();
    let on_button = Box::new(move |at| {
        openers
            .borrow()
            .get(CHECKS)
            .is_some_and(|b| b.contains(&at))
    });
    let checks = cx.new(|cx| ChecksPanel::new(area.clone(), window, on_button, cx));
    cx.observe(&checks, |_, _, cx| cx.notify()).detach();
    checks
}

pub(super) fn check_widths(
    check: Option<&(checks_panel::Label, String)>,
    size: u32,
    gap: f32,
) -> impl Iterator<Item = (u8, f32)> {
    check.into_iter().flat_map(move |(label, _)| {
        let part = |p: &Option<String>| p.as_ref().map_or(0.0, |t| text_width(t, size));
        let stale = label
            .changed
            .as_ref()
            .map_or(0.0, |_| text_width(checks_panel::STALE_SHORT, size));
        let button = text_width(&label.result, size) + stale + icon_side(size).as_f32() + 3.0 * gap;
        [
            (CHECKS_PRIORITY, button),
            (SCOPE_PRIORITY, part(&label.scope) + space::XS.as_f32()),
            (CHANGED_PRIORITY, (part(&label.changed) - stale).max(0.0)),
        ]
    })
}

impl Ticker {
    pub(super) fn pulse_run_ends(&mut self, cx: &mut Context<Self>) {
        for session in self
            .check_state
            .run_ends
            .update(self.area.read(cx).digests())
        {
            self.pulses.fire(format!("{CHECKS}:{session}"));
        }
    }

    /// At `let log_left = self.anchor_of(CHECKS, …`: Where the log hangs, from the last paint.
    pub(super) fn push_checks(
        &self,
        left: &mut Vec<AnyElement>,
        check: Option<(checks_panel::Label, String)>,
        check_shown: &[bool],
        size: u32,
        cx: &mut Context<Self>,
    ) -> Option<f32> {
        let log_left = self.anchor_of(CHECKS, CHECKS_WIDTH);
        self.bounds.borrow_mut().remove(CHECKS);
        if let (Some((label, session)), [true, scope, changed]) = (check, check_shown) {
            left.push(self.render_checks(&label, session, *scope, *changed, size, cx));
        }
        log_left
    }

    pub(super) fn checks_popup(
        &self,
        log_open: bool,
        log_left: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Deferred> {
        grow(
            "checks-grow",
            log_open,
            true,
            self.checks.clone(),
            window,
            cx,
        )
        .map(|wipe| {
            let place = div().absolute().bottom_full();
            let place = match log_left {
                Some(x) => place.left(px(x)),
                None => place.left(space::SM),
            };
            deferred(place.child(wipe))
        })
    }

    /// The check button's parts now, for the focused Claude Session of this window.
    pub fn check_label(&self, cx: &gpui::App) -> Option<checks_panel::Label> {
        if !self.shows("checks", cx) {
            return None;
        }
        let focused = self.focused(cx).filter(|f| f.claude)?;
        let (session, ..) = focused.session?;
        checks_panel::label(self.area.read(cx).digests().get(&session)?)
    }

    /// The check button of `session`, with the parts of its label there is room for.
    pub(super) fn render_checks(
        &self,
        label: &checks_panel::Label,
        session: String,
        scope: bool,
        changed: bool,
        size: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let open = self.checks.read(cx).is_open();
        let full = SharedString::from(label.text(true, true));
        let hover = theme.border;
        let pulses = self.pulses.count(&format!("{CHECKS}:{session}"));
        let icon = IconSwap::new(
            SharedString::from(format!("checks-icon-{session}")),
            SharedIcon(label.mark.icon()),
        )
        .color(label.mark.color(&theme))
        .size(icon_side(size));
        #[allow(clippy::cast_precision_loss, reason = "a text size")]
        let text = px(size as f32);
        let button = div()
            .id(CHECKS)
            .role(gpui::accesskit::Role::Button)
            .aria_label(full.clone())
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .gap(space::XS)
            .h(button_height(size))
            .px(space::SM)
            .rounded(radius::MD)
            .border_1()
            .border_color(if open {
                theme.primary
            } else {
                gpui::transparent_black()
            })
            .whitespace_nowrap()
            .text_size(text)
            .when(label.muted, |d| d.text_color(theme.muted_foreground))
            .cursor_pointer()
            .hover(move |d| d.bg(hover))
            .tab_index(0)
            .focus_visible(|d| d.border_color(theme.ring))
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(full.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.usage.update(cx, |p, pcx| {
                    if p.is_open() {
                        p.dismiss(window, pcx);
                    }
                });
                this.feed.update(cx, |f, fcx| {
                    if f.is_open() {
                        f.dismiss(window, fcx);
                    }
                });
                this.close_processes(window, cx);
                let session = session.clone();
                this.checks
                    .update(cx, |p, pcx| p.toggle(session, window, pcx));
            }))
            .child(icon)
            .child(label.text(scope, changed))
            .child(measure(&self.bounds, CHECKS.into()))
            .children(pulse("checks-pulse", pulses, theme.primary));
        self.with_menu(button, Some(CHECKS), CHECKS, cx)
            .into_any_element()
    }
}
