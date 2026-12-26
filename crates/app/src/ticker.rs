//! The status bar (8.2, 19.1): the one strip along the bottom of a window's terminal area. From
//! the left: the focused terminal's folder, branch and Working Doc; the card button, which names
//! what needs you most ([`crate::ticker_model`]); and usage ([`crate::status_bar_model`]), in
//! groups with a rule between them. A click on the tokens or models grows the usage table
//! ([`crate::usage_panel`]). After the terminal's buttons, the check button says how the Session's
//! last test run went and grows its log ([`crate::checks_panel`]). The card button grows the card
//! panel out of itself and pulses when something new arrives. The bar is there while the window
//! has a terminal or anything to say. When the bar is narrow the least important parts drop.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, Bounds, Context, CursorStyle, Entity, FocusHandle, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Render, SharedString, Window, canvas,
    deferred, div, prelude::*, px,
};
use gpui_component::{ActiveTheme, IconNamed};
use kiln_core::session::Binding;
use kiln_core::terminal::TerminalId;
use kiln_core::time::OffsetDateTime;
use kiln_core::windows::WindowId;

use crate::activity_feed::ActivityFeed;
use crate::bar_menu::{BarMenu, MenuEntry};
use crate::cards_panel::CardsPanel;
use crate::checks_panel::{self, CHECKS_WIDTH, ChecksPanel, RunEnds};
use crate::live_card::{FRESH_LABEL, fresh_suggestion};
use crate::motion::{grow, settle};
use crate::processes_panel::{PROCESSES_WIDTH, ProcessesPanel, button_label};
use crate::start_box::account_label;
use crate::status_bar_model::{self, Group, ITEMS, RESET_PRIORITY, Segment, SegmentKey, fit};
use crate::terminal_area::{AreaEvent, TerminalArea};
use crate::terminal_header::Header;
use crate::ticker_model::{Arrivals, TickerItem, card_button};
use crate::tokens::space;
use crate::ui::{Pulses, paint_probe};
use crate::usage_panel::{USAGE_WIDTH, UsagePanel};

use layout::{Place, fit_fresh, icon_side, panel_left, place_label, scale, text_width};
use resize::Resize;
use usage::segment_width;

mod activity;
mod cards_button;
mod checks;
mod layout;
mod menu;
mod resize;
mod usage;

pub use layout::strip_height;
pub(crate) use layout::{bar_content, button_height, measure};
pub(crate) use usage::meter_bar;

const HANDLE_HEIGHT: f32 = 4.0;
/// How often the time until a limit resets is redrawn.
const COUNTDOWN_EVERY: Duration = Duration::from_secs(30);
/// The check button goes after the usage figures and before the Ticket buttons.
const CHECKS_PRIORITY: u8 = 150;
/// The Activity button drops just before the check button.
const ACTIVITY_PRIORITY: u8 = CHECKS_PRIORITY - 1;
/// Its scope goes first, then the changed count: both before the reset times.
const SCOPE_PRIORITY: u8 = RESET_PRIORITY - 2;
const CHANGED_PRIORITY: u8 = RESET_PRIORITY - 1;

/// What the bar shows about the focused terminal.
struct Focused {
    id: TerminalId,
    header: Header,
    /// Its Session's ID and Ticket binding, with the label of the Ticket button.
    session: Option<(String, Binding, String)>,
    claude: bool,
}

pub struct Ticker {
    area: Entity<TerminalArea>,
    window: WindowId,
    cards_panel: Entity<CardsPanel>,
    /// Where the strip and its buttons were last painted, so the panel can grow out of one.
    bounds: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    arrivals: Arrivals,
    pulses: Pulses,
    usage: Entity<UsagePanel>,
    /// The part of the bar that last opened the usage table: it hangs from there.
    opener: &'static str,
    checks: Entity<ChecksPanel>,
    processes: Entity<ProcessesPanel>,
    /// The activity log of this window, which the Activity button opens.
    feed: Entity<ActivityFeed>,
    run_ends: RunEnds,
    /// The account of the Session focused last, whose figures a shell or file leaves standing.
    account: RefCell<Option<String>>,
    resize: Option<Resize>,
    resize_over: f32,
    menu: Entity<BarMenu>,
    item_focus: HashMap<&'static str, FocusHandle>,
}

