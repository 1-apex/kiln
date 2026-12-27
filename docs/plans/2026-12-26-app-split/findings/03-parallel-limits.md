# What limited parallel work in the cards-bars run

## Answer

Dependency chains and cargo load limited the run, not merge conflicts: no `app` Rust file conflicted.

Range `342b679..3696dbc`; `par.py` (scratchpad) assigns each commit to the smallest `local/sp-NN` branch holding it.

## Most-touched files

`python -I par.py`, sub-plans per file:

```
9 crates/app/e2e/linux/diff-sidebar.png
9 crates/app/e2e/linux/scrollbar.png
8 crates/app/e2e/linux/warnings.png
8 crates/app/src/settings_view.rs
8 crates/app/src/terminal_area.rs
8 crates/core/tests/ghost_director.rs
7 crates/app/e2e/linux/activity-feed.png
7 crates/app/e2e/linux/checks-log.png
7 crates/app/e2e/linux/file-below.png
7 crates/app/e2e/linux/file-beside.png
7 crates/app/e2e/linux/file-editor.png
7 crates/app/e2e/linux/file-preview.png
7 crates/app/e2e/linux/find.png
7 crates/app/e2e/linux/live-card-finished-light.png
7 crates/app/e2e/linux/live-card-finished.png
7 crates/app/e2e/linux/live-card-waiting-light.png
7 crates/app/e2e/linux/live-card-waiting.png
7 crates/app/e2e/linux/live-card-working-light.png
7 crates/app/e2e/linux/live-card-working.png
7 crates/app/e2e/linux/page-shots-grown-light.png
```

Rust only; kind by `gpui` mention:

| Sub-plans | File under `crates/` | Crate | Kind | Conflicts |
|---|---|---|---|---|
| 8 | app/src/settings_view.rs | app | gpui view | 0 |
| 8 | app/src/terminal_area.rs | app | gpui view | 0 |
| 8 | core/tests/ghost_director.rs | core | test | 2 |
| 7 | app/src/app.rs | app | gpui view | 0 |
| 6 | app/src/cards_model.rs | app | gpui-free model | 0 |
| 6 | app/src/cards_panel.rs | app | gpui view | 0 |
| 6 | core/src/ghost/director.rs | core | gpui-free | 0 |
| 5 | app/src/main.rs | app | gpui | 0 |
| 5 | app/src/phone/api.rs | app | mentions gpui | 0 |
| 5 | app/src/sidebar.rs | app | gpui view | 0 |
| 5 | app/src/ticker.rs | app | gpui view | 0 |
| 5 | core/src/ghost/mod.rs | core | gpui-free | 0 |
| 5 | core/src/lib.rs | core | core | 0 |
| 5 | core/src/result_record.rs | core | gpui-free | 0 |
| 4 | app/src/e2e/status_bar.rs | app | test | 0 |
| 4 | app/src/settings_view/registry.rs | app | gpui | 0 |
| 4 | core/src/cards.rs | core | gpui-free | 0 |
| 4 | core/src/settings.rs | core | gpui-free | 0 |
| 3 | app/src/assets.rs, cards_panel/result.rs, ghosts_panel.rs, settings_view/sections/accounts.rs | app | gpui | 0 |
| 3 | app/src/e2e.rs, e2e/cards.rs, e2e/phone.rs, phone/web_tests.rs | app | test | 0 |

## Merge conflicts

`python -I par.py`:

```
5f9afed 1 files: docs/UI.md + 0 png
5a18075 1 files: docs/UI.md + 0 png
f88b6de 1 files: docs/UI.md + 0 png
bc8186e 1 files: docs/FORMATS.md + 0 png
46c981d 27 files:  + 27 png
34eedca 1 files: crates/core/tests/ghost_director.rs + 0 png
fe120b0 41 files:  + 41 png
a2014a7 2 files: crates/core/tests/ghost_director.rs docs/UI.md + 0 png
e506999 1 files: CLAUDE.md + 0 png
5afe40e 1 files: docs/UI.md + 0 png
904f457 1 files:  + 1 png
eb0fb63 1 files: docs/FORMATS.md + 0 png
merges 68 conflicted 12
png files conflicted 41 max per png 3
5 docs/UI.md
3 crates/app/e2e/linux/scrollbar.png
2 docs/FORMATS.md
2 crates/core/tests/ghost_director.rs
1 CLAUDE.md
```

## What held work back

- The plan serialised view files. `docs/plans/2026-12-25-cards-bars-panels-speed/PLAN.md:L42`
> Numbers are priority when agents are scarce: minors 01 to 14 (serious ones first: 02, 03, 04, 06, 10, 14), speed 15 to 17, then the rest. Everything without an open dependency may run in parallel. The dependencies keep one writer at a time on `app.rs` (19, 20, 23, 25, 28), `ticker.rs` (20, 24, 25, 26), `cards_panel/` (19, 41 to 45), `ghosts_panel.rs` (04, 28, 36) and `usage_panel.rs` (20, 32). A one-line edit outside this order (SP-26 and SP-43) is merged by hand. Decision 037 waits for the owner; its default is built until they answer.

