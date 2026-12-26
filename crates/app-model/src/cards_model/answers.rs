use super::CardView;
use super::OptionRow;
use super::who_line;
use kiln_core::cards::{ANSWERED_FROM, Card, CardKind, CardOption, DECLINE, OTHER, PASSED};
use kiln_core::drift::short_id;
use kiln_core::pr_card;
use kiln_core::scripts::card as script;
use kiln_core::session::short_id as id_end;
use kiln_core::terminal::TerminalId;

/// Names the Session in the header and in a title that named it by its ID the same way: the
/// number of its terminal while that is open, else the end of its ID.
pub fn with_session(mut view: CardView, card: &Card, open: Option<(u32, TerminalId)>) -> CardView {
    if let Some(s) = &card.session {
        let number = open.map(|(n, _)| n);
        view.who = who_line(card, number);
        let name = number.map_or_else(|| id_end(s.as_str()).to_owned(), |n| n.to_string());
        view.title = view.title.replace(
            &format!("Session {}", short_id(s.as_str())),
            &format!("Session {name}"),
        );
    }
    view.terminal = open;
    view
}

/// What Enter does on a focused card: a Decision's recommended option, else its first; an Info card's `dismiss` (never
/// a side effect such as `attach`), else its first option.
pub fn primary_option(card: &Card) -> Option<&CardOption> {
    match card.kind {
        CardKind::Decision => card
            .options
            .iter()
            .find(|o| o.recommended)
            .or_else(|| card.options.first()),
        CardKind::Info => card
            .options
            .iter()
            .find(|o| o.key == "dismiss")
            .or_else(|| card.options.first()),
    }
}

/// What sending a card does, as the option key and the text that goes with it. `agent` cards
/// take a note or an answer of the user's own; `from_box` is Ctrl+Enter in the text box, which
/// alone sends the text as that answer. `None` when there is nothing to send.
pub fn outgoing(
    agent: bool,
    chosen: Option<&str>,
    text: &str,
    from_box: bool,
) -> Option<(String, Option<String>)> {
    let text = Some(text.trim()).filter(|t| agent && !t.is_empty());
    match chosen {
        Some(key) => Some((key.to_owned(), text.map(str::to_owned))),
        None if from_box => text.map(|t| (OTHER.to_owned(), Some(t.to_owned()))),
        None => None,
    }
}

pub fn effective_choice(rows: &[OptionRow], stored: Option<&str>) -> Option<String> {
    stored
        .filter(|key| rows.iter().any(|r| r.key == *key))
        .map(str::to_owned)
}

pub fn stepped(rows: &[OptionRow], current: Option<&str>, by: i32) -> Option<String> {
    let at = current.and_then(|key| rows.iter().position(|r| r.key == key));
    let to = match at {
        Some(at) => at.saturating_add_signed(by as isize).min(rows.len() - 1),
        None => rows.iter().position(|r| r.recommended).unwrap_or(0),
    };
    rows.get(to).map(|r| r.key.clone())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Send,
    FromBox,
    Other,
    Decline,
}

pub fn answer_for(
    agent: bool,
    how: How,
    chosen: Option<&str>,
    text: &str,
) -> Option<(String, Option<String>)> {
    match how {
        How::Other => outgoing(agent, None, text, true),
        How::Decline if agent => Some((
            DECLINE.to_owned(),
            outgoing(agent, Some(OTHER), text, false)?.1,
        )),
        How::Decline => None,
        How::Send | How::FromBox => outgoing(agent, chosen, text, how == How::FromBox),
    }
}

/// The answer a resolved card shows: the option's label and the note, and the phone it came from.
pub(super) fn answer_given(card: &Card) -> Option<String> {
    let said = answer_said(card)?;
    Some(match card.meta[ANSWERED_FROM].as_str() {
        Some(phone) => format!("{said}. Answered from {phone}"),
        None => said,
    })
}

