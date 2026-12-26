use std::collections::HashSet;

use gpui::App;
use kiln_core::cards::Card;
use kiln_core::time::OffsetDateTime;

use super::{CardsPanel, result};
use crate::cards_model::{
    CardView, ProposalView, card_view, effective_choice, shows_session, sightings, visible,
    with_proposal, with_script, with_session,
};

impl CardsPanel {
    pub(super) fn toggle_part(&mut self, id: String, index: usize) {
        self.look
            .grown
            .take_if(|s| s.card == id && s.index >= result::PART_SHOTS);
        self.state.toggle_part(&id, index);
    }

    /// The card views the panel draws in its Cards view, in order.
    pub fn views(&self, cx: &App) -> Vec<CardView> {
        let a = self.area.read(cx);
        let now = OffsetDateTime::now_utc();
        let listed = self.listed(cx);
        visible(a.cards(), &self.state, a.detail_ticket())
            .iter()
            .map(|c| self.view_of(c, now, &listed, cx))
            .collect()
    }

    /// The Sessions with a live card.
    pub(super) fn listed(&self, cx: &App) -> HashSet<String> {
        let records = self.area.read(cx).session_card_records();
        records.into_iter().map(|r| r.id.clone()).collect()
    }

    pub(super) fn view_of(
        &self,
        c: &Card,
        now: OffsetDateTime,
        listed: &HashSet<String>,
        cx: &App,
    ) -> CardView {
        let a = self.area.read(cx);
        let mut v = card_view(c, self.state.expanded.contains(&c.id), now);
        v.delivery = a.delivery_view(&c.id);
        let open = c
            .session
            .as_ref()
            .and_then(|s| a.session_terminal(s.as_str()));
        v.show_session = shows_session(&v, listed);
        v.unfolded = self.state.unfolded.contains(&c.id);
        v.chosen = effective_choice(&v.rows, self.state.chosen.get(&c.id).map(String::as_str));
        v.noted = self
            .notes
            .get(&c.id)
            .is_some_and(|(input, _)| !input.read(cx).value().trim().is_empty());
        v.chatting = self.state.chatting.contains(&c.id);
        v.part_open = self.state.parts_open.get(&c.id).copied();
        v.wide = self.look.wide.as_ref() == Some(&c.id);
        let grown = self.look.grown.as_ref().filter(|s| s.card == c.id);
        v.grown = grown.map(|s| s.index);
        if let Some(pr) = &mut v.pr {
            pr.busy = self.answering.contains(&c.id);
            pr.armed = self.state.armed.as_ref().is_some_and(|(id, _)| *id == c.id);
            pr.trouble = self.checked.get(&c.id).and_then(|(_, why)| why.clone());
        }
        let v = with_script(with_session(v, c, open), c, self.scripts.get(&c.id));
        if v.proposal.is_none() {
            return v;
        }
        let preview = self.previews.get(&c.id).map(|(_, p)| p.clone());
        let read = ProposalView {
            sightings: sightings(c, |session| a.session_terminal(session).map(|(n, _)| n)),
            seen: preview
                .as_ref()
                .is_some_and(|p| self.seen.get(&c.id) == Some(&p.fingerprint)),
            busy: self.saving.contains(&c.id),
            preview,
            ..ProposalView::default()
        };
        with_proposal(v, c, read)
    }
}
