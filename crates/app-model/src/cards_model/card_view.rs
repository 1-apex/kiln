use super::answers::answer_given;
use super::pr::pr_lines;
use super::view::proposal_of;
use super::{
    CardView, Condensed, DECISION_CHARS, DECISION_LINES, EvidenceView, INFO_CHARS, INFO_LINES,
    OptionRow, PrLines, ScriptView, condense, is_put_aside, primary_option, relative_time,
    who_line,
};
use crate::result_view::result_view;
use kiln_core::cards::{Card, CardKind, CardOption, DECISION_META};
use kiln_core::pr_card::PrFacts;
use kiln_core::proposals;
use kiln_core::scripts::card as script;
use kiln_core::time::OffsetDateTime;
use std::collections::HashSet;

/// The view of `card`. Info cards condense to [`INFO_LINES`] lines, Decision cards to
/// [`DECISION_LINES`]; an expanded card shows its whole body. A card with an answer keeps its
/// body in the evidence fold; an older one draws it where the answer would be.
///
/// At `let folded = card.kind == CardKind::Decision && …`: A resolved Decision folds to its
/// question and the answer given.
pub fn card_view(card: &Card, expanded: bool, now: OffsetDateTime) -> CardView {
    let proposed = card.is_open() && proposals::is_proposed(card);
    let leads = card.kind == CardKind::Decision && card.answer.is_some();
    let (body, expandable, show_full) = body_of(card, expanded, proposed, leads);
    let is_script = card.is_open() && script::is_script(card);
    let pr = PrFacts::of(card)
        .filter(|_| card.is_open())
        .map(|f| pr_lines(&f));
    let rows = rows_of(card, is_script, proposed, pr.as_ref());
    let folded = card.kind == CardKind::Decision && !card.is_open() && !script::is_script(card);
    let body = if folded {
        Condensed {
            text: String::new(),
            truncated: false,
        }
    } else {
        body
    };
    let evidence = evidence_of(card, leads, folded);
    CardView {
        terminal: None,
        id: card.id.clone(),
        kind: card.kind,
        label: card.label(),
        chatting: false,
        title: card.title.clone(),
        who: who_line(card, None),
        ticket: card.ticket.clone(),
        age: relative_time(card.created, now),
        urgent: card.urgent && card.is_open(),
        answer: card.answer.clone().filter(|_| !folded),
        rows,
        agent: card.meta["type"] == DECISION_META,
        chosen: None,
        noted: false,
        put_aside: is_put_aside(card),
        evidence,
        unfolded: false,
        facts: facts_of(card, folded),
        body,
        expandable: expandable && !folded && card.result.is_none(),
        expanded: show_full,
        result: card.result.is_some().then(|| result_view(card, now)),
        part_open: None,
        wide: false,
        grown: None,
        options: options_of(card, is_script),
        primary: primary_of(card, is_script, proposed, pr.as_ref()),
        resolved: answer_given(card),
        can_open: card.session.is_some() || card.ticket.is_some(),
        show_session: false,
        session: card.session.as_ref().map(|s| s.as_str().to_owned()),
        delivery: None,
        script: (is_script && !proposed).then_some(ScriptView::Loading),
        proposal: proposal_of(card),
        pr,
    }
}

fn body_of(card: &Card, expanded: bool, proposed: bool, leads: bool) -> (Condensed, bool, bool) {
    let (lines, chars) = match card.kind {
        CardKind::Info => (INFO_LINES, INFO_CHARS),
        CardKind::Decision => (DECISION_LINES, DECISION_CHARS),
    };
    let (lines, chars) = if proposed {
        (usize::MAX, usize::MAX)
    } else {
        (lines, chars)
    };
    let shown_body = if leads { "" } else { card.body_md.as_str() };
    let short = condense(shown_body, lines, chars);
    let expandable = short.truncated;
    let show_full = expanded && expandable;
    let body = if show_full {
        Condensed {
            text: card.body_md.trim().to_owned(),
            truncated: false,
        }
    } else {
        short
    };
    (body, expandable, show_full)
}

// Saving waits for a view that shows the draft: for a Script its steps, for a Skill or a hook
// none yet.
fn unseen_save(card: &Card, is_script: bool, o: &CardOption) -> bool {
    (is_script && o.key == script::SAVE)
        || (proposals::is_proposal(card) && proposals::Destination::from_option(&o.key).is_some())
}