pub(super) fn answer_said(card: &Card) -> Option<String> {
    let r = card.resolved.as_ref()?;
    let note = r.text.as_deref();
    if r.option_key == PASSED {
        let why = match card.meta["passed_reason"].as_str() {
            Some("ticket_closed") => "Ticket closed",
            _ => "Session ended",
        };
        return Some(match note {
            Some(answer) => format!("Passed: {answer}. {why}"),
            None => format!("Passed. {why}"),
        });
    }
    if pr_card::is_pr(card) {
        return Some(match note {
            Some(pr_card::MERGED) => "Merged".to_owned(),
            Some(pr_card::CLOSED) => "Closed".to_owned(),
            _ => r.option_key.clone(),
        });
    }
    let label = match r.option_key.as_str() {
        OTHER => return Some(format!("Something else: {}", note.unwrap_or_default())),
        DECLINE => "Declined".to_owned(),
        key => card
            .options
            .iter()
            .find(|o| o.key == key)
            .filter(|_| card.kind == CardKind::Decision && !script::is_script(card))
            .map_or_else(|| key.to_owned(), |o| o.label.clone()),
    };
    Some(match note {
        Some(note) => format!("{label}. Note: {note}"),
        None => label,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::cards_model::How;
    use crate::cards_model::OptionRow;
    use crate::cards_model::PanelState;
    use crate::cards_model::answer_for;
    use crate::cards_model::answers::answer_given;
    use crate::cards_model::card_view;
    use crate::cards_model::effective_choice;
    use crate::cards_model::open_counts;
    use crate::cards_model::outgoing;
    use crate::cards_model::stepped;
    use crate::cards_model::tests::{at, card, rows};
    use crate::cards_model::visible;
    use kiln_core::cards::{CardKind, CardOption, DECISION_META, DECLINE, Resolution};

    #[test]
    fn a_card_answered_from_a_phone_says_so() {
        let mut c = card(CardKind::Decision, "p", 0, None);
        c.resolved = Some(Resolution {
            option_key: DECLINE.into(),
            text: None,
            at: at(1),
        });
        assert_eq!(answer_given(&c).as_deref(), Some("Declined"));
        kiln_core::cards::set_answered_from(&mut c, "Pixel");
        assert_eq!(
            answer_given(&c).as_deref(),
            Some("Declined. Answered from Pixel")
        );
    }

    #[test]
    fn sending_takes_the_chosen_row_or_the_typed_answer() {
        let send = |agent, chosen, text, from_box| outgoing(agent, chosen, text, from_box);
        let owned = |k: &str, t: Option<&str>| Some((k.to_owned(), t.map(str::to_owned)));
        assert_eq!(
            send(true, Some("1"), " why ", false),
            owned("1", Some("why"))
        );
        assert_eq!(send(true, Some("1"), "why", true), owned("1", Some("why")));
        assert_eq!(send(true, None, "mine", true), owned("other", Some("mine")));
        assert_eq!(
            send(true, None, "mine", false),
            None,
            "Enter needs a choice"
        );
        assert_eq!(send(true, None, "  ", true), None);
        assert_eq!(send(false, Some("keep"), "x", false), owned("keep", None));
        assert_eq!(send(false, None, "x", true), None);
    }

    #[test]
    fn the_default_is_marked_and_not_chosen() {
        let mut c = card(CardKind::Decision, "d", 0, None);
        c.options = ["1", "2"]
            .map(|k| CardOption {
                key: k.into(),
                label: k.into(),
                recommended: k == "2",
                ..Default::default()
            })
            .to_vec();
        let v = card_view(&c, false, at(0));
        let tags: Vec<_> = v.rows.iter().map(OptionRow::tag).collect();
        assert_eq!(tags, [None, Some("default")]);
        assert_eq!(v.chosen, None);
        assert_eq!(effective_choice(&v.rows, None), None);
        assert_eq!(effective_choice(&v.rows, Some("9")), None);
        assert_eq!(effective_choice(&v.rows, Some("1")).as_deref(), Some("1"));
    }

    #[test]
    fn arrows_move_the_choice_and_stop_at_the_ends() {
        let three = rows(&["1", "2", "3"], "2");
        let to = |from, by| stepped(&three, from, by);
        assert_eq!(to(Some("2"), 1).as_deref(), Some("3"));
        assert_eq!(to(Some("3"), 1).as_deref(), Some("3"));
        assert_eq!(to(Some("1"), -1).as_deref(), Some("1"));
        assert_eq!(to(None, 1).as_deref(), Some("2"));
        let none = rows(&["1", "2", "3"], "");
        assert_eq!(stepped(&none, None, 1).as_deref(), Some("1"));
        assert_eq!(stepped(&[], None, 1), None);
    }

    #[test]
    fn the_other_answers_are_as_before() {
        let owned = |k: &str, t: Option<&str>| Some((k.to_owned(), t.map(str::to_owned)));
        assert_eq!(
            answer_for(true, How::Other, None, " rather not "),
            owned("other", Some("rather not"))
        );
        assert_eq!(
            answer_for(true, How::Decline, None, ""),
            owned("decline", None)
        );
        assert_eq!(answer_for(true, How::Send, Some("2"), ""), owned("2", None));
        assert_eq!(answer_for(false, How::Decline, None, ""), None);
    }

    #[test]
    fn put_aside_cards_leave_the_count_and_an_answered_card_stays_folded() {
        let mut aside = card(CardKind::Decision, "aside", 0, None);
        aside.put_aside = true;
        let mut done = card(CardKind::Decision, "done", 10, None);
        done.answer = Some("Keep it.".into());
        done.body_md = "Detail".into();
        done.meta = serde_json::json!({"type": DECISION_META});
        done.options = vec![CardOption {
            key: "1".into(),
            label: "Keep".into(),
            ..Default::default()
        }];
        done.resolved = Some(Resolution {
            option_key: "1".into(),
            at: at(20),
            text: Some("not yet".into()),
        });
        let cards = vec![aside, done];
        assert_eq!(open_counts(&cards), (0, 0));
        let mut state = PanelState::default();
        assert_eq!(visible(&cards, &state, None).len(), 1);
        state.answered.insert("done".into());
        assert_eq!(visible(&cards, &state, None).len(), 2);
        let v = card_view(&cards[1], false, at(30));
        assert_eq!(v.resolved.as_deref(), Some("Keep. Note: not yet"));
        assert_eq!((v.answer, v.evidence), (None, None));
        assert!(v.body.text.is_empty() && v.rows.is_empty());
        assert!(card_view(&cards[0], false, at(30)).put_aside);
    }

    #[test]
    fn a_passed_card_shows_the_answer_and_why() {
        let mut c = card(CardKind::Decision, "p", 0, None);
        c.meta = serde_json::json!({"passed_reason": "session_ended"});
        c.resolved = Some(Resolution {
            option_key: "passed".into(),
            text: Some("yes".into()),
            at: at(1),
        });
        assert_eq!(
            answer_given(&c).as_deref(),
            Some("Passed: yes. Session ended")
        );
        c.meta = serde_json::json!({"type": "drift", "passed_reason": "ticket_closed"});
        c.resolved = Some(Resolution {
            option_key: "passed".into(),
            text: None,
            at: at(1),
        });
        assert_eq!(answer_given(&c).as_deref(), Some("Passed. Ticket closed"));
    }
}
