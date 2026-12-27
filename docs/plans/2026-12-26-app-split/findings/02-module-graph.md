# Module graph of crates/app/src at c8ccd58

## Answer

Fourteen modules (7,769 lines in their own files, 2,856 of them `#[cfg(test)]`) are movable today, all nine that the ADR lists among them, but `cards_model` only together with `result_view`, which the ADR does not list, and several need crates other than `core`.

## 1. The ADR's modules

"App refs" leaves out a test module's `use super::*`. Lines include tests.

```
Module (file)        Lines  gpui  App refs, non-test  App refs, test  Movable  Blocker
cards_model.rs       1700   no    result_view         none            yes      result_view must move too
tickets_model.rs     904    no    none                none            yes      none
ghosts_model.rs      643    no    none                none            yes      serde_json
status_bar_model.rs  804    no    none                none            yes      none
warnings_model.rs    246    no    none                none            yes      none
panel_sides.rs       591    no    none                none            yes      none
chips.rs             223    no    none                none            yes      none
diff_poll.rs         409    no    none                none            yes      none
console.rs           95     no    none                none            yes      windows-sys
```

The one cross-module reference is this.
`crates/app/src/cards_model.rs:L17`
> use crate::result_view::{ResultView, result_view};

## 2. Other gpui-free modules

Movable now: `result_view.rs` (468), `phone/push.rs` (616, plus 388 in `phone/push_tests.rs`), `phone/tailscale.rs` (465), `phone/pair.rs` (455), `wide_view.rs` (150).

Blocked:

```
Module                     Lines  Held back by
phone/server.rs            850    phone (Hub), phone::api, phone::events
ticker_model.rs            721    waiting; tests also session_bar::Launch
terminal_area/poll.rs      683    terminal_area, live_card; tests use gpui
phone/redact.rs            472    terminal_area::PhoneView
cards_panel/copy.rs        418    cards_panel::{evidence,pr,result}, markdown
terminal_area/files.rs     324    terminal_area, background, webview, sidebar
terminal_header.rs         221    terminal_area::DocTarget
terminal_area/browser.rs   169    terminal_area
terminal_area/closing.rs   163    terminal_area
writes.rs                  161    tests call gpui::block_on
phone/events.rs            133    phone, phone::api
settings_view/sections.rs  18     sections::claude
```

`phone/api.rs` is not gpui-free.
`crates/app/src/phone/api.rs:L11`
> use gpui::{App, Context, Entity};

`graph_tree.rs`, `graph_view.rs`, `usage_panel.rs`, `usage_line.rs` and `accounts_model.rs` also name gpui, and eleven gpui-free `smoke/` modules (2,536 lines) are left out as harness code.

The cheapest cuts take the movable total from 7,769 to 9,344 lines.

- Move `PhoneView` (+472). `crates/app/src/phone/redact.rs:L10`
> use crate::terminal_area::PhoneView;
- Move `WaitingFor`, and deal with the test uses of `waiting::resolve` and `session_bar::Launch` (+721). `crates/app/src/ticker_model.rs:L16`
> use crate::waiting::WaitingFor;
- Move `DocTarget` (+221). `crates/app/src/terminal_header.rs:L17`
> use crate::terminal_area::DocTarget;
- Replace `gpui::block_on` in the `writes` tests (+161). `crates/app/src/writes.rs:L124`
> gpui::block_on(turn.run(|| order.lock().unwrap().push(i)));

## 3. Largest cycle

The largest cycle has 70 file modules, 47,284 lines (41,441 without test code); with submodules folded into their top-level module it has 39 modules and 44,662 non-test lines. The docs' figure is older or counted differently.
`docs/CI-SPEED.md:L125`
> - Module graph of `app`: **37 modules (about 41k lines) form one dependency cycle** (terminal area, settings, panels, sidebar, phone and others). `terminal_view` and `find_bar` form a second.

Members, with lines:

