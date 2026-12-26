use gpui::{App, Context, Entity, Subscription, Window, prelude::*};
use gpui_component::input::{InputEvent, InputState};
use kiln_core::cards::{Card, DECISION_META};
use kiln_core::decide::REPLACED;
use kiln_core::scripts::card as script;

use super::{CardCmd, CardsPanel};
use crate::cards_model::{How, OptionRow, answer_for, effective_choice};

impl CardsPanel {
    /// Ctrl+Enter in the text box of card `id` sends it; typing redraws.
    pub(super) fn listen(
        input: &Entity<InputState>,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe_in(
            input,
            window,
            move |this, _, event, window, cx| match event {
                InputEvent::PressEnter {
                    secondary: true, ..
                } => this.on_card(CardCmd::SendText(id.clone()), window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        )
    }

    /// What `cmd` would send: the card, the option key and the text. `None` when nothing.
    pub(super) fn answer_of(
        &self,
        cmd: &CardCmd,
        cx: &App,
    ) -> Option<(String, String, Option<String>)> {
        let id = match cmd {
            CardCmd::Send(id)
            | CardCmd::SendText(id)
            | CardCmd::Other(id)
            | CardCmd::Decline(id) => id,
            _ => return None,
        };
        let card = self.area.read(cx).cards().iter().find(|c| c.id == *id)?;
        if !card.is_open() || script::is_script(card) {
            return None;
        }
        let agent = card.meta["type"] == DECISION_META;
        let text = self
            .notes
            .get(id)
            .map(|(input, _)| input.read(cx).value().to_string())
            .unwrap_or_default();
        let rows: Vec<OptionRow> = card.options.iter().map(OptionRow::from).collect();
        let stored = self.state.chosen.get(id).map(String::as_str);
        let chosen = effective_choice(&rows, stored);
        let how = match cmd {
            CardCmd::SendText(_) => How::FromBox,
            CardCmd::Other(_) => How::Other,
            CardCmd::Decline(_) => How::Decline,
            _ => How::Send,
        };
        let (key, text) = answer_for(agent, how, chosen.as_deref(), &text)?;
        Some((id.clone(), key, text))
    }

    /// Answers a Decision card; what was typed and chosen is kept if that fails.
    pub(super) fn send(
        &mut self,
        id: String,
        key: &str,
        text: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.state.answered.insert(id.clone());
        let resolved = self
            .area
            .update(cx, |a, acx| a.answer_card_option(&id, key, text, acx));
        cx.spawn(async move |this, cx| {
            let sent = resolved.recv_async().await == Ok(true);
            let _ = this.update(cx, |this, cx| {
                if sent {
                    this.notes.remove(&id);
                    this.state.chosen.remove(&id);
                    this.pulses.fire(format!("card-{id}"));
                    this.pulses.fire("counts");
                } else {
                    this.state.answered.remove(&id);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Drops the text boxes of cards that closed without this panel, keeping what was typed.
    pub(super) fn drop_stale_notes(&mut self, cards: &[Card], cx: &App) {
        for card in cards.iter().filter(|c| !c.is_open()) {
            if self.state.answered.contains(&card.id) {
                continue;
            }
            let Some((input, _)) = self.notes.remove(&card.id) else {
                continue;
            };
            let text = input.read(cx).value().trim().to_owned();
            if text.is_empty() {
                continue;
            }
            let how = match &card.resolved {
                Some(r) if r.option_key == REPLACED => "replaced",
                _ => "answered",
            };
            self.lost.push(format!(
                "\"{}\" was {how} before your text was sent: {text}",
                card.title
            ));
        }
    }

    /// The text box of an agent's open card, made when the card is first drawn.
    pub(super) fn note_for(
        &mut self,
        card: &Card,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<InputState>> {
        if !card.is_open() || card.meta["type"] != DECISION_META {
            return None;
        }
        if let Some((input, _)) = self.notes.get(&card.id) {
            return Some(input.clone());
        }
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Anything to add?"));
        let sub = Self::listen(&input, card.id.clone(), window, cx);
        self.notes.insert(card.id.clone(), (input.clone(), sub));
        Some(input)
    }
}
