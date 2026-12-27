# Splitting the eight shared files

## Answer

All eight can be split; sharing pairs fall from 143 to 117 (counted; assignment judged). Line numbers are counted at c8ccd58, without new `use` lines.

## Split table

New files are child modules, following findings 04's crate lines.

```
app.rs 1537 -> 572 lines stay
    ScreenKind 85-90, AppView 92-151, new 154-302, window_moved 304-312, save_window_state 314-320,
    focus_terminal 651-661, session_bar 1006-1010, main_window 1012-1014, terminals 1016-1018,
    screen 1020-1022, workspace 1024-1026, settings_view 1028-1030, workspace_opened 1032-1048,
    confirm_quit 1050-1062, show_main 1064-1067, hide 1069-1089, AppView 1350-1354,
    focus_handle 1351-1353, AppView 1356-1519, render 1357-1518
  + crates/app/src/app/panels.rs 442
    Drag 61-64, place 66-73, slot 75-83, diff_panel 493-495, set_diff_panel_collapsed 497-518,
    toggle_diff_panel 520-522, bump 524-534, is_open 536-544, share_of 546-554, open_shares 556-562,
    shown_shares 564-568, keep 570-575, bar 577-579, limit_for 581-583, reshare 585-596,
    save_widths 598-611, columns 613-621, columns_for_test 623-626, handle_focus_for_test 628-631,
    set_panel_sides 633-644, shown 646-649, sync_visible 663-676, sync_sidebar_hidden 678-688,
    column 690-811, drag_panel 924-943, resize 945-962, end_drag 964-969, share_evenly 971-977,
    handle_key 979-1004, stretched 1334-1348, 1 tests in 1525-1536
  + crates/app/src/app/terminals.rs 82
    ensure_terminals 322-338, attach_terminals 340-402
  + crates/app/src/app/side_panels.rs 200
    ensure_sidebar 404-491, todo_panel 813-816, set_todo_open 818-841, ghosts_panel 843-846,
    set_ghosts_open 848-866, restore_bar 868-871, sidebar 873-875, sidebar_collapsed 877-879,
    save_sidebar_state 881-885, set_sidebar_collapsed 887-904, toggle_sidebar 906-911,
    focus_sidebar 913-922
  + crates/app/src/app/settings_flow.rs 241
    open_settings 1091-1130, settings_saved 1132-1143, apply_settings 1145-1180,
    accounts_changed 1182-1195, choose_bar_entry 1197-1221, change_settings 1223-1246,
    settings_for_test 1248-1252, muted 1254-1258, toggle_mute 1260-1269, save_folders 1271-1296,
    save_muted 1298-1324, close_settings 1326-1331
settings_view.rs 1022 -> 436 lines stay
    SettingsEvent 39-48, SettingsView 50-50, has_row 52-55, listed_sections 57-64,
    ChosenSection 66-68, ChosenSection 70-70, PrefixRow 79-82, SettingsView 84-153, take_name 155-160,
    switch 162-179, new 182-314, watch 316-319, SettingsView 913-917, focus_handle 914-916,
    SettingsView 919-1022, render 920-1021
  + crates/app/src/settings_view/nav.rs 198
    focus_search 321-323, clear_search 525-528, choose 530-535, listed 537-560, show_row 562-577,
    open_section_of 579-583, setting_row 585-642, content 644-679, section_list 681-717
  + crates/app/src/settings_view/save.rs 306
    take_bar_choice 325-379, save 381-427, first_error 429-440, err 442-444, footer_error 446-451,
    is_unsaved 453-459, unsaved 461-465, differs_from_default 467-474, reset 476-487,
    request_save 489-494, request_close 496-505, stop_asking 507-511, escape 513-523,
    refused_notice 719-728, footer 730-806, quit_row 895-911
  + crates/app/src/settings_view/test_access.rs 82
    listed_keys 811-817, unsaved_count 819-821, asking 823-825, footer_bounds 827-829,
    content_bounds 831-834, scrolled_by 836-838, scroll_to_y 840-842, focus_row 844-846,
    row_has_focus 848-850, row_bounds 852-858, point_at 860-866, previewed 868-870,
    preview_has_sidebar 872-879, is_in_view 881-892
terminal_area.rs 1030 -> 448 lines stay
    pub type DropTarget = (WindowId, PaneId, DropZone); 112-113,
    pub type PaneBounds = Rc<RefCell<HashMap<(WindowId, PaneId), Bounds<Pixels>>>>; 115-116,
    pub type DimmedPanes = Rc<RefCell<HashSet<(WindowId, PaneId)>>>; 118-119, TerminalArea 195-195,
    TerminalArea 224-354, new 357-489, 1 tests in 1000-1029
  + crates/app/src/terminal_area/events.rs 64
    DragSource 121-127, AreaEvent 151-177, DocTarget 179-184, doc_target 186-193, AreaSummary 197-207
  + crates/app/src/terminal_area/session_info.rs 247
    of_this_run 209-214, session_terminal 645-658, session_in 660-668, session_name 670-677,
    ended_name 679-692, unseen_warnings 694-700, mark_warning_seen 702-706, digests 708-711,
    set_notice 713-717, focus_chip 719-722, show_session 724-736, show_decision 738-741,
    open_ticket 743-746, focused_tab 748-752, attention 754-756, clicked 758-760,
    found_commands 762-773, service 775-777, windows 779-781, layout 783-786, cwd 788-791,
    set_cwd 793-795, brief_context 797-801, set_context 803-807, notice 809-811, view 813-815,
    window_handle 817-820, summary 822-843, terminal 845-847, terminal_view 849-852,
    window_label 854-861, session_label 863-866, tab_label 868-883
  + crates/app/src/terminal_area/tabs.rs 117
    system_shell 216-222, chosen_shell 885-890, new_shell 892-895, status_bar_hidden 897-902,
    status_bar_text 904-908, default_spec 910-928, save_tabs 930-941, after_change 943-951,
    numbers 953-955, renumber 957-966, kind 968-975, dimmed_panes 977-980, settings 982-985,
    active_terminal 987-993
  + crates/app/src/terminal_area/queries.rs 154
    header 491-494, left_running 496-499, usage_totals 501-504, show_usage_card 506-516,
    set_sidebar_hidden 518-520, sessions 522-525, workspace 527-529, session_card_records 531-544,
    ask_session 546-550, living_terminal 552-564, sidebar_hidden 566-569, cards 571-573, dirs 575-577,
    chips 579-595, tickets_enabled 597-602, usage 604-607, ticker_items 609-612, needs_you 614-617,
    tickets_awaiting 619-622, chip_keys 624-628, with_ticker_input 630-643
cards_panel.rs 1826 -> 480 lines stay
    ViewerMove 79-81, CardScroll 83-86, COPY_KEY 92-95, UserConfig 99-100, UserConfig 102-102,
    CardChoose 107-110, image_width 117-121, bind_keys 123-149, pub type CardHandler<V> = fn(&mut V,
    CardCmd, &mut Window, &mut Context<V>); 253-254, CardsPanel 256-310, new 313-366, handle 692-837,
    CardsPanel 1761-1818, render 1762-1817, quiet 1820-1826
  + crates/app/src/cards_panel/commands.rs 102
    CardCmd 151-251
  + crates/app/src/cards_panel/panel_view.rs 203
    is_open 368-371, origin 373-376, showing 378-381, show 383-394, switch 396-411, look 413-416,
    width 418-424, settle_width 426-431, drop_hidden_look 433-456, pressed_at 458-461, view 463-466,
    focus_card 468-473, retro 475-479, live 481-485, toggle_session 487-506, show_asked 508-513,
    show_card 515-530, close 532-534, close_from 536-547, dismiss 549-555, set_filter 678-680,
    set_show_resolved 682-685, set_ticket_only 687-690
  + crates/app/src/cards_panel/card_views.rs 65
    views 557-566, listed 568-572, view_of 630-676
  + crates/app/src/cards_panel/export.rs 56
    copy_text 574-591, save_page 593-628
  + crates/app/src/cards_panel/pr_actions.rs 162
    pr_of 839-843, answer_pr 845-871, press_merge 873-891, chat 893-912, watch_checks 914-945,
    check 947-972, follow_replaced 974-999
  + crates/app/src/cards_panel/answering.rs 118
    listen 1001-1019, answer_of 1021-1051, send 1053-1074, drop_stale_notes 1076-1098,
    note_for 1100-1117
  + crates/app/src/cards_panel/drafts.rs 194
    read_script 1119-1144, kept 1146-1150, draft_state 1152-1158, typed_name 1160-1165,
    read_proposal 1167-1218, scroll_draft 1220-1229, save 1231-1264, undo 1266-1288,
    on_card 1290-1311
  + crates/app/src/cards_panel/tabs.rs 64
    render_tabs 1313-1375
  + crates/app/src/cards_panel/list.rs 382
    render_row 1377-1445, render_needs 1447-1455, render_tickets 1457-1467, render_cards 1469-1741,
    scrolling 1744-1747, scrolling_within 1749-1759
ticker.rs 1611 -> 701 lines stay
    Focused 94-101, Ticker 103-125, new 183-260, anchor 262-265, anchor_of 267-276,
    usage_panel 278-281, checks_panel 283-286, processes_panel 288-291, close_processes 293-300,
    painted 302-306, focused 358-389, segments 391-432, shows 434-437, items 449-452,
    SharedIcon 1146-1147, SharedIcon 1149-1153, path 1150-1152, Ticker 1155-1483, render 1156-1482
  + crates/app/src/ticker/layout.rs 340
    Place 69-78, Place 80-92, priority 81-91, measure 157-173, panel_left 175-180, fit_fresh 462-472,
    place_label 474-501, scale 506-510, strip_height 512-514, meter_width 516-518,
    text_for_height 520-531, stretch 533-539, button_height 541-543, icon_side 545-547,
    bar_content 549-567, text_width 569-574, render_place 577-635, 7 tests in 1491-1610
  + crates/app/src/ticker/resize.rs 58
    Resize 127-133, size 308-311, save_size 313-316, start_resize 318-333, drag_resize 335-346,
    end_resize 348-356
  + crates/app/src/ticker/checks.rs 84
    check_label 439-447, render_checks 928-1001
  + crates/app/src/ticker/menu.rs 65
    perform 454-459, with_menu 866-877, open_menu 879-900, render_item 902-924
  + crates/app/src/ticker/usage.rs 227
    meter_bar 638-659, render_segment 661-739, rules_within 741-747, segment_width 749-770,
    render_usage 773-864
  + crates/app/src/ticker/cards_button.rs 62
    render_cards_button 1005-1065
  + crates/app/src/ticker/activity.rs 74
    render_activity 1067-1103, render_running 1107-1143
sidebar.rs 2164 -> 323 lines stay
    bind_keys 66-74, FocusTarget 82-87, TicketsSidebar 133-170, drain_writes 173-176, new 178-273,
    TicketsSidebar 1269-1273, focus_handle 1270-1272, TicketsSidebar 1287-1362, render 1288-1361
  + crates/app/src/sidebar/detail.rs 281
    Detail 89-119, existing_doc 125-131, detail_id 397-399, detail_ticket 401-403, timeline 405-409,
    detail_error 411-413, write 571-596, open_detail 598-670, close_detail 672-680,
    reload_detail 682-715, edit 717-731, edit_then 733-778, saving 1135-1138, begin_close 1144-1151
  + crates/app/src/sidebar/edits.rs 263
    allowed_by_line 121-123, save_title 780-803, add_comment 805-822, add_label 824-854,
    remove_label 856-872, set_agent_ready 874-891, agent_ready 893-899, allowed_by_line 901-908,
    set_priority 1058-1069, set_state 1071-1100, set_result_cards 1102-1133, result_cards 1140-1142,
    start_session 1153-1167, open_working_doc 1169-1183, open_doc_as_file 1185-1192,
    open_in_editor 1194-1200
  + crates/app/src/sidebar/list.rs 525
    start_watching 275-308, set_retention_days 310-315, refresh 317-333, apply_snapshot 335-356,
    set_sessions 358-368, regroup 370-383, groups 385-387, loaded 389-391, selected 393-395,
    row_running 415-423, input_event 425-452, select_first 454-461, request_focus 463-466,
    move_by 468-476, toggle_group 478-483, set_show_all_done 485-488, set_input 490-492,
    quick_create 494-569, render_list 1396-1466, render_item 1468-1641
  + crates/app/src/sidebar/repo.rs 148
    set_repo 910-925, repo 927-931, refresh_ghost 933-956, read_places 958-977, render_repo 979-1056
  + crates/app/src/sidebar/open.rs 102
    load_snapshot 1203-1218, open_command 1220-1235, open_in_default_app 1237-1267,
    body_text 1275-1285, 2 tests in 2140-2163
  + crates/app/src/sidebar/detail_view.rs 522
    heading 1364-1371, chip 1373-1382, pulsing 1384-1393, render_detail 1643-2101,
    relation_link 2103-2133
phone/api.rs 1344 -> 410 lines stay
    pub type Job = Box<dyn FnOnce(&mut TerminalArea, &mut Context<TerminalArea>) + Send>; 40-41,
    pub type Door = Arc<Mutex<Option<flume::Sender<Job>>>>; 43-44, attach 62-76, view 123-136,
    act 138-162, logged 164-182, record 184-198, short_path 499-511, without_paths 513-522,
    limit_json 691-696, sections 698-778, subscribe 902-912, get 914-931, post 933-945,
    handle 947-971, told_without_folders 973-981, 2 tests in 993-1343
  + crates/app/src/phone/api/reply.rs 45
    Reply 78-83, reply 85-91, ok 93-95, refuse 97-99, missing 101-103, unavailable 105-107,
    still_working 109-111, busy 113-115, send 117-121
  + crates/app/src/phone/api/cards.rs 335
    Confirm 200-205, Confirms 207-209, Confirms 211-235, ask 212-226, take 228-234, card_of 237-247,
    offered 249-259, needs_second 261-265, answered 267-285, answer 287-360, put_aside 362-378,
    card_json 524-604, 5 tests in 1012-1105
  + crates/app/src/phone/api/ghosts.rs 95
    stop_ghost 380-390, has_run 392-398, allow_ghost 400-418, start_ghost 420-460,
    of_workspace 780-784, 1 tests in 1054-1059
  + crates/app/src/phone/api/todos.rs 37
    todo_write 462-469, add_todo 471-482, tick_todo 484-497
  + crates/app/src/phone/api/results.rs 422
    result_json 606-640, content_json 642-689, is_network_path 786-801, picture_type 803-816,
    read_picture 818-838, reaches_network 840-843, result_picture 845-876, picture 878-881,
    slot_picture 883-900, 9 tests in 1039-1311
cards_model.rs 1700 -> 86 lines stay
    3 tests in 981-1575
  + crates/app-model/src/cards_model/condense.rs 127
    INFO_LINES 24-25, Condensed 31-38, condense 40-90, 4 tests in 1129-1191
  + crates/app-model/src/cards_model/panel.rs 281
    CardFilter 92-98, ALL 101-101, label 103-109, admits 111-117, PanelTarget 120-132,
    PanelTarget 134-139, same_view 135-138, PanelState 141-166, PanelState 168-195,
    toggle_part 169-175, toggle_expanded 177-181, toggle_evidence 183-187, collapse 189-194,
    visible 197-231, hold_order 233-238, is_put_aside 240-243, open_counts 245-252,
    6 tests in 1010-1330
  + crates/app-model/src/cards_model/view.rs 338
    relative_time 254-263, who_line 265-273, CardView 520-583, Part 585-594, Preview 596-607,
    ProposalView 609-623, ProposalView 625-631, allows 626-630, is_save 633-636, sightings 638-655,
    with_proposal 657-674, proposal_of 676-695, OptionRow 697-707, OptionRow 709-713, tag 710-712,
    From 715-726, from 716-725, EvidenceView 728-737, EvidenceView 739-762, summary 740-761,
    ScriptView 764-771, with_script 773-792, DeliveryView 794-805, delivery_view 807-835
  + crates/app-model/src/cards_model/answers.rs 253
    with_session 275-289, primary_option 291-306, outgoing 308-323, effective_choice 325-329,
    stepped 331-338, How 340-346, answer_for 348-363, answer_given 365-372, answer_said 374-408,
    7 tests in 1021-1699
  + crates/app-model/src/cards_model/pr.rs 209
    picture_width 413-422, PrLines 424-443, checks_line 445-465, pr_lines 467-487, pr_says 489-505,
    successor 507-518, 5 tests in 1577-1677
  + crates/app-model/src/cards_model/card_view.rs 406
    card_view 837-966, shows_session 968-971, 10 tests in 993-1463
```

