use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, Deferred, Entity, Pixels, SharedString, Window,
    deferred, div, prelude::*, px,
};
use kiln_core::windows::WindowId;

use super::layout::{button_height, measure, meter_width, scale, text_width};
use super::{Focused, Ticker};
use crate::accounts_model::colour;
use crate::live_card::{FRESH_LABEL, fresh_suggestion};
use crate::motion::grow;
use crate::status_bar_model::{Group, Level, RESET_PRIORITY, Segment, SegmentKey, level};
use crate::terminal_area::{Offer, TerminalArea};
use crate::tokens::{self, radius, space};
use crate::usage_panel::{USAGE_WIDTH, UsagePanel};

/// The parts of the bar that open the usage table.
const TOKENS: &str = "usage-tokens";
const MODELS: &str = "usage-models";

pub(super) struct State {
    /// The part of the bar that last opened the usage table: it hangs from there.
    opener: &'static str,
}

impl State {
    pub(super) fn new() -> Self {
        Self { opener: TOKENS }
    }
}

pub(super) fn new_usage_panel(
    area: &Entity<TerminalArea>,
    window: WindowId,
    bounds: &Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    cx: &mut Context<Ticker>,
) -> Entity<UsagePanel> {
    let openers = bounds.clone();
    let on_opener = Box::new(move |at| {
        let bounds = openers.borrow();
        [TOKENS, MODELS]
            .iter()
            .any(|key| bounds.get(*key).is_some_and(|b| b.contains(&at)))
    });
    let usage = cx.new(|cx| UsagePanel::new(area.clone(), window, on_opener, cx));
    cx.observe(&usage, |_, _, cx| cx.notify()).detach();
    usage
}

pub(super) fn segment_widths(segments: &[Segment], size: u32) -> impl Iterator<Item = (u8, f32)> {
    segments
        .iter()
        .map(move |s| (s.key.priority(), segment_width(s, size)))
        .chain(segments.iter().map(move |s| {
            let width = s.reset.as_ref().map_or(0.0, |r| text_width(r, size));
            (RESET_PRIORITY, width + space::XS.as_f32())
        }))
}

pub(super) fn fresh_width(
    fresh: Option<&(Offer, String)>,
    size: u32,
    height: f32,
    gap: f32,
) -> Option<(u8, f32)> {
    fresh.map(|_| {
        let width = text_width(FRESH_LABEL, size) + height + 4.0 * gap;
        (SegmentKey::Context.priority(), width)
    })
}

pub(super) const METER_HEIGHT: f32 = 6.0;
pub(super) const BOX_HEIGHT: f32 = 22.0;
/// The width of the edge in an account's colour.
pub(super) const EDGE_WIDTH: f32 = 3.0;

pub(crate) fn meter_bar(
    p: u32,
    width: f32,
    height: f32,
    theme: &gpui_component::Theme,
) -> impl IntoElement {
    let color = match level(p) {
        Level::Normal => theme.success,
        Level::Warning => theme.warning,
        Level::Danger => theme.danger,
    };
    // Over the limit reads as full.
    #[allow(clippy::cast_precision_loss)]
    let filled = width * p.min(100) as f32 / 100.0;
    div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded_full()
        .bg(theme.border)
        .child(div().h_full().w(px(filled)).rounded_full().bg(color))
}

