use gpui::{AnyElement, ClickEvent, Context, SharedString, div, prelude::*};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Selectable as _, Sizable as _};

use super::layout::{bar_content, button_height, measure};
use super::{ACTIVITY, RUNNING, Ticker};

impl Ticker {
    /// Opens the activity log, and closes it again.
    pub(super) fn render_activity(&self, size: u32, cx: &mut Context<Self>) -> AnyElement {
        let button = Button::new(ACTIVITY)
            .ghost()
            .small()
            .w(button_height(size))
            .h(button_height(size))
            .px_0()
            .child(bar_content(
                size,
                Some(Icon::empty().path("icons/history.svg")),
                None,
            ))
            .selected(self.feed.read(cx).is_open())
            .tooltip("Activity")
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.usage.update(cx, |p, pcx| {
                    if p.is_open() {
                        p.dismiss(window, pcx);
                    }
                });
                this.checks.update(cx, |p, pcx| {
                    if p.is_open() {
                        p.dismiss(window, pcx);
                    }
                });
                this.close_processes(window, cx);
                this.feed.update(cx, |f, fcx| f.toggle(window, fcx));
            }));
        let holder = div()
            .relative()
            .flex_none()
            .child(button)
            .child(measure(&self.bounds, ACTIVITY.into()));
        self.with_menu(holder, Some(ACTIVITY), ACTIVITY, cx)
            .into_any_element()
    }

    /// Opens the list of what was left running, and closes it again.
    pub(super) fn render_running(
        &self,
        label: String,
        size: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = SharedString::from(label);
        let button = Button::new(RUNNING)
            .ghost()
            .small()
            .h(button_height(size))
            .child(bar_content(size, None, Some(label.clone())))
            .accessibility_label(label)
            .selected(self.processes.read(cx).is_open())
            .tooltip("What the Sessions left running")
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.usage.update(cx, |p, pcx| {
                    if p.is_open() {
                        p.dismiss(window, pcx);
                    }
                });
                this.checks.update(cx, |p, pcx| {
                    if p.is_open() {
                        p.dismiss(window, pcx);
                    }
                });
                this.feed.update(cx, |f, fcx| {
                    if f.is_open() {
                        f.dismiss(window, fcx);
                    }
                });
                this.processes.update(cx, |p, pcx| p.toggle(window, pcx));
            }));
        let holder = div()
            .relative()
            .flex_none()
            .child(button)
            .child(measure(&self.bounds, RUNNING.into()));
        self.with_menu(holder, Some(RUNNING), RUNNING, cx)
            .into_any_element()
    }
}