```
sidebar 2164; cards_panel 1826; session_bar 1636; ticker 1611; app 1537; phone::api 1344; terminal_area::ghosts 1337; diff_sidebar 1307; live_card 1283; terminal_window 1252; file_view 1141; graph_tree 1127; todo_panel 1096; terminal_area::launch 1085; usage_panel 1033; terminal_area 1030; settings_view 1022; graph_view 993; start_box 963; diff_view 918; terminal_area::cards 901; phone::server 850; phone 815; settings_view::sections::accounts 784; ticker_model 721; cards_panel::card 696; terminal_area::poll 683; cards_panel::result 645; terminal_area::windows 640; terminal_area::restoring 628; timeline_view 628; ghosts_panel 589; doc_view 573; bar_menu 568; checks_panel 566; close_prompt 566; awake 547; processes_panel 539; top_bar 525; search_panel 523; settings_view::preview 499; phone::redact 472; activity_feed 472; terminal_area::keymap 458; settings_view::sections::ghosts 454; background 422; cards_panel::copy 418; retro_view 393; notifications 375; restore_bar 366; settings_view::sections::claude 348; terminal_area::files 324; settings_view::sections::shortcuts 316; cards_panel::proposal 278; cards_panel::answer 265; page_shots_view 262; settings_view::sections::tokens 252; waiting 237; settings_view::sections::retro 229; terminal_header 221; settings_view::registry 217; settings_view::sections::layout 206; cards_panel::pr 199; toolbar 196; terminal_area::browser 169; idle_alert 151; phone::events 133; settings_view::sections::status_bar 128; cards_panel::evidence 114; settings_view::sections 18
```

The five best module-to-module cuts, applied cumulatively, leave 42,811, 41,474, 40,333, 39,237 and 38,152 lines.

- `app` to `settings_view`. `crates/app/src/app.rs:L39`
> use crate::settings_view::{SettingsEvent, SettingsView};
- `terminal_area::ghosts` to `terminal_area`. `crates/app/src/terminal_area/ghosts.rs:L35`
> use super::TerminalArea;
- `file_view` to `sidebar`. `crates/app/src/file_view.rs:L946`
> return crate::sidebar::open_in_default_app(path);
- `todo_panel` to `terminal_area`. `crates/app/src/todo_panel.rs:L29`
> use crate::terminal_area::TerminalArea;
- `terminal_area` to `terminal_area::launch` (several names, so a larger job). `crates/app/src/terminal_area.rs:L108`
> pub(crate) use launch::{Offer, found_shells, missing_shell};

Single references barely dent it: removing all 45 references into `terminal_area` would still leave 23,809 lines.

## 4. External crates of the movable modules

The nine listed modules plus `result_view` need `serde_json` (`ghosts_model`) and `windows-sys` (`console`) beyond `core`; their tests add `tempfile`.
`crates/app/src/ghosts_model.rs:L12`
> use serde_json::Value;

`crates/app/src/console.rs:L24`
> unsafe { windows_sys::Win32::System::Console::GetConsoleProcessList(ids.as_mut_ptr(), 2) }

The phone modules add `serde`, `sha2`, `getrandom`, `p256`, `aes-gcm`, `hkdf`, `base64`, `ureq`, `rustls` and `flume`. A literal "`core` only" therefore fails.
`docs/adr/0026-app-model-crate.md:L13`
> - It depends on `core` only, never on `gpui`, `wry` or `tao`.

## 5. cards_model.rs and app.rs

```
cards_model.rs lines  Content
25-92                 condense and its limits
93-198                CardFilter, PanelTarget, PanelState
199-425               visibility, ordering, labels, option choice, answers
426-521               PrLines and PR wording, successor
522-699               CardView, Part, Preview, ProposalView
700-845               OptionRow, EvidenceView, ScriptView, DeliveryView
846-972               card_view, shows_session
973-1700              tests
```

```
app.rs lines  Content                                                                                       gpui-free
56-91         constants, Drag, place, slot, ScreenKind                                                      yes
92-152        struct AppView                                                                                no
153-1335      impl AppView: construction, terminals, panels and sizing, drag and keys, accessors, settings  mostly no
1336-1349     stretched                                                                                     by itself yes, but calls motion::rubber_clamp
1350-1520     Focusable, Render                                                                             no
1521-1537     tests
```

So `app.rs` holds only a few dozen lines of gpui-free helpers.

## Unverified

Nothing was compiled, so visibility, orphan-rule and method-resolution errors could still appear. The graph comes from a text script reading `use` lines and paths, not from the compiler. The cycle cuts come from a beam search and may not be optimal. The `impl AppView` body was judged from its signatures, not read in full.

The script is at `~/AppData/Local/Temp/claude/s/635022674059/scratchpad/mg.py`, driven by `fin.py` beside it.