/// At `let at = if boxed { 1 } else { parts.len() };`: In a box the meter is between the label and
/// the percentage.
pub(super) fn render_segment(
    segment: &Segment,
    reset: bool,
    size: u32,
    theme: &gpui_component::Theme,
) -> AnyElement {
    let text_color = tokens::status_bar(segment.key.tone(segment.level), theme);
    let boxed = segment.key.boxed();
    let dark = theme.mode.is_dark();
    let edge = segment.colour.as_deref().and_then(|c| colour(c, dark));
    let mut parts: Vec<AnyElement> = segment
        .parts
        .iter()
        .enumerate()
        .map(|(i, part)| {
            div()
                .id(SharedString::from(format!("usage-{:?}-{i}", segment.key)))
                .when_some(part.model, |d, tone| {
                    d.text_color(tokens::status_bar(tone, theme))
                })
                .when_some(part.tooltip.clone(), |d, tip| {
                    d.tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
                    })
                })
                .child(part.text.clone())
                .into_any_element()
        })
        .collect();
    if let Some(edge) = edge {
        let edge = div()
            .flex_none()
            .w(px(EDGE_WIDTH))
            .h(px(METER_HEIGHT * 2.0 * scale(size)))
            .bg(edge);
        parts.insert(0, edge.into_any_element());
    }
    if let Some(p) = segment.meter {
        let at = if boxed { 1 } else { parts.len() };
        let meter = meter_bar(p, meter_width(size), METER_HEIGHT * scale(size), theme);
        parts.insert(at.min(parts.len()), meter.into_any_element());
    }
    for at in (1..=rules_within(segment)).rev() {
        parts.insert(
            at,
            div()
                .flex_none()
                .w(px(1.0))
                .h(px(METER_HEIGHT * 2.0 * scale(size)))
                .bg(theme.border)
                .into_any_element(),
        );
    }
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(space::XS)
        .whitespace_nowrap()
        .text_color(text_color)
        .when(boxed, |d| {
            d.h(px(BOX_HEIGHT * scale(size)))
                .px(space::XS)
                .border_1()
                .border_color(theme.border)
                .rounded(radius::MD)
        })
        .children(parts)
        .children(
            segment
                .reset
                .clone()
                .filter(|_| reset)
                .map(|text| div().text_color(theme.muted_foreground).child(text)),
        )
        .into_any_element()
}

/// The thin rules between a segment's parts: the token counts have them.
pub(super) fn rules_within(s: &Segment) -> usize {
    match s.key {
        SegmentKey::TokensToday => s.parts.len().saturating_sub(1),
        _ => 0,
    }
}

/// The width a segment takes without its reset time, its gap included.
///
/// At `SegmentKey::TokensToday | SegmentKey::Models => …`: The button round the group.
pub(super) fn segment_width(s: &Segment, size: u32) -> f32 {
    let inner = space::XS.as_f32();
    let parts: f32 = s
        .parts
        .iter()
        .map(|p| text_width(&p.text, size) + inner)
        .sum();
    let meter = s.meter.map_or(0.0, |_| meter_width(size) + inner);
    let frame = match s.key {
        k if k.boxed() => 2.0 * inner + 2.0,
        SegmentKey::TokensToday | SegmentKey::Models => 2.0 * inner + 2.0,
        _ => 0.0,
    };
    // At most two rules.
    #[allow(clippy::cast_precision_loss)]
    let rules = rules_within(s) as f32 * (1.0 + inner);
    let edge = s.colour.as_ref().map_or(0.0, |_| EDGE_WIDTH + inner);
    parts + rules + meter + edge + frame + space::SM.as_f32() - inner
}