/// The parts of the bar that open the usage table.
const TOKENS: &str = "usage-tokens";
const MODELS: &str = "usage-models";
/// The key of the usage section in `bounds`.
const USAGE: &str = "usage";
/// The key of the "running" button in `bounds`.
const RUNNING: &str = "running";
/// The check button, which opens its log.
const CHECKS: &str = "checks";
/// The Activity button.
const ACTIVITY: &str = "activity";

/// The card button, which the panel grows out of.
const CARDS: &str = "cards";

/// The key of the strip itself in `bounds`.
const STRIP: &str = "strip";
const RESIZE: &str = "status-resize";

impl Ticker {
    pub fn new(
        area: Entity<TerminalArea>,
        window: WindowId,
        cards_panel: Entity<CardsPanel>,
        feed: Entity<ActivityFeed>,
        win: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&area, |_, _, cx| cx.notify()).detach();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(COUNTDOWN_EVERY).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        let bounds: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>> = Rc::default();
        let openers = bounds.clone();
        let on_opener = Box::new(move |at| {
            let bounds = openers.borrow();
            [TOKENS, MODELS]
                .iter()
                .any(|key| bounds.get(*key).is_some_and(|b| b.contains(&at)))
        });
        let usage = cx.new(|cx| UsagePanel::new(area.clone(), window, on_opener, cx));
        cx.observe(&usage, |_, _, cx| cx.notify()).detach();
        let openers = bounds.clone();
        let on_button = Box::new(move |at| {
            openers
                .borrow()
                .get(CHECKS)
                .is_some_and(|b| b.contains(&at))
        });
        let checks = cx.new(|cx| ChecksPanel::new(area.clone(), window, on_button, cx));
        cx.observe(&checks, |_, _, cx| cx.notify()).detach();
        cx.observe(&feed, |_, _, cx| cx.notify()).detach();
        let openers = bounds.clone();
        let on_running = Box::new(move |at| {
            openers
                .borrow()
                .get(RUNNING)
                .is_some_and(|b| b.contains(&at))
        });
        let processes = cx.new(|cx| ProcessesPanel::new(area.clone(), window, on_running, win, cx));
        cx.observe(&processes, |_, _, cx| cx.notify()).detach();
        let menu = cx.new(BarMenu::new);
        cx.observe(&menu, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&menu, |this, _, entry: &MenuEntry, cx| {
            let entry = entry.clone();
            this.area
                .update(cx, |_, cx| cx.emit(AreaEvent::BarChoice(entry)));
        })
        .detach();
        Self {
            menu,
            item_focus: ITEMS
                .iter()
                .map(|&(name, _)| (name, cx.focus_handle().tab_index(0).tab_stop(true)))
                .collect(),
            processes,
            feed,
            checks,
            run_ends: RunEnds::default(),
            account: RefCell::default(),
            resize: None,
            resize_over: 0.0,
            usage,
            opener: TOKENS,
            area,
            window,
            cards_panel,
            bounds,
            arrivals: Arrivals::default(),
            pulses: Pulses::default(),
        }
    }

    /// Where the panel grown from chip `id` starts, from the strip's left edge.
    pub fn anchor(&self, id: &str, width: f32) -> Option<f32> {
        self.anchor_of(id, width)
    }

    fn anchor_of(&self, id: &str, width: f32) -> Option<f32> {
        let bounds = self.bounds.borrow();
        let (chip, strip) = (bounds.get(id)?, bounds.get(STRIP)?);
        Some(panel_left(
            chip.left().as_f32(),
            strip.left().as_f32(),
            strip.size.width.as_f32(),
            width,
        ))
    }

    /// The usage table of this window.
    pub fn usage_panel(&self) -> &Entity<UsagePanel> {
        &self.usage
    }

    /// The check log of this window.
    pub fn checks_panel(&self) -> &Entity<ChecksPanel> {
        &self.checks
    }

    /// The list of what was left running, of this window.
    pub fn processes_panel(&self) -> &Entity<ProcessesPanel> {
        &self.processes
    }

    /// Closes the list of processes: another panel of the bar is opening.
    fn close_processes(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.processes.update(cx, |p, pcx| {
            if p.is_open() {
                p.dismiss(window, pcx);
            }
        });
    }

    /// Where a part of the bar was last painted.
    #[cfg(test)]
    pub fn painted(&self, key: &str) -> Option<Bounds<Pixels>> {
        self.bounds.borrow().get(key).copied()
    }

    /// The focused pane's terminal; `None` when its tab is a document, diff or file.
    ///
    /// At `let header = …`: Until the first poll, the folder the shell was started in.
    fn focused(&self, cx: &gpui::App) -> Option<Focused> {
        let area = self.area.read(cx);
        let layout = area.windows().layout(self.window)?;
        let pane = layout.pane(layout.focus())?;
        let id = pane.tabs.get(pane.active)?.terminal;
        let handle = area.view(id)?.read(cx).handle();
        let header = area.header(id).cloned().unwrap_or_else(|| Header {
            folder: handle.spec().cwd.clone(),
            ..Header::default()
        });
        let session = area
            .chips()
            .into_iter()
            .find(|c| c.terminal == id)
            .map(|c| {
                let name = if c.title.is_empty() {
                    c.label
                } else {
                    format!("{}  {}", c.label, c.title)
                };
                (c.session, c.binding, name)
            });
        Some(Focused {
            id,
            header,
            session,
            claude: handle.runs_claude(),
        })
    }

    /// The usage section's parts now, for the focused terminal of this window.
    ///
    /// At `let attention = self.area.read(cx).attention();`: A cleared conversation's last reading
    /// is the old one's.
    pub fn segments(&self, cx: &gpui::App) -> Vec<Segment> {
        let focused = self.focused(cx);
        let area = self.area.read(cx);
        if let Some(f) = &focused
            && let Some((session, ..)) = &f.session
        {
            *self.account.borrow_mut() = area.session_account(f.id, session);
        }
        let account = self.account.borrow().clone();
        let total = area.usage();
        let report = total.of(account.as_deref());
        let session = focused
            .as_ref()
            .filter(|f| f.claude)
            .and_then(|f| f.session.as_ref())
            .map(|(session, ..)| session);
        let mut status = session.and_then(|s| total.statuses.get(s)).cloned();
        let attention = self.area.read(cx).attention();
        if session
            .and_then(|s| attention.get(s))
            .is_some_and(|a| a.cleared)
            && let Some(status) = &mut status
        {
            status.context_percentage = None;
        }
        let segments =
            status_bar_model::segments(&report, status.as_ref(), OffsetDateTime::now_utc());
        let further = area.settings().map(|s| s.accounts.clone());
        let Some(further) = further.filter(|a| !a.is_empty()) else {
            return status_bar_model::visible(segments, area.status_bar_hidden());
        };
        let (name, colour) = account_label(area.account_names(), &further, account.as_deref());
        status_bar_model::with_account(
            segments,
            area.status_bar_hidden(),
            Segment::account(name, colour),
        )
    }

    /// Whether the status bar item `name` is switched on.
    fn shows(&self, name: &str, cx: &gpui::App) -> bool {
        status_bar_model::is_shown(self.area.read(cx).status_bar_hidden(), name)
    }

    /// The items the strip shows now.
    pub fn items(&self, cx: &gpui::App) -> Vec<TickerItem> {
        self.area.read(cx).ticker_items()
    }
}