fn rows_of(card: &Card, is_script: bool, proposed: bool, pr: Option<&PrLines>) -> Vec<OptionRow> {
    if card.kind == CardKind::Decision
        && card.is_open()
        && !script::is_script(card)
        && !proposed
        && pr.is_none()
    {
        card.options
            .iter()
            .filter(|o| !unseen_save(card, is_script, o))
            .map(OptionRow::from)
            .collect()
    } else {
        Vec::new()
    }
}

fn evidence_of(card: &Card, leads: bool, folded: bool) -> Option<EvidenceView> {
    let detail = if leads { card.body_md.trim() } else { "" };
    let backed = !folded && (!detail.is_empty() || !card.evidence.is_empty());
    backed.then(|| EvidenceView {
        detail: detail.to_owned(),
        files: card.evidence.files.clone(),
        diff: card.evidence.diff,
        image: card.evidence.image.clone(),
        mock: card.evidence.mock.clone(),
    })
}

fn facts_of(card: &Card, folded: bool) -> Option<String> {
    card.meta
        .get("facts")
        .and_then(|f| f.as_str())
        .filter(|_| !folded)
        .map(str::to_owned)
}

fn options_of(card: &Card, is_script: bool) -> Vec<CardOption> {
    if card.is_open() {
        card.options
            .iter()
            .filter(|o| !unseen_save(card, is_script, o))
            .cloned()
            .collect()
    } else {
        Vec::new()
    }
}

/// At `primary: primary_option(card)`: No Enter shortcut on a Script card: saving takes a
/// deliberate click.
fn primary_of(
    card: &Card,
    is_script: bool,
    proposed: bool,
    pr: Option<&PrLines>,
) -> Option<String> {
    primary_option(card)
        .filter(|_| card.is_open() && !is_script && !proposed && pr.is_none())
        .map(|o| o.key.clone())
}