- Longest dependency chain I traced: SP-02, 03, 04, 05, 33, 38, 39, 40, 44, 45, 47. `docs/plans/2026-12-25-cards-bars-panels-speed/PLAN.md:L50-52`
> | SP-03 | Ghost runs kept per Workspace: row 65 | code | sonnet | SP-02 |
> | SP-04 | Ghost state in the app: rows 66, 68 to 71, 74 | code | sonnet | SP-03 |
> | SP-05 | `kiln ghost start` beside the app, token counts: rows 35, 36, 67 | code | sonnet | SP-04 |

- Shared code, not docs, blocked pairing. `docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L88`
> - **Parallel work:** shared .md files do not block running two sub-plans together, shared code files do

SP-26 was held back.
`git log -p 342b679..3696dbc -- docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md`

```
SP-36 was taken before SP-26 because SP-26 also shares ticker.rs with SP-43, so SP-26 is built after SP-36 and SP-43 (SP-26 and SP-36 both change app.rs, so not together; SP-29 shares no code file with either; all three edit docs/UI.md)
```

- Load capped cargo lanes. `docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L73`
> - **Cargo limit:** at most about 4 cargo lanes at once; load makes tests time out

- Build slots were waited for. `docs/plans/2026-12-25-cards-bars-panels-speed/findings/AGENT-ISSUES.md:L6`
> | 7 | A full check waited for a free slot on the Linux build machine | fixed: the check script runs up to four at once |

- Tests failed under load. `docs/plans/2026-12-25-cards-bars-panels-speed/findings/AGENT-ISSUES.md:L11`
> | 5 | Some tests fail only under load | not fixed: each passes alone, none is retried, and the causes are not traced because this sub-plan changes no code; follow-up: one unit on the slow and load-only tests after pull request 20 |

- Mid-run, builds began stacking on unlanded dependencies. `docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L33`
> - **User message:** 2026-12-25 "why can't we do more parallelization? if we built this app with parallelizing more heavily in-mind, would we be able to have done more iterations quicker? i'd like to get this changes and stuff out in a faster manner." (answered; builds may now start on top of a built, unlanded dependency, accepting merge work; ADR-0026 is suggested for a decision after the run)

## Gpui-free models

No, there was nothing to avoid. Sub-plans per model: `cards_model.rs` 6, `panel_sides.rs` 2, `ghosts_model.rs` and `status_bar_model.rs` 1; `tickets_model.rs`, `warnings_model.rs`, `chips.rs`, `diff_poll.rs`, `console.rs` 0. Inference: moving leaves files equally shared.

## Unmerged branches touching `crates/app`

Only `local/card-minors` is unlanded in `crates/app`; it merges cleanly, touching no ADR-0026 module. `docs/adr/0026-app-model-crate.md:L25`
> - Branches that edit the moved files must be merged first.

`git diff --stat origin/main...local/card-minors`:

```
 crates/app/src/cards_panel.rs        |  19 ++--
 crates/app/src/cards_panel/copy.rs   |   6 +-
 crates/app/src/cards_panel/result.rs |  31 +++---
 crates/app/src/cards_panel/viewer.rs | 179 +++++++++++++++++++++--------------
 crates/app/src/e2e/cards.rs          | 128 ++++++++++++++++++++++++-
 crates/app/src/image_view.rs         |  14 +--
 crates/app/src/sidebar.rs            |   7 +-
 docs/UI.md                           |   2 +-
```

`git cherry -v origin/main local/card-minors`:

```
+ 2234faa6b7287e07114c4b0b7c3dac94c507bb63 fix(app): copy a decision's default option as it is labelled on screen
+ 86cd23f62394c22acb8bd07b4a2cb9893b33c147 fix(app): lay the viewer's divider over the fitted picture and label both sides
+ d78e53f57f1dfffa43929f8d560111c0636e4e3a fix(app): stop reading each card picture's path on every render
+ 2f5338effd8a79b21b5ccbcb5543de98028f3141 wip: cards panel minors, stopped
```

Old `ci/9a.1` to `13.1` commits are on main by subject. `python -I s.py`, distinct ones:

```
10.1 d2455fc main: 72945ad | test: cargo-nextest, and smoke scenarios that run in paralle
10.1 0a60515 main: a91d866 | test(app): run the windows smoke scenario alone; hand off 9A
11.1 862ea07 main: ba6c5a3 | feat(core): detect long, repeated and multi-hop command path
12.1 a978dfe main: 66da35c | feat(core): a headless browser per Session, wired to the age
```

## Unverified

Rebase or hand-resolved conflicts and cleanly merged breakage were not checked. Old `ci/` diffs, sub-plan `depends_on`, idle lane time and CI as a past blocker were not checked.
