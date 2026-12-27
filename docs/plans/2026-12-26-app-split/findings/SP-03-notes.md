# SP-03 notes
- Commit `afbf00a` on `run/2026-12-26-app-split-sp03` (worktree `.claude/worktrees/run-app-split-sp03`); merged as `d360011`. Reviewed clean after 1 fix round.
- Before the fix, kiln-core, kiln-cli and kiln-hook (through dev-dependencies) lacked `preserve_order` and `raw_value` when built alone; kiln-app had them.
- The deps test runs `cargo tree`: pass `--color never`, since CI sets `CARGO_TERM_COLOR=always`. `cargo tree` marks repeats with " (*)".
- Workspace nextest before the amend: 2122 passed, 5 skipped. After it: deps test, kiln-core clippy and fmt pass; doctests passed in review.
- Not run on macOS or Linux.
