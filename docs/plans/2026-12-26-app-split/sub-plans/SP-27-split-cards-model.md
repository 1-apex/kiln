---
id: SP-27
title: Split `cards_model`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-15, SP-26]
risk: none
status: done
---
## Goal
`crates/app-model/src/cards_model.rs` (1700 lines) is split by feature into child modules, and `card_view` is cut into pure parts, with no change in behaviour.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "How a file is split" and "Global Constraints".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`: the `cards_model.rs` block of "Split table". Its line numbers are old; go by item name.
- `crates/app-model/src/cards_model.rs`: `card_view`. Grep for other items. SP-14 moved the file there from `crates/app/src` (R-B5: split only after the move).

## Files
- Modify: `crates/app-model/src/cards_model.rs`
- Create: `crates/app-model/src/cards_model/condense.rs`
- Create: `crates/app-model/src/cards_model/panel.rs`
- Create: `crates/app-model/src/cards_model/view.rs`
- Create: `crates/app-model/src/cards_model/answers.rs`
- Create: `crates/app-model/src/cards_model/pr.rs`
- Create: `crates/app-model/src/cards_model/card_view.rs`

No child module exists under `cards_model/` today. `condense` and `card_view` name both a module and a function, which Rust allows; `pr` is also a field of `CardView`.

**Commit 1: move only.** No body changes.

| File | Items | Tests and test helpers |
|---|---|---|
| `condense.rs` | `INFO_LINES`, `Condensed`, `condense` | `condense_keeps_the_first_lines_and_marks_the_cut`, `condense_cuts_long_lines_at_a_space_and_never_inside_a_character`, `condense_closes_a_fence_it_cut_open`, `info_cards_condense_decisions_show_more_and_expanding_shows_all` |
| `panel.rs` | `CardFilter` (`ALL`, `label`, `admits`), `PanelTarget` (`same_view`), `PanelState` (`toggle_part`, `toggle_expanded`, `toggle_evidence`, `collapse`), `visible`, `hold_order`, `is_put_aside`, `open_counts` | `one_part_is_unfolded_at_a_time`, `order_is_open_before_resolved_decisions_before_info_oldest_first`, `the_ticket_filter_applies_only_while_a_ticket_is_open`, `an_unfinished_tree_card_is_not_counted`, `put_aside_waits_after_open_and_urgent_leads_its_group`, `a_held_order_stays_and_new_cards_go_to_the_end` |
| `view.rs` | `relative_time`, `who_line`, `CardView`, `Part`, `Preview`, `ProposalView` (`allows`), `is_save`, `sightings`, `with_proposal`, `proposal_of`, `OptionRow` (`tag`, `From<&CardOption>`), `EvidenceView` (`summary`), `ScriptView`, `with_script`, `DeliveryView`, `delivery_view` | none |
| `answers.rs` | `with_session`, `primary_option`, `outgoing`, `effective_choice`, `stepped`, `How`, `answer_for`, `answer_given`, `answer_said` | `a_card_answered_from_a_phone_says_so`, `sending_takes_the_chosen_row_or_the_typed_answer`, `the_default_is_marked_and_not_chosen`, `arrows_move_the_choice_and_stop_at_the_ends`, `the_other_answers_are_as_before`, `put_aside_cards_leave_the_count_and_an_answered_card_stays_folded`, `a_passed_card_shows_the_answer_and_why` |
| `pr.rs` | `picture_width`, `PrLines`, `checks_line`, `pr_lines`, `pr_says`, `successor` | `facts`, `merge_is_off_with_its_reason_in_words`, `a_pull_request_card_says_what_the_pointed_button_does`, `a_narrow_panel_puts_before_above_after`, `a_replaced_card_is_followed_to_the_one_that_took_its_place` |
| `card_view.rs` | `card_view`, `shows_session` | the other 10 tests of `mod tests` |

Stays in `cards_model.rs`: everything not listed (the other consts among it) and the test helpers `at`, `card`, `rows`, made `pub(super)` for the child test modules. Copy the `allow` attributes of `mod tests` to them. Moved private items and methods become `pub(super)`. `cards_model.rs` re-exports with `pub use` every moved public item, so each `crate::cards_model::<name>` in `kiln-app` still resolves.

**Commit 2: cut `card_view`.** No struct, `new`, `render` or dispatch here, so no `State` struct. All new functions are private, pure and in `card_view.rs`; the statements keep their order.

| Function | What is cut | New function |
|---|---|---|
| `card_view` | from `let (lines, chars)` to `let body`, without `proposed` | `body_of`: returns the body, `expandable` and `show_full` |
| `card_view` | the closure `unseen_save` | `unseen_save(card: &Card, is_script: bool, o: &CardOption) -> bool` |
| `card_view` | `let rows` | `rows_of` |
| `card_view` | `let evidence` with `detail` and `backed` | `evidence_of` |
| `card_view` | field `facts` | `facts_of` |
| `card_view` | field `options` | `options_of` |
| `card_view` | field `primary` | `primary_of` |

`proposed`, `leads`, `is_script`, `pr`, `folded` (and the body it empties) and the `CardView` literal stay in `card_view`.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15

## Tests
No new tests: this is a move and a cut (R-B1, R-B7).
- The tests in the table pass in their new modules with unchanged bodies and assertions; only paths and imports change.
- All tests of `kiln-app` pass unchanged.
- `real.py --file` puts every name where the first table says.

## Steps
- [ ] Commit 1 (`refactor(app-model): move cards_model items into child modules`): the moves; `bash .github/scripts/check.sh -p kiln-app-model -p kiln-app` exits 0.
- [ ] Commit 2 (`refactor(app-model): cut card_view into parts`): the cuts; the same command exits 0.
- [ ] `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <checkout> --file crates/app/src/cards_model.rs` (the file's old path): every name is where the table says.
- [ ] No file in the split passes 800 lines without tests (`rtk wc -l`).
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
Any change of what a card shows, the other modules of `kiln-app-model`, files in `crates/app` beyond an import that no longer resolves, `shape.rs` (SP-30), new comments other than moved doc comments. Do not push.

## Stop and report when
Standard.