/// Longest a Ticket name may get.
const PLACE_MAX: f32 = 220.0;

/// An icon by its asset path.
struct SharedIcon(SharedString);

impl IconNamed for SharedIcon {
    fn path(self) -> SharedString {
        self.0
    }
}

impl Render for Ticker {
    /// At `let mut places: Vec<(Place, String)> = …`: What fits beside the card button, from the
    /// width the bar had when last painted.
    ///
    /// At `let log_left = self.anchor_of(CHECKS, …`: Where the log hangs, from the last paint.
    ///
    /// At `let left_of = self.anchor_of(self.opener, …`: Where the table hangs, from the last
    /// paint.
    ///
    /// At `for key in [TOKENS, MODELS]`: A group that is not painted any more must not be found
    /// where it was.
    ///
    /// At `if old.is_none_or(|o| o.size.width != …`: What fits was decided with the old width: draw
    /// again.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(keys) = self.area.read(cx).chip_keys()
            && !self.arrivals.update(keys).is_empty()
        {
            self.pulses.fire(CARDS);
        }
        for session in self.run_ends.update(self.area.read(cx).digests()) {
            self.pulses.fire(format!("{CHECKS}:{session}"));
        }
        let card = card_button(&self.items(cx));
        let focused = self.focused(cx);
        let check = self.check_label(cx).zip(
            focused
                .as_ref()
                .and_then(|f| Some(f.session.as_ref()?.0.clone())),
        );
        let segments = self.segments(cx);
        let fresh = focused
            .as_ref()
            .and_then(|f| Some(f.session.as_ref()?.0.clone()))
            .and_then(|s| Some((self.area.read(cx).fresh_offer(&s)?, s)))
            .filter(|_| segments.iter().any(|s| s.key == SegmentKey::Context));
        let activity = self.shows("activity", cx)
            && focused.as_ref().is_some_and(|f| f.claude)
            && self.feed.read(cx).has_steps(cx);
        let open = self.usage.read(cx).is_open();
        let log_open = self.checks.read(cx).is_open();
        let running = button_label(self.area.read(cx).left_running().count())
            .filter(|_| self.shows("running", cx));
        let list_open = self.processes.read(cx).is_open();
        let theme = cx.theme().clone();
        let size = self.size(cx);
        let height = button_height(size).as_f32();

