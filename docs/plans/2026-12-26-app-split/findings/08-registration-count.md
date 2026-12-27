# Pairs left if features register themselves

## Answer

Judgment: Registration alone is worse than the rule (114 pairs against 99), and the two sets of ignored hunks are nearly the same.

Command, run in PLAN `findings/replay` (same pair set, 780 pairs of 40 sub-plans).

`python registration.py`

```
COUNTED as is 143, split 117, rule 99, rule+split 80
variant (raw COUNTED / corrected JUDGED) head-kept  use/mod-gone headerless-gone
registration                             114/125   97/109   92/104
registration + split                     96/105   77/85   72/80
rule set only, headerless gone (must equal rule): 99 80
registration without host render: [114, 98, 93]
registration without lists: [119, 102, 98]
head keep pairs only rule removes 20 ; only registration removes 5
head all pairs only rule removes 0 ; only registration removes 7
  adding assets macro_rules! icon { to the rule set saves 2
  adding settings_view/registry every_key_of_settings_has_one_row to the rule set saves 4
  adding terminal_window render to the rule set saves 1
head keep : pairs registration removes, raw 29 ; still removed after judging 18
head all : pairs registration removes, raw 45 ; still removed after judging 33
corrected (JUDGED) rule, rule+split: 113 88
```

| pairs left | raw, counted | corrected, judged |
|---|---|---|
| registration alone, `mod`/`use` kept | 114 | 125 |
| registration alone, `mod`/`use` gone | 97 | 109 |
| registration + split, `mod`/`use` kept | 96 | 105 |
| registration + split, `mod`/`use` gone | 77 | 85 |
| rule alone | 99 | 113 |
| rule + split | 80 | 88 |
| registration + split + rule | 72 | 80 |

## Items treated as replaced

The first seven output lines are main structs, `new`, `render` and dispatchers, the eighth is the window host, and the rest are lists.

`python registration.py --list | tail -n 17`

```
app.rs:92 AppView; app.rs:162 new; app.rs:1360 render;
settings_view.rs:84 SettingsView; settings_view.rs:182 new; settings_view.rs:920 render;
terminal_area.rs:224 TerminalArea; terminal_area.rs:363 new;
cards_panel.rs:257 CardsPanel; cards_panel.rs:313 new; cards_panel.rs:699 handle; cards_panel.rs:1764 render;
ticker.rs:103 Ticker; ticker.rs:183 new; ticker.rs:1169 render;
sidebar.rs:133 TicketsSidebar; sidebar.rs:180 new; sidebar.rs:1288 render;
phone/api.rs:699 sections; phone/api.rs:914 get; phone/api.rs:933 post; phone/api.rs:948 handle;
terminal_window.rs:95 render; terminal_window.rs:1046 render;
terminal_area.rs:153 AreaEvent;
cards_panel.rs:127 bind_keys; cards_panel.rs:153 CardCmd;
sidebar.rs:67 bind_keys;
todo_panel.rs:52 bind_keys;
terminal_area/keymap.rs:66 default_chord; terminal_area/keymap.rs:284 bind_keys;
assets.rs:20 ICONS;
settings_view/registry.rs:142 every_key_of_settings_has_one_row;
ticker_model.rs:33 TickerAction; ticker_model.rs:217 build;
top_bar.rs:15 TopItem;
```

## Difference from the rule

The rule also drops every hunk without a function header, `mod` and `use` lines included, which alone accounts for the 20 pairs only the rule removes.

Registration removes 7 pairs that the rule does not: icon list 2, settings key test 4, window `render` 1, and every other list 0.

Judgment: `mod` lines stay because Rust needs a declaration per file, and I showed no way to generate them.

## Own entry or shared behaviour

The method is a census rather than a sample: I read the hunks of the 52 (file, sub-plan, item) units that decide any removed pair, and judged 35 "own entry" and 17 "shared behaviour or signature".

Of the 29 pairs registration removes with `mod`/`use` kept, 18 rest on own entries and 11 come back.

Own entry includes removing or renaming one's own entry, a match arm forced by a new event, and a new overlay.
`crates/app/src/terminal_window.rs:L1204`
>             .update(cx, |p, pcx| p.render_viewer(window, pcx));

A cleanup fix inside `new` is shared behaviour.
`crates/app/src/terminal_area.rs:L389`
>             kiln_core::process_trees::end_all();

So is a poll interval made adjustable.
`crates/app/src/terminal_area.rs:L472`
>             poll_every: poll::POLL_EVERY,

So is the top bar rearrangement wired through the app's `render`.
`crates/app/src/app.rs:L1479`
>                     this.top_release(window, cx);

So is a menu wrapped around the whole ticker strip.
`crates/app/src/ticker.rs:L1469`
>         let strip = self.with_menu(strip, None, STRIP, cx);

So is title scrubbing in the phone sections.
`crates/app/src/phone/api.rs:L732`
>                     "title": roots.scrub(&r.title, &[]),

Judgment: The corrected rule figures matter as much, because adding lines by hand does not cover these changes either.

Judgment: On top of rule plus split, registration buys 8 pairs, raw or corrected.

## Unverified

The replay drops a registered hunk instead of moving it into a feature file, so two sub-plans on one feature may still meet, and every registration figure may be low.

Judgments rest on diff hunks and commit subjects, and nothing was built.

Items are git hunk headers, so some hunks carry a neighbour's name.

Whether a build script could remove `mod` lines was not tried.
