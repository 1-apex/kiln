use std::time::{Duration, Instant};

use gpui::{App, Context, Window};
use kiln_core::cards::Card;
use kiln_core::pr_card::{self, PrFacts, Seen};

use super::{CHECKS_EVERY, CardsPanel};
use crate::cards_model::successor;

#[derive(Default)]
pub(super) struct State {
    /// A redraw is due for the next check.
    pub(super) recheck: bool,
}

impl CardsPanel {
    /// The facts of the open pull request card `id`.
    pub(super) fn pr_of(&self, id: &str, cx: &App) -> Option<PrFacts> {
        let card = self.area.read(cx).cards().iter().find(|c| c.id == id)?;
        PrFacts::of(card).filter(|_| card.is_open())
    }

    /// Merge or Discard: one call to GitHub at a time per card.
    pub(super) fn answer_pr(&mut self, id: String, key: &str, seen: Seen, cx: &mut Context<Self>) {
        self.state.armed = None;
        let blocked = self
            .pr_of(&id, cx)
            .is_some_and(|f| f.merge_blocked().is_some());
        if (key == pr_card::MERGE && blocked) || !self.answering.insert(id.clone()) {
            return;
        }
        // The result stays listed, on the card.
        self.state.answered.insert(id.clone());
        let resolved = self
            .area
            .update(cx, |a, acx| a.answer_pr_card(&id, key, seen, acx));
        cx.spawn(async move |this, cx| {
            let done = resolved.recv_async().await == Ok(true);
            let _ = this.update(cx, |this, cx| {
                this.answering.remove(&id);
                if done {
                    this.pulses.fire(format!("card-{id}"));
                    this.pulses.fire("counts");
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// `M` (`arms`) or Enter on the card showing `seen`: merges when `M` was pressed before on
    /// that. A key not released since its last press is held, and its presses are not counted.
    pub(super) fn press_merge(
        &mut self,
        id: String,
        seen: Seen,
        arms: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.state.held.insert(if arms { "m" } else { "enter" }) {
            return;
        }
        let Some(facts) = self.pr_of(&id, cx) else {
            return;
        };
        if facts.merge_blocked().is_some() || self.answering.contains(&id) {
            return;
        }
        let pressed = (id.clone(), seen.clone());
        if self.state.armed.as_ref() == Some(&pressed) {
            self.answer_pr(id, pr_card::MERGE, seen, cx);
        } else if arms {
            self.state.armed = Some(pressed);
        }
    }

    /// Shows the card's Session and, when that worked, marks the card "In conversation".
    pub(super) fn chat(&mut self, id: String, cx: &mut Context<Self>) {
        self.state.armed = None;
        let window = self.window;
        let session = self.area.read(cx).cards().iter().find(|c| c.id == id);
        let session = session.and_then(|c| c.session.as_ref());
        let session = session.map(|s| s.as_str().to_owned());
        let shown = self
            .area
            .update(cx, |a, acx| a.chat_session(window, session.as_deref(), acx));
        cx.spawn(async move |this, cx| {
            if shown.recv_async().await == Ok(true) {
                let _ = this.update(cx, |this, cx| {
                    this.state.chatting.insert(id);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Asks GitHub about the pull request cards on screen that are due, and arranges the redraw
    /// that asks again. A panel that is not drawn asks nothing.
    pub(super) fn watch_checks(&mut self, drawn: &[String], cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let mut next: Option<Duration> = None;
        for id in drawn {
            let since = self.checked.get(id).map(|(at, _)| now - *at);
            let wait = match since {
                Some(since) if since < CHECKS_EVERY => CHECKS_EVERY - since,
                _ if self.answering.contains(id) => CHECKS_EVERY,
                _ => {
                    self.check(id.clone(), now, cx);
                    CHECKS_EVERY
                }
            };
            next = Some(next.map_or(wait, |n| n.min(wait)));
        }
        if let Some(wait) = next
            && !self.pr_actions.recheck
        {
            self.pr_actions.recheck = true;
            let timer = cx.background_executor().timer(wait);
            cx.spawn(async move |this, cx| {
                timer.await;
                let _ = this.update(cx, |this, cx| {
                    this.pr_actions.recheck = false;
                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub(super) fn check(&mut self, id: String, now: Instant, cx: &mut Context<Self>) {
        let why = self.checked.get(&id).and_then(|(_, why)| why.clone());
        self.checked.insert(id.clone(), (now, why));
        let asked = self.area.update(cx, |a, acx| a.refresh_pr_card(&id, acx));
        cx.spawn(async move |this, cx| {
            let Ok(result) = asked.recv_async().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                let why = match result {
                    Ok(resolved) => {
                        if resolved {
                            this.state.answered.insert(id.clone());
                        }
                        None
                    }
                    Err(e) => Some(format!("Could not ask GitHub: {e}")),
                };
                if let Some(checked) = this.checked.get_mut(&id) {
                    checked.1 = why;
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// A card an agent raised again takes the place of the old one: the keyboard, the typed
    /// text and the "In conversation" mark go with it.
    pub(super) fn follow_replaced(
        &mut self,
        cards: &[Card],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for old in cards.iter().filter(|c| !c.is_open()) {
            let Some(new) = successor(old, cards) else {
                continue;
            };
            if !self.card_focus.contains_key(&new.id)
                && let Some(focus) = self.card_focus.remove(&old.id)
            {
                self.card_focus.insert(new.id.clone(), focus);
            }
            if !self.notes.contains_key(&new.id)
                && let Some((input, _)) = self.notes.remove(&old.id)
            {
                let sub = Self::listen(&input, new.id.clone(), window, cx);
                self.notes.insert(new.id.clone(), (input, sub));
            }
            if self.state.chatting.remove(&old.id) {
                self.state.chatting.insert(new.id.clone());
            }
            for id in self.shown.iter_mut().filter(|id| **id == old.id) {
                id.clone_from(&new.id);
            }
        }
    }
}
