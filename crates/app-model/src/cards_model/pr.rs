use super::PICTURE_MIN;
use kiln_core::cards::{Card, CardOption};
use kiln_core::decide::REPLACED;
use kiln_core::github::Checks;
use kiln_core::pr_card::{self, PrFacts, Seen};

/// The width of each of Before and After in `available`: half while both fit side by side, else
/// all of it, which puts Before above After. A grown picture has all of it too.
pub fn picture_width(available: f32, gap: f32, grown: bool) -> f32 {
    let half = (available - gap) / 2.0;
    if grown || half < PICTURE_MIN {
        available
    } else {
        half
    }
}

/// What an open pull request card shows besides its title and sentence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrLines {
    /// Checks, repository, number, base branch and lines.
    pub facts: String,
    /// The head commit and base branch on screen.
    pub seen: Seen,
    /// Why Merge is off.
    pub blocked: Option<String>,
    pub before: Option<String>,
    pub after: Option<String>,
    /// Why the last button did not finish.
    pub note: Option<String>,
    /// Why GitHub could not be asked for the checks.
    pub trouble: Option<String>,
    /// A button's call to GitHub is running.
    pub busy: bool,
    /// Merge was pressed once by key.
    pub armed: bool,
}

/// The checks of a pull request, in words.
pub fn checks_line(c: Checks) -> String {
    let total = c.passed + c.failed + c.pending;
    let noun = if total == 1 { "check" } else { "checks" };
    if total == 0 {
        return "No checks".to_owned();
    }
    if c.passed == total {
        return format!("{total} {noun} passed");
    }
    [
        (c.failed, "failed"),
        (c.pending, "running"),
        (c.passed, "passed"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{n} {what}"))
    .collect::<Vec<_>>()
    .join(", ")
}

pub(super) fn pr_lines(f: &PrFacts) -> PrLines {
    let files = if f.files == 1 { "file" } else { "files" };
    PrLines {
        facts: format!(
            "{} \u{b7} {} #{} \u{b7} into {} \u{b7} +{} \u{2212}{} in {} {files}",
            checks_line(f.checks),
            f.repo,
            f.number,
            f.base,
            f.added,
            f.removed,
            f.files,
        ),
        seen: f.seen(),
        blocked: f.merge_blocked(),
        before: f.before.clone(),
        after: f.after.clone(),
        note: f.note.clone(),
        ..PrLines::default()
    }
}

/// The line saying what the chosen button does: the one pointed at, else Merge.
pub fn pr_says(pr: &PrLines, options: &[CardOption], pointed: Option<&str>) -> Option<String> {
    if pr.busy {
        return Some("Waiting for GitHub\u{2026}".to_owned());
    }
    if pr.armed {
        return Some("Press M or Enter again to merge.".to_owned());
    }
    let key = pointed.unwrap_or(pr_card::MERGE);
    if key == pr_card::MERGE && pr.blocked.is_some() {
        return None;
    }
    options
        .iter()
        .find(|o| o.key == key)
        .and_then(|o| o.effect.clone())
}

/// The open card that replaced `old` (`kiln decide --replaces`): of the same Session, keeping
/// its creation time.
pub fn successor<'a>(old: &Card, cards: &'a [Card]) -> Option<&'a Card> {
    let replaced = old
        .resolved
        .as_ref()
        .is_some_and(|r| r.option_key == REPLACED);
    let millis = |c: &Card| c.created.unix_timestamp_nanos() / 1_000_000;
    cards.iter().filter(|_| replaced).find(|c| {
        c.is_open() && c.id != old.id && c.session == old.session && millis(c) == millis(old)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::cards_model::PrLines;
    use crate::cards_model::card_view;
    use crate::cards_model::picture_width;
    use crate::cards_model::pr_says;
    use crate::cards_model::successor;
    use crate::cards_model::tests::{at, card};
    use kiln_core::cards::{CardKind, Label, Resolution};
    use kiln_core::decide::REPLACED;
    use kiln_core::github::Checks;
    use kiln_core::pr_card::{self, PrFacts};
    use kiln_core::session::SessionId;

    fn facts(checks: (u64, u64, u64), unmergeable: bool) -> PrFacts {
        PrFacts {
            repo: "owner/sample".into(),
            number: 7,
            title: "Sample change".into(),
            base: "main".into(),
            head: "abc".into(),
            added: 12,
            removed: 3,
            files: 2,
            checks: Checks {
                passed: checks.0,
                failed: checks.1,
                pending: checks.2,
            },
            unmergeable,
            ..PrFacts::default()
        }
    }

    #[test]
    fn merge_is_off_with_its_reason_in_words() {
        let states = [
            ((2, 0, 0), false, "2 checks passed", None),
            ((0, 0, 0), false, "No checks", None),
            (
                (1, 1, 0),
                false,
                "1 failed, 1 passed",
                Some("1 check failed."),
            ),
            (
                (0, 0, 2),
                false,
                "2 running",
                Some("2 checks still running."),
            ),
            (
                (1, 0, 0),
                true,
                "1 check passed",
                Some("GitHub says it cannot be merged."),
            ),
        ];
        for (checks, unmergeable, words, why) in states {
            let card = pr_card::new_card("/w", &facts(checks, unmergeable));
            let view = card_view(&card, false, at(0));
            let lines = view.pr.expect("a pull request");
            assert!(lines.facts.starts_with(words), "{}", lines.facts);
            assert_eq!(lines.blocked.as_deref(), why);
            assert_eq!(
                pr_says(&lines, &view.options, None).is_none(),
                why.is_some()
            );
            assert!(view.primary.is_none() && view.rows.is_empty());
        }
    }

    #[test]
    fn a_pull_request_card_says_what_the_pointed_button_does() {
        let card = pr_card::new_card("/w", &facts((1, 0, 0), false));
        let view = card_view(&card, false, at(0));
        let mut lines = view.pr.expect("a pull request");
        assert_eq!(
            lines.facts,
            "1 check passed \u{b7} owner/sample #7 \u{b7} into main \u{b7} +12 \u{2212}3 in 2 files"
        );
        assert_eq!(view.label, Label::Pr);
        assert!(lines.before.is_none() && lines.after.is_none());
        let says = |l: &PrLines, key| pr_says(l, &view.options, key).unwrap_or_default();
        assert!(says(&lines, None).starts_with("Merges"));
        assert!(says(&lines, Some(pr_card::DISCARD)).starts_with("Closes"));
        lines.armed = true;
        assert!(says(&lines, None).starts_with("Press M"));
    }

    #[test]
    fn a_narrow_panel_puts_before_above_after() {
        assert_eq!(picture_width(400.0, 8.0, false), 196.0);
        assert_eq!(picture_width(300.0, 8.0, false), 300.0);
        assert_eq!(picture_width(400.0, 8.0, true), 400.0);
    }

    #[test]
    fn a_replaced_card_is_followed_to_the_one_that_took_its_place() {
        let mut old = card(CardKind::Decision, "old", 5, None);
        old.session = Some(SessionId::parse("sample-session-1").unwrap());
        let mut new = old.clone();
        new.id = "new".into();
        old.resolved = Some(Resolution {
            option_key: REPLACED.into(),
            at: at(9),
            text: None,
        });
        let mut other = new.clone();
        other.id = "other".into();
        other.created = at(6);
        let cards = [old.clone(), other, new];
        assert_eq!(successor(&old, &cards).map(|c| c.id.as_str()), Some("new"));
        assert!(successor(&cards[1], &cards).is_none());
    }
}
