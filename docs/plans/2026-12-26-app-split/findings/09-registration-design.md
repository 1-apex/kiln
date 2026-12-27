# 09: what "features register themselves" would take

Read at lane-e c8ccd58.

## Answer

Judgment: full self-registration is not worth its cost.
Judgment: a feature can shrink to one file plus one or two lines in explicit ordered lists, without new dependencies.

## List mechanisms

No manifest names `inventory` or `linkme` (`rtk git grep -nE "inventory|linkme" -- Cargo.toml "crates/*/Cargo.toml" deny.toml`, exit 1).

Judgment:

| way | shared line | drawback |
|---|---|---|
| const array | `mod`, entry | none new |
| `inventory`, `linkme` | `mod` | unordered |
| build script | none | hidden generated list |

## What is already a registry

Settings sections are a const array.
`crates/app/src/settings_view/registry.rs:L97-99`
> pub(super) const SECTIONS: [&Section; 14] = [
>     &general::SECTION,
>     &claude::SECTION,

Three sections own state already.
`crates/app/src/settings_view.rs:L141-143`
>     retro: sections::retro::State,
>     ghosts: sections::ghosts::State,
>     tokens: sections::tokens::State,

Other tables:

| table | where |
|---|---|
| shortcuts | `crates/app/src/terminal_area/keymap.rs:73` |
| status items | `crates/app/src/status_bar_model.rs:89` |
| top bar | `crates/app/src/top_bar.rs:25` |
| icons | `crates/app/src/assets.rs:20` |
| key binding calls | `crates/app/src/main.rs:92` |

## Per place

Judgment (form, cost in sub-plans, remaining shared lines):

| place | form | cost | left |
|---|---|---|---|
| settings | section `State` | 2 | field, init, entry, `mod` |
| phone | route tables | 1 | entry, `mod` |
| ticker | ordered parts | 2 | entry, field |
| `handle` | sub-enums | 2 | variant, arm |
| terminal_area | state bundles | 3 | field, init, event |
| app | panel table | 2 | field, entry, variant |
| sidebar | block functions | 1 | call |
| keys, assets, `mod` | leave | 0 | as now |

Judgment: total is about 13 sub-plans, give or take 4.

## What makes it hard

Ticker widths split by position.
`crates/app/src/ticker.rs:L1264-1266`
>         let (place_shown, shown) = shown.split_at(places.len());
>         let (segment_shown, shown) = shown.split_at(segments.len());
>         let (reset_shown, shown) = shown.split_at(segments.len());

Draw order differs.
`crates/app/src/ticker.rs:L1327`
>         let right = self.render_usage(&right, fresh, &theme, size, cx);

Some `handle` arms skip `cx.notify()`.
`crates/app/src/cards_panel.rs:L710-714`
>             CardCmd::Pressed { key, held } => {
>                 if held || !self.state.held.insert(key) {
>                     cx.stop_propagation();
>                 }
>                 return;

The sidebar matches `AreaEvent` exhaustively.
`crates/app/src/sidebar.rs:L225-227`
>                 | AreaEvent::Folders(_)
>                 | AreaEvent::StatusBarText(_)
>                 | AreaEvent::BarChoice(_) => {}

A `dyn` list would erase typed handles.
`crates/app/src/ticker.rs:L104-106`
>     area: Entity<TerminalArea>,
>     window: WindowId,
>     cards_panel: Entity<CardsPanel>,

Further traps:

| trap | where |
|---|---|
| `Sessions` column returns early, without a resize handle | `crates/app/src/app.rs:774` |
| focus rescue reads arrays indexed by `slot` | `crates/app/src/app.rs:1382` |
| tests use typed accessors | `crates/app/src/e2e/status_bar.rs:100` |
| a settings test lists every key | `crates/app/src/settings_view/registry.rs:143` |
| the bar menu edits settings fields by name | `crates/app/src/settings_view.rs:356` |

## Order and file split

Judgment:

Most for least is phone, then settings, then `handle`.

The cheapest worthwhile part is phone routes and sections, one sub-plan.

For phone, settings and `handle`, it replaces the file split.

Split terminal_area and app first, to expose their state bundles.

Phone, settings and ticker can go now, the rest later.

The main risk is a silent change of order, redraw or focus that still compiles.

## Unverified

Nothing was built or run.

The `inventory`, `linkme` and build script behaviour is general knowledge.

Not read: the `render_detail` body, `cards_model.rs`, `core` `Settings`, `fit`, screenshot tests.