## Replay

`python -I report.py` (over `shared-items.json`; "small places": main structs, `new`, `render` and dispatchers)

```
pairs sharing an app file          today  after
(a) as is                             143    117
(b) no small places, no imports        99     80
(a) cards_model files not app files     -    113
(b) cards_model files not app files     -     77
all eight files ignored                61
same function or item                  73     73
split only app           (a) 138 (b) 132
split only settings_view (a) 137 (b) 124
split only terminal_area (a) 137 (b) 121
split only cards_panel   (a) 141 (b) 133
split only ticker        (a) 143 (b) 136
split only sidebar       (a) 140 (b) 131
split only phone/api     (a) 143 (b) 132
split only cards_model   (a) 139 (b) 131
(b) after split, files with most pairs: app/settings_flow 10, app/terminals 6, ticker 6, cards_panel/panel_view 6, settings_view/registry 6, terminal_area/events 3, ticker/cards_button 3, assets 3, cards_model/panel 3
```

An item is a hunk header, so new functions count against neighbours. Vanished names were placed by judgment.

The `(b) after split` line lists the main remaining meeting places.

## Long functions

Lines and writers (sub-plans) are counted; cuts are judged.

| function | lines | where | writers | cut |
|---|---|---|---|---|
| sidebar `render_detail` | 459 | `crates/app/src/sidebar.rs:1643` | 2 | yes, one function per block |
| ticker `render` | 327 | `crates/app/src/ticker.rs:1156` | 3 | partly |
| `render_cards` | 273 | `crates/app/src/cards_panel.rs:1469` | 1 | yes, order then draw |
| app `render` | 162 | `crates/app/src/app.rs:1357` | 4 | yes, keeping call order |
| app `new` | 149 | `crates/app/src/app.rs:154` | 3 | partly |
| `handle` | 146 | `crates/app/src/cards_panel.rs:692` | 3 | yes, one method per arm |
| terminal `new` | 133 | `crates/app/src/terminal_area.rs:357` | 4 | partly |
| settings `new` | 133 | `crates/app/src/settings_view.rs:182` | 5 | yes, as `State::new` |
| `card_view` | 130 | `crates/app/src/cards_model.rs:837` | 3 | yes, pure |
| app `column` | 122 | `crates/app/src/app.rs:690` | 1 | yes |
| sidebar `new` | 96 | `crates/app/src/sidebar.rs:178` | 3 | yes |
| `sections` | 81 | `crates/app/src/phone/api.rs:698` | 4 | yes, one per section |

