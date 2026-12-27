# What gpui-side crates would change at c8ccd58

## Answer

Crates would shorten `-p` checks in upper view crates, not clean builds or reviews; `app` keeps 40,282 lines plus e2e and smoke.

## Crate set

Counted by script, grouping judged; `cuts` are distinct wrong-way (module, target, name) references.

`python f.py` (in scratchpad `gpui04`, built on `mg.py`)

```
no-cut gpui modules 18 lines 7569
accounts_model 430; assets 286; browser_panel 461; find_bar 319; first_run 375; frame 62; image_view 897; markdown 509; motion 581; notifier 109; quick_open 216; selectable 142; sound 192; terminal_view 2083; tokens 471; ui 170; usage_line 195; window_state 71;
crate     lines tests testlines cuts pubcrate  modules
model      8157  129   3244    0    8  ADR-0026, all 14
ui         1712   16    454    0    0  tokens motion ui selectable frame assets
terminal   2402    6    170    0   11  terminal_view find_bar
content    4038   15    348    8    6  markdown image_view file_view diff_view doc_view
cards      4671    9    264    8   28  cards_panel and its 8 submodules
settings   5660    6    291   39   70  settings_view and its 17 submodules
app       40282  240   7029    0  250  the rest
e2e       15048  258   (stays in the final crate)
smoke      3367    0   (stays in the final crate)
all #[test] and #[gpui::test] 679
```

Layers: `model`, `ui`; `terminal`, `content`, `settings`; `cards` (may use `content`); `app`.

Main cuts:

- `OpenPath` moves down (content, cards). `crates/app/src/terminal_view.rs:L59`
> pub struct OpenPath {
- `content` needs `webview`'s openers, `sidebar::open_in_default_app`, `TerminalArea`. `crates/app/src/diff_view.rs:L30`
> use crate::terminal_area::TerminalArea;
- `cards` inverts `LivePanel`, `RetroPanel`, `TerminalArea`; `usage_line` moves down. `crates/app/src/cards_panel.rs:L44`
> use crate::live_card::LivePanel;
- `settings` takes `accounts_model` along (13 references). `crates/app/src/settings_view/sections/accounts.rs:L18`
> use crate::accounts_model::{
- `settings` needs `top_bar` items (10), `bar_menu` items and `sound` moved down; 6 point into `terminal_area`. `crates/app/src/settings_view/sections/layout.rs:L13`
> use crate::top_bar::{TOP_ITEMS, TopItem, label_of, moved, name_of, ordered, saved_order};

## Test loop

Counted: of 679 tests, 129 (model, already in ADR-0026) plus 52 (gpui crates), 27% together, would not need `app`.

## Recompile and link

Cargo rule: an edit rebuilds that crate and all its dependents; `-p X` builds only X and its dependencies; a full build relinks the whole binary.

The agent check uses `-p`, so it would skip `app` and miss breakage there until the workspace run.
`.github/scripts/check.sh:L26-27`
> step clippy clippy -p "$package" --all-targets -- -D warnings
> step nextest nextest run -p "$package" "$@"

Today any `app` edit rebuilds all of it.
`docs/CI-SPEED.md:L124`
> - A cold build follows a change to `Cargo.lock`, the toolchain or the profile. An edit in `core` rebuilds `core`, `app` and `cli`. An edit anywhere in `app` rebuilds all of `app` (incrementally), and its e2e tests live in the same binary.

Dev and test set only line tables.
`Cargo.toml:L27-31`
> [profile.dev]
> debug = "line-tables-only"
>
> [profile.test]
> debug = "line-tables-only"

The checkout has no `.cargo` linker config, and a faster linker measured no gain.
`docs/CI-SPEED.md:L102`
> - **`rust-lld`:** nothing measurable on top of line tables [M].

The saving estimate is a guess.
`docs/CI-SPEED.md:L127`
> - Splitting the gpui side means breaking that cycle first. It might cut app incremental time by 30 to 50% [E, a guess]. It needs days of design and its own ADR. Measure after phase 66 before deciding.

## Review

Reviews read diffs, which boundaries do not shrink.
`docs/phases/README.md:L105`
> - A reviewer starts from `git diff --stat`.

Recorded review cost:
`docs/speed-tracking.html:L65`
>   "Tokens: 25-35% realistic combined (estimate, price ratios assumed). 50% would also need fewer review and fix rounds (review plus fix is 36% of weighted); 75% not reachable with the listed fixes.",

## Packages

Packaging is one release build.
`.github/workflows/package.yml:L117`
>           cargo build --release --locked -p kiln-app -p kiln-cli -p kiln-hook

I found no package build time; the record says:
`docs/speed-tracking.html:L64`
>   "Local build: measured 35% clean (369 to 239 s) and 19% incremental (15.4 to 12.5 s) from line tables only; 50% not reached yet. App split does not shorten CI clean builds.",

## Parallel work

The last run:
`C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/03-parallel-limits.md:L5`
> Dependency chains and cargo load limited the run, not merge conflicts: no `app` Rust file conflicted.

## Cost yardstick

Measured median of past sub-plan merges:

`python e.py` (over `git log --merges --first-parent --shortstat 342b679..3696dbc`)

```
42 median files 9.0 median changed lines 601.0
```

## Risks

Orphan rule: inherent `impl`s stay in the type's crate.
`crates/app/src/awake.rs:L113`
> impl TerminalArea {

`pub` growth is bounded by the `pubcrate` column.

Each crate must export its `bind_keys` to `main`.
`crates/app/src/main.rs:L98`
> cards_panel::bind_keys(cx);

Asset paths are source-relative.
`crates/app/src/assets.rs:L231`
> let png = include_bytes!("../../../assets/icons/hicolor/256x256/apps/kiln.png");

Entity types held across crates need events or traits.
`crates/app/src/cards_panel.rs:L261`
> live: Entity<LivePanel>,

## Judgment

Judgment: 7 to 9 sub-plans beyond ADR-0026, plus an ADR (`ui`+`terminal` 2, `content` 2, `cards` 2, `settings` 2-3), mostly in series.

Judgment: file splitting does more for parallel lanes, since `app.rs`, `terminal_area`, `sidebar` and `ticker` stay in `app` either way.

Judgment: at most take `ui` and `terminal` (4,114 lines, no cuts) after ADR-0026, then measure.

## Unverified

Nothing was compiled or timed; compile errors could add cuts. The Cargo rule is general knowledge, untested here; `-p` versus `--workspace` feature unification may rebuild dependencies. E2e coverage per crate is unmapped.
