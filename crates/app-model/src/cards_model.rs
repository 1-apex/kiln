//! The cards panel's view model (pure, no GPUI): which cards show and in what order, how a body
//! is condensed, and what a card says about itself. The card component and the 8.2 Ticker
//! render [`CardView`]s built here.

mod answers;
mod card_view;
mod condense;
mod panel;
mod pr;
mod view;

pub use answers::{
    How, answer_for, effective_choice, outgoing, primary_option, stepped, with_session,
};
pub use card_view::{card_view, shows_session};
pub use condense::{Condensed, INFO_LINES, condense};
pub use panel::{
    CardFilter, PanelState, PanelTarget, hold_order, is_put_aside, open_counts, visible,
};
pub use pr::{PrLines, checks_line, picture_width, pr_says, successor};
pub use view::{
    CardView, DeliveryView, EvidenceView, OptionRow, Part, Preview, ProposalView, ScriptView,
    delivery_view, is_save, relative_time, sightings, who_line, with_proposal, with_script,
};

pub const INFO_CHARS: usize = 240;
/// Decision cards show their whole body up to this much.
pub const DECISION_LINES: usize = 8;
pub const DECISION_CHARS: usize = 1200;

/// The least width of one of the two pictures of a pull request card.
pub const PICTURE_MIN: f32 = 160.0;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::cards_model::OptionRow;
    use kiln_core::cards::{Card, CardKind, CardOption};
    use kiln_core::time::OffsetDateTime;

    pub(super) fn at(secs: i64) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_800_000_000 + secs).unwrap()
    }

    pub(super) fn card(kind: CardKind, id: &str, secs: i64, ticket: Option<&str>) -> Card {
        let mut c = Card::new(kind, format!("card {id}"), "/w");
        c.id = id.into();
        c.created = at(secs);
        c.ticket = ticket.map(str::to_owned);
        c
    }

    pub(super) fn rows(keys: &[&str], recommended: &str) -> Vec<OptionRow> {
        keys.iter()
            .map(|k| {
                OptionRow::from(&CardOption {
                    key: (*k).into(),
                    label: (*k).into(),
                    recommended: *k == recommended,
                    ..Default::default()
                })
            })
            .collect()
    }
}