Ticker widths are split by position, so cuts must keep order.
`crates/app/src/ticker.rs:L1264-1268`
>         let (place_shown, shown) = shown.split_at(places.len());
>         let (segment_shown, shown) = shown.split_at(segments.len());
>         let (reset_shown, shown) = shown.split_at(segments.len());
>         let (activity_shown, shown) = shown.split_at(usize::from(activity));
>         let (check_shown, fresh_shown) = shown.split_at(if check.is_some() { 3 } else { 0 });

Some `handle` arms return early, skipping `cx.notify()`.
`crates/app/src/cards_panel.rs:L710-715`
>             CardCmd::Pressed { key, held } => {
>                 if held || !self.state.held.insert(key) {
>                     cx.stop_propagation();
>                 }
>                 return;
>             }

Settings already has per-feature `State::new`.
`crates/app/src/settings_view.rs:L258-260`
>             retro: sections::retro::State::new(&settings, window, cx),
>             ghosts: sections::ghosts::State::new(&settings, window, cx),
>             tokens: sections::tokens::State::new(&settings, window, cx),

## Order

Child modules already exist.
`crates/app/src/cards_panel.rs:L53-56`
> mod answer;
> mod card;
> mod copy;
> mod evidence;

`cards_model` needs `result_view`, which moves too.
`crates/app/src/cards_model.rs:L17`
> use crate::result_view::{ResultView, result_view};