impl Ticker {
    /// The groups that show anything, a thin rule between them.
    pub(super) fn render_usage(
        &self,
        shown: &[(&Segment, bool)],
        mut fresh: Option<AnyElement>,
        theme: &gpui_component::Theme,
        size: u32,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let open = self.usage.read(cx).is_open();
        let mut out = Vec::new();
        for group in shown.chunk_by(|a, b| a.0.key.group() == b.0.key.group()) {
            if !out.is_empty() {
                out.push(
                    div()
                        .flex_none()
                        .w(px(1.0))
                        .h(px(BOX_HEIGHT * scale(size)))
                        .bg(theme.border)
                        .into_any_element(),
                );
            }
            let items = group
                .iter()
                .map(|(s, reset)| render_segment(s, *reset, size, theme));
            let item = group[0].0.key.item();
            let (key, name): (&'static str, _) = match group[0].0.key.group() {
                Group::Tokens => (TOKENS, "Tokens today: show the usage table"),
                Group::Models => (MODELS, "The focused Session's model: show the usage table"),
                Group::Limits | Group::Spend | Group::Rest => {
                    for (item, (s, _)) in items.zip(group) {
                        out.push(match s.key.item() {
                            Some(name) => self.render_item(name, item, cx),
                            None => item,
                        });
                        if s.key == SegmentKey::Context {
                            out.extend(fresh.take());
                        }
                    }
                    continue;
                }
            };
            let hover = theme.border;
            let button = div()
                .id(key)
                .role(gpui::accesskit::Role::Button)
                .aria_label(name)
                .relative()
                .flex_none()
                .flex()
                .items_center()
                .h(button_height(size))
                .px(space::XS)
                .rounded(radius::MD)
                .border_1()
                .border_color(if open {
                    theme.primary
                } else {
                    gpui::transparent_black()
                })
                .cursor_pointer()
                .hover(move |d| d.bg(hover))
                .tab_index(0)
                .focus_visible(|d| d.border_color(theme.ring))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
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
                    this.close_processes(window, cx);
                    if !this.usage.read(cx).is_open() {
                        this.usage_state.opener = key;
                    }
                    this.usage.update(cx, |p, pcx| p.toggle(window, pcx));
                }))
                .children(items)
                .child(measure(&self.bounds, key.into()));
            out.push(match item {
                Some(item) => self
                    .with_menu(button, Some(item), key, cx)
                    .into_any_element(),
                None => button.into_any_element(),
            });
        }
        out
    }

    pub(super) fn fresh_offered(
        &self,
        focused: Option<&Focused>,
        segments: &[Segment],
        cx: &gpui::App,
    ) -> Option<(Offer, String)> {
        focused
            .and_then(|f| Some(f.session.as_ref()?.0.clone()))
            .and_then(|s| Some((self.area.read(cx).fresh_offer(&s)?, s)))
            .filter(|_| segments.iter().any(|s| s.key == SegmentKey::Context))
    }

    pub(super) fn fresh_element(
        &self,
        fresh: Option<(Offer, String)>,
        fresh_shown: &[bool],
        compact: bool,
        size: u32,
    ) -> Option<AnyElement> {
        fresh
            .filter(|_| fresh_shown == [true])
            .map(|(offer, session)| {
                let area = &self.area;
                fresh_suggestion(
                    "bar",
                    &session,
                    offer,
                    area,
                    self.window,
                    compact,
                    Some(size),
                )
                .into_any_element()
            })
    }

    /// At `let left_of = self.anchor_of(self.opener, …`: Where the table hangs, from the last
    /// paint.
    ///
    /// At `for key in [TOKENS, MODELS]`: A group that is not painted any more must not be found
    /// where it was.
    pub(super) fn push_right(
        &self,
        segments: &[Segment],
        (segment_shown, reset_shown): (&[bool], &[bool]),
        fresh: Option<AnyElement>,
        theme: &gpui_component::Theme,
        size: u32,
        cx: &mut Context<Self>,
    ) -> (Vec<AnyElement>, Option<f32>) {
        let right: Vec<(&Segment, bool)> = segments
            .iter()
            .zip(segment_shown.iter().zip(reset_shown))
            .filter(|(_, (shown, _))| **shown)
            .map(|(s, (_, reset))| (s, *reset))
            .collect();
        let left_of = self.anchor_of(self.usage_state.opener, USAGE_WIDTH);
        for key in [TOKENS, MODELS] {
            self.bounds.borrow_mut().remove(key);
        }
        let right = self.render_usage(&right, fresh, theme, size, cx);
        (right, left_of)
    }

    pub(super) fn usage_popup(
        &self,
        open: bool,
        left_of: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Deferred> {
        grow("usage-grow", open, true, self.usage.clone(), window, cx).map(|wipe| {
            let place = div().absolute().bottom_full();
            let place = match left_of {
                Some(x) => place.left(px(x)),
                None => place.right(space::SM),
            };
            deferred(place.child(wipe))
        })
    }
}
