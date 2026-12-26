use gpui::{Context, MouseDownEvent, Pixels};
use kiln_core::settings::DEFAULT_STATUS_BAR_TEXT;

use super::Ticker;
use super::layout::{stretch, strip_height, text_for_height};
use crate::terminal_area::AreaEvent;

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
            .map_or_else(|| self.area.read(cx).status_bar_text(), |r| r.size)
    }

    pub(super) fn save_size(&self, size: u32, cx: &mut Context<Self>) {
        self.area
            .update(cx, |_, acx| acx.emit(AreaEvent::StatusBarText(size)));
    }

    pub(super) fn start_resize(&mut self, ev: &MouseDownEvent, cx: &mut Context<Self>) {
        self.resize_over = 0.0;
        if ev.click_count == 2 {
            self.resize = None;
            self.save_size(DEFAULT_STATUS_BAR_TEXT, cx);
        } else {
            let size = self.size(cx);
            self.resize = Some(Resize {
                from_y: ev.position.y,
                from_height: strip_height(size),
                from_size: size,
                size,
            });
        }
        cx.notify();
    }

    pub(super) fn drag_resize(&mut self, y: Pixels, cx: &mut Context<Self>) {
        if let Some(resize) = &mut self.resize {
            let height = resize.from_height + (resize.from_y - y).as_f32();
            let size = text_for_height(height);
            let over = stretch(height);
            if size != resize.size || (over - self.resize_over).abs() > f32::EPSILON {
                resize.size = size;
                self.resize_over = over;
                cx.notify();
            }
        }
    }

    pub(super) fn end_resize(&mut self, cx: &mut Context<Self>) {
        if let Some(resize) = self.resize.take() {
            self.resize_over = 0.0;
            if resize.size != resize.from_size {
                self.save_size(resize.size, cx);
            }
            cx.notify();
        }
    }
}
