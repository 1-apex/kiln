# SP-19 notes (split ticker.rs)
- Branch run/app-split-sp-19: 70f808b (move), 16795ac (hand over). Not pushed, not merged.
- ticker.rs 393 lines; children in ticker/: activity, cards_button, checks, layout (482, holds the tests), menu, resize, usage.
- Bar state now: self.resize, self.usage_state, self.check_state, self.cards_state, self.menu (each a child `State`).
- Tests moved from ticker::tests to ticker::layout::tests; last-segment names same as a66b5b3 on both systems.
- `usage::State::new()` added so TOKENS and MODELS could move with it (the sub-plan's table names only fields).
- Some moved "At `...`" doc sentences quote the old expression (e.g. `self.anchor_of(self.opener`); kept unchanged per PLAN split rule 4.
- `check.sh --on build` failed twice early with `scp: write remote ...bundle: Failure`, then worked on retry.