pub fn shows_session(view: &CardView, listed: &HashSet<String>) -> bool {
    (view.facts.is_some() || view.result.is_some())
        && view.session.as_ref().is_some_and(|s| listed.contains(s))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::cards_model::tests::{at, card};
    use crate::cards_model::{
        CardView, OptionRow, Preview, ProposalView, ScriptView, card_view, delivery_view,
        primary_option, relative_time, shows_session, sightings, who_line, with_proposal,
        with_script, with_session,
    };
    use kiln_core::cards::{CardKind, CardOption, FileRef, Resolution};
    use kiln_core::proposals;
    use kiln_core::review::deliver::{Block, Delivery, DeliveryStatus, Verdict, Wait};
    use kiln_core::scripts::card::{self as script, Step};
    use kiln_core::session::SessionId;
    use kiln_core::terminal::TerminalId;
    use std::collections::HashSet;

    #[test]
    fn a_result_card_shows_its_session_however_it_was_raised() {
        let session = SessionId::generate();
        let listed = HashSet::from([session.as_str().to_owned()]);
        let mut c = card(CardKind::Info, "r", 0, None);
        c.session = Some(session);
        let plain = card_view(&c, false, at(1));
        assert!(!shows_session(&plain, &listed));
        c.result = Some(Default::default());
        for ticket in [None, Some("KLN-1".to_owned())] {
            c.ticket = ticket;
            let handed_in = card_view(&c, false, at(1));
            assert!(shows_session(&handed_in, &listed));
            assert!(!shows_session(&handed_in, &HashSet::new()));
        }
    }

    #[test]
    fn the_save_buttons_are_on_only_once_the_end_was_shown() {
        let mut c = card(CardKind::Decision, "p", 0, None);
        c.meta = serde_json::json!({"type": proposals::META_TYPE, "evidence": [
            {"session": "0000aaaaaaaa00000001", "why": "Saves a search."},
        ]});
        c.options = [proposals::SAVE_PROJECT, proposals::DISMISS]
            .map(|k| CardOption {
                key: k.into(),
                label: k.into(),
                ..Default::default()
            })
            .to_vec();
        assert_eq!(
            sightings(&c, |_| Some(3)),
            ["Seen once", "Session 3: Saves a search."]
        );
        let preview = Preview {
            save: vec![proposals::SAVE_PROJECT.into()],
            fingerprint: 7,
            ..Preview::default()
        };
        let shown = |seen, busy| {
            let read = ProposalView {
                preview: Some(preview.clone()),
                seen,
                busy,
                ..ProposalView::default()
            };
            with_proposal(card_view(&c, false, at(0)), &c, read)
        };
        let allows = |v: &CardView| {
            let p = v.proposal.as_ref().unwrap();
            p.allows(proposals::SAVE_PROJECT)
        };
        assert!(!allows(&shown(false, false)));
        assert!(allows(&shown(true, false)));
        assert!(!allows(&shown(true, true)));
        let v = shown(true, false);
        assert!(v.rows.is_empty() && v.primary.is_none());
        assert_eq!(v.options.len(), 2);
        assert!(!v.proposal.unwrap().allows(proposals::SAVE_ALL));
    }

    #[test]
    fn a_script_is_offered_for_saving_only_with_its_whole_text() {
        let mut c = card(CardKind::Decision, "s", 0, None);
        c.meta = serde_json::json!({"type": script::META_TYPE});
        c.options = [script::SAVE, script::DISMISS]
            .map(|k| CardOption {
                key: k.into(),
                label: k.into(),
                ..Default::default()
            })
            .to_vec();
        let keys = |v: &CardView| v.options.iter().map(|o| o.key.clone()).collect::<Vec<_>>();
        let bare = card_view(&c, false, at(0));
        assert_eq!(keys(&bare), ["dismiss"]);
        assert_eq!(bare.primary, None);
        let failed = with_script(bare.clone(), &c, Some(&Err("changed".into())));
        assert_eq!(keys(&failed), ["dismiss"]);
        let steps = vec![Step {
            tool: "Bash".into(),
            text: "x\n".repeat(500),
        }];
        let ready = with_script(bare, &c, Some(&Ok(steps.clone())));
        assert_eq!(keys(&ready), ["save", "dismiss"]);
        assert_eq!(ready.script, Some(ScriptView::Ready(steps)));
    }

    #[test]
    fn a_proposal_offers_no_save_while_its_draft_is_not_shown() {
        let mut c = card(CardKind::Decision, "p", 0, None);
        c.meta = serde_json::json!({"type": proposals::META_TYPE});
        c.options = [
            proposals::SAVE_PROJECT,
            proposals::SAVE_ALL,
            proposals::DISMISS,
        ]
        .map(|k| CardOption {
            key: k.into(),
            label: k.into(),
            ..Default::default()
        })
        .to_vec();
        let view = card_view(&c, false, at(0));
        assert_eq!(view.options.len(), 1);
        assert_eq!(view.options[0].key, proposals::DISMISS);
        assert!(view.rows.is_empty());
        assert_eq!(view.primary, None);
    }

    #[test]
    fn the_header_names_the_session_and_ticket_and_the_age_stands_apart() {
        let mut c = card(CardKind::Decision, "x", 0, Some("kiln-3"));
        c.session = Some(SessionId::parse("0000aaaaaaaa00000001").unwrap());
        c.title = "Is Session 0000aaaaaaaa now working on kiln-2?".into();
        let v = card_view(&c, false, at(5 * 60 + 3));
        assert_eq!(v.who, "Session 000001");
        assert_eq!(v.ticket.as_deref(), Some("kiln-3"));
        assert_eq!(v.age, "5m ago");
        let ended = with_session(v.clone(), &c, None);
        assert_eq!(ended.who, "Session 000001");
        assert_eq!(ended.title, "Is Session 000001 now working on kiln-2?");
        let v = with_session(v, &c, Some((3, TerminalId(7))));
        assert_eq!(v.who, "Session 3");
        assert_eq!(v.title, "Is Session 3 now working on kiln-2?");
        c.ticket = None;
        c.session = None;
        assert_eq!(who_line(&c, None), "");
        assert_eq!(relative_time(at(0), at(10)), "just now");
        assert_eq!(relative_time(at(0), at(3 * 3600)), "3h ago");
        assert_eq!(relative_time(at(0), at(2 * 86_400)), "2d ago");
        assert_eq!(
            relative_time(at(50), at(0)),
            "just now",
            "a clock skew never goes negative"
        );
    }

    #[test]
    fn an_agent_card_leads_with_its_answer_and_compares_its_options() {
        let mut c = card(CardKind::Decision, "a", 0, None);
        c.answer = Some("Keep the old parser.".into());
        c.options = vec![CardOption {
            key: "1".into(),
            label: "Keep".into(),
            gives: Some("speed".into()),
            gets: Some("no risk".into()),
            effect: Some("Leaves it.".into()),
            recommended: true,
        }];
        let v = card_view(&c, false, at(0));
        assert_eq!(v.answer.as_deref(), Some("Keep the old parser."));
        assert_eq!(v.rows, [OptionRow::from(&c.options[0])]);
        assert_eq!(v.evidence, None);
        assert!(v.body.text.is_empty());
        c.body_md = "Detail".into();
        c.evidence.files = vec![FileRef {
            path: "/r/a.rs".into(),
            line: Some(3),
        }];
        c.evidence.diff = true;
        let v = card_view(&c, false, at(0));
        assert!(v.body.text.is_empty(), "the detail is folded");
        let e = v.evidence.unwrap();
        assert_eq!(e.detail, "Detail");
        assert_eq!(e.summary(), "Evidence: details, 1 file, diff");
    }

    #[test]
    fn an_old_card_draws_its_body_and_labelled_rows() {
        let mut c = card(CardKind::Decision, "old", 0, None);
        c.body_md = "The latest prompt mentions **kiln-2**.".into();
        c.options = vec![CardOption {
            key: "rebind".into(),
            label: "Switch".into(),
            ..Default::default()
        }];
        let v = card_view(&c, false, at(0));
        assert_eq!(v.body.text, c.body_md);
        assert_eq!((v.answer, v.evidence), (None, None));
        assert_eq!(v.rows.len(), 1);
        assert!(v.rows[0].gets.is_none() && !v.rows[0].recommended);
        c.kind = CardKind::Info;
        assert!(card_view(&c, false, at(0)).rows.is_empty());
    }

    #[test]
    fn enter_picks_the_first_decision_option_but_never_attaches() {
        let opt = |k: &str| CardOption {
            key: k.into(),
            label: k.into(),
            ..Default::default()
        };
        let mut d = card(CardKind::Decision, "d", 0, None);
        d.options = vec![opt("rebind"), opt("keep")];
        assert_eq!(primary_option(&d).unwrap().key, "rebind");
        d.options[1].recommended = true;
        assert_eq!(primary_option(&d).unwrap().key, "keep", "recommended");
        let mut i = card(CardKind::Info, "i", 0, None);
        i.options = vec![opt("attach"), opt("dismiss")];
        assert_eq!(primary_option(&i).unwrap().key, "dismiss");
        i.options = vec![opt("attach")];
        assert_eq!(primary_option(&i).unwrap().key, "attach");
        i.options.clear();
        assert!(primary_option(&i).is_none());
    }

    #[test]
    fn a_resolved_card_shows_its_choice_and_no_buttons() {
        let mut c = card(CardKind::Decision, "d", 0, Some("kiln-1"));
        c.options = vec![CardOption {
            key: "keep".into(),
            label: "Keep".into(),
            ..Default::default()
        }];
        let v = card_view(&c, false, at(0));
        assert_eq!(v.options.len(), 1);
        assert_eq!(v.primary.as_deref(), Some("keep"));
        assert!(v.can_open);
        c.resolved = Some(Resolution {
            option_key: "keep".into(),
            at: at(5),
            text: None,
        });
        let v = card_view(&c, false, at(0));
        assert!(v.options.is_empty());
        assert_eq!(v.primary, None);
        assert_eq!(v.resolved.as_deref(), Some("Keep"), "the label");
    }

    #[test]
    fn a_delivery_view_says_what_is_in_the_way_and_what_the_user_may_do() {
        let at = at(0);
        let mut d = Delivery {
            id: "c1".into(),
            queued: at,
            workspace: "/w".into(),
            session: None,
            ticket: None,
            title: String::new(),
            text: String::new(),
            answer: false,
            status: DeliveryStatus::Pending,
        };
        let v = delivery_view(&d, None);
        assert_eq!(v.label, "Not sent yet: queued");
        assert!(v.can_cancel && !v.can_send_now);
        let busy = delivery_view(&d, Some(Verdict::Wait(Wait::MidTurn)));
        assert!(busy.label.contains("working") && busy.can_send_now && busy.can_cancel);
        let draft = delivery_view(&d, Some(Verdict::Wait(Wait::Draft)));
        assert!(draft.can_send_now && draft.send_label == "Send after my text");
        assert!(!delivery_view(&d, Some(Verdict::Wait(Wait::ToolOpen))).can_send_now);
        for v in [
            Verdict::Wait(Wait::Permission),
            Verdict::Wait(Wait::Question),
            Verdict::Blocked(Block::Ended),
            Verdict::Blocked(Block::NotAgent),
        ] {
            let view = delivery_view(&d, Some(v));
            assert!(!view.can_send_now && view.can_cancel && !view.sent, "{v:?}");
        }
        d.status = DeliveryStatus::Delivered {
            at,
            terminal: Some(1),
        };
        let done = delivery_view(&d, None);
        assert!(done.sent && !done.can_cancel && done.label == "Sent to the agent");
        d.status = DeliveryStatus::Cancelled { at };
        assert!(!delivery_view(&d, None).sent);
    }
}
