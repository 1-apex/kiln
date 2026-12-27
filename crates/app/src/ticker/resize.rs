use gpui::{
    Context, CursorStyle, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Window, canvas, div, prelude::*, px,
};
use kiln_core::settings::DEFAULT_STATUS_BAR_TEXT;

use super::Ticker;
use super::layout::{measure, stretch, strip_height, text_for_height};
use crate::motion::settle;
use crate::terminal_area::AreaEvent;

const HANDLE_HEIGHT: f32 = 4.0;
const RESIZE: &str = "status-resize";

#[derive(Default)]
pub(super) struct State {
    drag: Option<Resize>,
    over: f32,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Resize {
    from_y: Pixels,
    from_height: f32,
    from_size: u32,
    size: u32,
}

impl Ticker {
    pub(super) fn size(&self, cx: &gpui::App) -> u32 {
        self.resize
            .drag
            .map_or_else(|| self.area.read(cx).status_bar_text(), |r| r.size)
    }

    pub(super) fn save_size(&self, size: u32, cx: &mut Context<Self>) {
        self.area
            .update(cx, |_, acx| acx.emit(AreaEvent::StatusBarText(size)));
    }

    pub(super) fn start_resize(&mut self, ev: &MouseDownEvent, cx: &mut Context<Self>) {
        self.resize.over = 0.0;
        if ev.click_count == 2 {
            self.resize.drag = None;
            self.save_size(DEFAULT_STATUS_BAR_TEXT, cx);
        } else {
            let size = self.size(cx);
            self.resize.drag = Some(Resize {
                from_y: ev.position.y,
                from_height: strip_height(size),
                from_size: size,
                size,
            });
        }
        cx.notify();
    }

    pub(super) fn drag_resize(&mut self, y: Pixels, cx: &mut Context<Self>) {
        if let Some(resize) = &mut self.resize.drag {
            let height = resize.from_height + (resize.from_y - y).as_f32();
            let size = text_for_height(height);
            let over = stretch(height);
            if size != resize.size || (over - self.resize.over).abs() > f32::EPSILON {
                resize.size = size;
                self.resize.over = over;
                cx.notify();
            }
        }
    }

    pub(super) fn end_resize(&mut self, cx: &mut Context<Self>) {
        if let Some(resize) = self.resize.drag.take() {
            self.resize.over = 0.0;
            if resize.size != resize.from_size {
                self.save_size(resize.size, cx);
            }
            cx.notify();
        }
    }

    pub(super) fn resize_handle(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        div()
            .id(RESIZE)
            .debug_selector(|| RESIZE.into())
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(HANDLE_HEIGHT))
            .occlude()
            .cursor(CursorStyle::ResizeUpDown)
            .tooltip(|window, cx| {
                gpui_component::tooltip::Tooltip::new("Drag to resize, double-click to reset")
                    .build(window, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.start_resize(ev, cx);
                }),
            )
            .child(measure(&self.bounds, RESIZE.into()))
    }

    pub(super) fn settled_stretch(&self, window: &mut Window, cx: &mut Context<Self>) -> f32 {
        settle("status-stretch", self.resize.over, window, cx)
    }
}

pub(super) fn follow_pointer(cx: &Context<Ticker>) -> impl IntoElement + use<> {
    let (moved, released) = (cx.entity().downgrade(), cx.entity().downgrade());
    canvas(
        |_, _, _| (),
        move |_, _, window, _| {
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                if phase.capture() {
                    let held = ev.pressed_button == Some(MouseButton::Left);
                    let _ = moved.update(cx, |t, cx| {
                        if held {
                            t.drag_resize(ev.position.y, cx);
                        } else {
                            t.end_resize(cx);
                        }
                    });
                }
            });
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                if phase.capture() && ev.button == MouseButton::Left {
                    let _ = released.update(cx, |t, cx| {
                        t.drag_resize(ev.position.y, cx);
                        t.end_resize(cx);
                    });
                }
            });
        },
    )
    .absolute()
}
