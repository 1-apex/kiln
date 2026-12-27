# SP-28 notes (branch run/app-split-sp-28, 72a59d8)
- Moved: ticker_model, terminal_header, writes (model edit median 11.601 s to 2.481 s). Not pushed, not merged.
- Old paths work through re-exports: `waiting::WaitingFor`, `session_bar::Launch`, `terminal_area::events::DocTarget`.
- `kiln-app-model` gained `flume = "0.12"`; `resolve` and `Launch::name` are now `pub`.
- Test names unchanged: 2139 Windows, 2141 Linux.
- `check.sh --steps list` ignores `-- --message-format json`, so the sub-plan's `test-count` check cannot run that way.
- With the cuts in place and before the move, `check.sh -p kiln-app` under CI load timed out four e2e tests (status_bar usage, ticket_usage, timeline, todo); all passed in the two final runs.
