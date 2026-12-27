use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, Deferred, Entity, Pixels, SharedString, Window,
    deferred, div, prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Selectable as _, Sizable as _};
use kiln_core::windows::WindowId;

use super::layout::{bar_content, button_height, measure};
use super::{CHECKS_PRIORITY, Focused, Ticker};
use crate::motion::grow;
use crate::processes_panel::{PROCESSES_WIDTH, ProcessesPanel, button_label};
use crate::terminal_area::TerminalArea;
use crate::tokens::space;

/// The Activity button drops just before the check button.
const ACTIVITY_PRIORITY: u8 = CHECKS_PRIORITY - 1;
/// The key of the "running" button in `bounds`.
const RUNNING: &str = "running";
/// The Activity button.
const ACTIVITY: &str = "activity";

pub(super) fn new_processes(
    area: &Entity<TerminalArea>,
    window: WindowId,
    bounds: &Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    win: &mut Window,
    cx: &mut Context<Ticker>,
) -> Entity<ProcessesPanel> {
    let openers = bounds.clone();
    let on_running = Box::new(move |at| {
        openers
            .borrow()
            .get(RUNNING)
            .is_some_and(|b| b.contains(&at))
    });
    let processes = cx.new(|cx| ProcessesPanel::new(area.clone(), window, on_running, win, cx));
    cx.observe(&processes, |_, _, cx| cx.notify()).detach();
    processes
}

pub(super) fn activity_width(activity: bool, height: f32, gap: f32) -> Option<(u8, f32)> {
    activity.then_some((ACTIVITY_PRIORITY, height + gap))
}

impl Ticker {
    pub(super) fn activity_shown(&self, focused: Option<&Focused>, cx: &gpui::App) -> bool {
        self.shows("activity", cx)
            && focused.is_some_and(|f| f.claude)
            && self.feed.read(cx).has_steps(cx)
    }

    pub(super) fn running_label(&self, cx: &gpui::App) -> Option<String> {
        button_label(self.area.read(cx).left_running().count())
            .filter(|_| self.shows("running", cx))
    }

    pub(super) fn push_activity(
        &self,
        left: &mut Vec<AnyElement>,
        activity_shown: &[bool],
        size: u32,
        cx: &mut Context<Self>,
    ) {
        self.bounds.borrow_mut().remove(ACTIVITY);
        if activity_shown == [true] {
            left.push(self.render_activity(size, cx));
        }
    }

    pub(super) fn push_running(
        &self,
        left: &mut Vec<AnyElement>,
        running: Option<String>,
        size: u32,
        cx: &mut Context<Self>,
    ) -> Option<f32> {
        let list_left = self.anchor_of(RUNNING, PROCESSES_WIDTH);
        self.bounds.borrow_mut().remove(RUNNING);
        if let Some(label) = running {
            left.push(self.render_running(label, size, cx));
        }
        list_left
    }

    pub(super) fn running_popup(
        &self,
        list_open: bool,
        list_left: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Deferred> {
        grow(
            "processes-grow",
            list_open,
            true,
            self.processes.clone(),
            window,
            cx,
        )
        .map(|wipe| {
            let place = div().absolute().bottom_full();
            let place = match list_left {
                Some(x) => place.left(px(x)),
                None => place.left(space::SM),
            };
            deferred(place.child(wipe))
        })
    }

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