        let mut places: Vec<(Place, String)> = focused.as_ref().map_or_else(Vec::new, |f| {
            [Place::Ticket, Place::Link, Place::DocSource, Place::Doc]
                .into_iter()
                .filter_map(|p| Some((p, place_label(p, f)?)))
                .collect()
        });
        places.extend(running.map(|label| (Place::Running, label)));
        let gap = space::SM.as_f32();
        let widths: Vec<(u8, f32)> = places
            .iter()
            .map(|(p, text)| {
                let width = (text_width(text, size) + 2.0 * gap).min(PLACE_MAX * scale(size));
                (p.priority(), width + gap)
            })
            .chain(
                segments
                    .iter()
                    .map(|s| (s.key.priority(), segment_width(s, size))),
            )
            .chain(segments.iter().map(|s| {
                let width = s.reset.as_ref().map_or(0.0, |r| text_width(r, size));
                (RESET_PRIORITY, width + space::XS.as_f32())
            }))
            .chain(activity.then_some((ACTIVITY_PRIORITY, height + gap)))
            .chain(check.iter().flat_map(|(label, _)| {
                let part = |p: &Option<String>| p.as_ref().map_or(0.0, |t| text_width(t, size));
                let stale = label
                    .changed
                    .as_ref()
                    .map_or(0.0, |_| text_width(checks_panel::STALE_SHORT, size));
                let button =
                    text_width(&label.result, size) + stale + icon_side(size).as_f32() + 3.0 * gap;
                [
                    (CHECKS_PRIORITY, button),
                    (SCOPE_PRIORITY, part(&label.scope) + space::XS.as_f32()),
                    (CHANGED_PRIORITY, (part(&label.changed) - stale).max(0.0)),
                ]
            }))
            .chain(fresh.iter().map(|_| {
                let width = text_width(FRESH_LABEL, size) + height + 4.0 * gap;
                (SegmentKey::Context.priority(), width)
            }))
            .collect();
        let mut groups: Vec<Group> = segments.iter().map(|s| s.key.group()).collect();
        groups.dedup();
        #[allow(clippy::cast_precision_loss)]
        let rules = groups.len().saturating_sub(1) as f32 * (gap + 1.0);
        let width = self
            .bounds
            .borrow()
            .get(STRIP)
            .map_or(f32::MAX, |b| b.size.width.as_f32());
        let button_width = card.text.as_ref().map_or(height, |t| {
            text_width(t, size) + icon_side(size).as_f32() + 4.0 * gap
        });
        let available = width - (button_width + gap) - 3.0 * gap - rules;
        let (compact, shown) = if fresh.is_some() {
            fit_fresh(&widths, 2.0 * height + gap, available)
        } else {
            (false, fit(&widths, available))
        };
        let (place_shown, shown) = shown.split_at(places.len());
        let (segment_shown, shown) = shown.split_at(segments.len());
        let (reset_shown, shown) = shown.split_at(segments.len());
        let (activity_shown, shown) = shown.split_at(usize::from(activity));
        let (check_shown, fresh_shown) = shown.split_at(if check.is_some() { 3 } else { 0 });
        let fresh = fresh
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
            });

        let cluster = || {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(space::SM)
                .px(space::SM)
        };
        let mut running = None;
        let mut left: Vec<AnyElement> = Vec::new();
        for ((place, label), shown) in places.into_iter().zip(place_shown) {
            match &focused {
                _ if !*shown => {}
                _ if place == Place::Running => running = Some(label),
                Some(f) => left.push(self.render_place(place, label, f, size)),
                None => {}
            }
        }
        let log_left = self.anchor_of(CHECKS, CHECKS_WIDTH);
        self.bounds.borrow_mut().remove(CHECKS);
        if let (Some((label, session)), [true, scope, changed]) = (check, check_shown) {
            left.push(self.render_checks(&label, session, *scope, *changed, size, cx));
        }
        self.bounds.borrow_mut().remove(ACTIVITY);
        if activity_shown == [true] {
            left.push(self.render_activity(size, cx));
        }
        let list_left = self.anchor_of(RUNNING, PROCESSES_WIDTH);
        self.bounds.borrow_mut().remove(RUNNING);
        if let Some(label) = running {
            left.push(self.render_running(label, size, cx));
        }
        let right: Vec<(&Segment, bool)> = segments
            .iter()
            .zip(segment_shown.iter().zip(reset_shown))
            .filter(|(_, (shown, _))| **shown)
            .map(|(s, (_, reset))| (s, *reset))
            .collect();
        let left_of = self.anchor_of(self.opener, USAGE_WIDTH);
        for key in [TOKENS, MODELS] {
            self.bounds.borrow_mut().remove(key);
        }
        let right = self.render_usage(&right, fresh, &theme, size, cx);
        let table = grow("usage-grow", open, true, self.usage.clone(), window, cx).map(|wipe| {
            let place = div().absolute().bottom_full();
            let place = match left_of {
                Some(x) => place.left(px(x)),
                None => place.right(space::SM),
            };
            deferred(place.child(wipe))
        });
        let log = grow(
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
        });
        let list = grow(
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
        });
        let strip_bounds = self.bounds.clone();
        let view = cx.entity().downgrade();
        let measure_strip = canvas(
            move |b, window, _| {
                let old = strip_bounds.borrow_mut().insert(STRIP.into(), b);
                if old.is_none_or(|o| o.size != b.size) {
                    window.on_next_frame(move |_, cx| {
                        let _ = view.update(cx, |_, cx| cx.notify());
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top(px(-1.0))
        .bottom_0()
        .left_0()
        .w_full();
        let (moved, released) = (cx.entity().downgrade(), cx.entity().downgrade());
        let follow_pointer = canvas(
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
        .absolute();
        let handle = div()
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
            .child(measure(&self.bounds, RESIZE.into()));
        #[allow(clippy::cast_precision_loss, reason = "a text size")]
        let text = px(size as f32);
        let stretch = settle("status-stretch", self.resize_over, window, cx);
        let strip = div()
            .id("ticker")
            .relative()
            .flex_none()
            .w_full()
            .h(px((strip_height(size) + stretch).max(0.0)))
            .flex()
            .items_center()
            .overflow_hidden()
            .text_size(text)
            .border_t_1()
            .border_color(theme.border)
            .text_color(theme.foreground)
            .child(paint_probe("ticker"))
            .child(measure_strip)
            .children((!left.is_empty()).then(|| {
                let places = cluster().relative().children(left);
                #[cfg(test)]
                let places = places.child(measure(&self.bounds, "places".into()));
                places
            }))
            .child(self.render_cards_button(card, size, cx))
            .child(div().flex_1().min_w_0())
            .children((!right.is_empty()).then(|| {
                cluster()
                    .relative()
                    .children(right)
                    .child(measure(&self.bounds, USAGE.into()))
            }))
            .child(handle)
            .child(follow_pointer);
        let strip = self.with_menu(strip, None, STRIP, cx);
        if let Some(settings) = self.area.read(cx).settings() {
            self.menu.update(cx, |menu, _| menu.sync(settings));
        }
        div()
            .relative()
            .w_full()
            .child(strip)
            .children(table)
            .children(log)
            .children(list)
            .child(self.menu.clone())
            .into_any_element()
    }
}
