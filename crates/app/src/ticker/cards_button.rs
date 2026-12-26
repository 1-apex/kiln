use gpui::{AnyElement, ClickEvent, Context, SharedString, div, prelude::*};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{ActiveTheme, Icon, Selectable as _, Sizable as _};

use super::layout::{bar_content, button_height, measure};
use super::{CARDS, Ticker};
use crate::motion::pulse;
use crate::status_bar_model::Tone;
use crate::ticker_model::{Arrivals, CardButton};
use crate::tokens::{self, space};

#[derive(Default)]
pub(super) struct State {
    arrivals: Arrivals,
}

impl Ticker {
    pub(super) fn pulse_arrivals(&mut self, cx: &mut Context<Self>) {
        if let Some(keys) = self.area.read(cx).chip_keys()
            && !self.cards_state.arrivals.update(keys).is_empty()
        {
            self.pulses.fire(CARDS);
        }
    }

    /// The one card button, always there: it opens the card panel on what is most urgent, and
    /// closes it.
    pub(super) fn render_cards_button(
        &self,
        card: CardButton,
        size: u32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let panel = self.cards_panel.read(cx);
        let open = panel.is_open(cx) && panel.origin() == Some(CARDS);
        let CardButton {
            text,
            name,
            emphasis,
            target,
        } = card;
        let button = Button::new(CARDS)
            .small()
            .h(button_height(size))
            .child(bar_content(
                size,
                Some(Icon::empty().path("icons/inbox.svg")),
                text.clone().map(SharedString::from),
            ))
            .selected(open)
            .tooltip(name.clone())
            .accessibility_label(name)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.cards_panel.update(cx, |p, pcx| {
                    if !p.close_from(CARDS, window, pcx) {
                        p.show(target, Some(CARDS), pcx);
                    }
                });
            }));
        let button = if emphasis {
            button.primary()
        } else {
            button.outline()
        };
        let button = match text {
            Some(_) => button.when(!emphasis, |b| {
                b.text_color(tokens::status_bar(Tone::Status, &theme))
            }),
            None => button.w(button_height(size)).px_0(),
        };
        let holder = div()
            .relative()
            .child(button)
            .child(measure(&self.bounds, CARDS.into()))
            .children(pulse(
                "cards-pulse",
                self.pulses.count(CARDS),
                theme.primary,
            ));
        div()
            .flex_none()
            .pl(space::SM)
            .child(self.with_menu(holder, Some(CARDS), CARDS, cx))
            .into_any_element()
    }
}