Re-exporting here keeps `crate::cards_model` paths.
`crates/app/src/main.rs:L12`
> mod cards_model;

## Owner choices

ADR-0030, adding `result_view`, is now accepted.
`C:/Development/kiln/docs/plans/2026-12-26-app-split/adrs/0030-app-model-crate-changes.md:L3`
> Status: accepted (2026-12-26)

It still wants a timing before any move; timings are ruled out.
`C:/Development/kiln/docs/plans/2026-12-26-app-split/adrs/0030-app-model-crate-changes.md:L19`
> - The before time is recorded before any module moves.

## Judgment

Judgment: all eight can run at once, each editing its old file and new children only, if old files `pub use` moved items and moved private methods become `pub(super)`. `cards_model` moves, then splits, and alone touches `main.rs` and manifests. No feature branch should be open on these files.

Judgment: hard ones are `ticker.rs` (327-line `render` stays), `app.rs` and `terminal_area.rs` (the rest is struct and wiring) and `sidebar.rs` (`detail_view` exceeds 500 lines until cut).

Judgment: the same-item count stays 73, so cutting `new`, `render`, `handle` and `sections` is a worthwhile second step. The replay is a best case.

Judgment: only the owner can allow that timing, or waive it, before `cards_model` moves.

## Unverified

Nothing was compiled, so visibility, import cycles and re-exports are untested. Calls between new files were not traced. `use` hunks and two `tests` items stayed in old files. Cuts for `render_detail`, `render_cards`, ticker `render` and sidebar and ticker `new` rest on outlines.
