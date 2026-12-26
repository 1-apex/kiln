/// Info cards show this much of the body until expanded.
pub const INFO_LINES: usize = 3;

/// A body cut for a compact card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condensed {
    /// Markdown source of the part shown (fenced code that was cut is closed again).
    pub text: String,
    /// Something was left out.
    pub truncated: bool,
}

/// The first `max_lines` non-blank lines of `body`, at most `max_chars` characters. The cut is
/// deterministic: at a line start when the line limit hits, else at the last space before the
/// character limit.
pub fn condense(body: &str, max_lines: usize, max_chars: usize) -> Condensed {
    let body = body.trim();
    let mut end = body.len();
    let mut seen = 0;
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        if !line.trim().is_empty() {
            seen += 1;
            if seen > max_lines {
                end = offset;
                break;
            }
        }
        offset += line.len();
    }
    let mut cut = &body[..end];
    if cut.chars().count() > max_chars {
        let mut stop = cut
            .char_indices()
            .nth(max_chars)
            .map_or(cut.len(), |(i, _)| i);
        if let Some(space) = cut[..stop].rfind([' ', '\n'])
            && space > stop / 2
        {
            stop = space;
        }
        end = stop;
        cut = &body[..end];
    }
    if end >= body.len() {
        return Condensed {
            text: body.to_owned(),
            truncated: false,
        };
    }
    let mut text = cut.trim_end().to_owned();
    let fences = text
        .lines()
        .filter(|l| l.trim_start().starts_with("```"))
        .count();
    if fences % 2 == 1 {
        text.push_str("\n```");
    }
    Condensed {
        text,
        truncated: true,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::cards_model::Condensed;
    use crate::cards_model::DECISION_LINES;
    use crate::cards_model::card_view;
    use crate::cards_model::condense;
    use crate::cards_model::tests::{at, card};
    use kiln_core::cards::CardKind;

    #[test]
    fn condense_keeps_the_first_lines_and_marks_the_cut() {
        let body = "one\ntwo\n\nthree\nfour\nfive";
        let c = condense(body, 3, 240);
        assert_eq!(c.text, "one\ntwo\n\nthree");
        assert!(c.truncated);
        let all = condense(body, 5, 240);
        assert_eq!(all.text, body);
        assert!(!all.truncated);
        assert_eq!(
            condense("", 3, 240),
            Condensed {
                text: String::new(),
                truncated: false
            }
        );
    }

    #[test]
    fn condense_cuts_long_lines_at_a_space_and_never_inside_a_character() {
        let long = format!("{} tail", "word ".repeat(100));
        let c = condense(&long, 3, 50);
        assert!(c.truncated);
        assert!(c.text.chars().count() <= 50);
        assert!(c.text.ends_with("word"), "{:?}", c.text);
        let wide = "\u{e9}".repeat(300);
        let c = condense(&wide, 3, 240);
        assert_eq!(c.text.chars().count(), 240);
        assert!(c.truncated);
    }

    #[test]
    fn condense_closes_a_fence_it_cut_open() {
        let body = "intro\n```rust\nfn a() {}\nfn b() {}\n```\nafter";
        let c = condense(body, 3, 240);
        assert_eq!(c.text, "intro\n```rust\nfn a() {}\n```");
        assert!(c.truncated);
    }

    #[test]
    fn info_cards_condense_decisions_show_more_and_expanding_shows_all() {
        let body = (1..=12)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut info = card(CardKind::Info, "i", 0, None);
        info.body_md = body.clone();
        let v = card_view(&info, false, at(0));
        assert_eq!(v.body.text, "line 1\nline 2\nline 3");
        assert!(v.expandable && !v.expanded);
        let v = card_view(&info, true, at(0));
        assert_eq!(v.body.text, body);
        assert!(v.expanded);

        let mut decision = card(CardKind::Decision, "d", 0, None);
        decision.body_md = body.clone();
        let v = card_view(&decision, false, at(0));
        assert_eq!(v.body.text.lines().count(), DECISION_LINES);
        decision.body_md = "short".into();
        let v = card_view(&decision, true, at(0));
        assert!(!v.expandable && !v.expanded, "nothing to expand");
        assert_eq!(v.body.text, "short");
    }
}
