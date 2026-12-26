use gpui::{AnyElement, ClickEvent, Context, SharedString, div, prelude::*, px};
use gpui_component::ActiveTheme;

use super::layout::{button_height, icon_side, measure};
use super::{CHECKS, SharedIcon, Ticker};
use crate::checks_panel;
use crate::motion::{IconSwap, pulse};
use crate::tokens::{radius, space};

impl Ticker {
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
