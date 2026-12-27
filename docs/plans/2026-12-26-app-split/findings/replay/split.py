import json,re,itertools,collections,ol
M={
'app':{
 'app/panels':'place slot Drag diff_panel set_diff_panel_collapsed toggle_diff_panel bump is_open share_of open_shares shown_shares keep bar limit_for reshare save_widths columns columns_for_test handle_focus_for_test set_panel_sides shown sync_visible sync_sidebar_hidden column drag_panel resize end_drag share_evenly handle_key stretched a_divider_stretches_past_its_limits_and_keeps_the_limit drag_sidebar end_sidebar_drag',
 'app/side_panels':'ensure_sidebar todo_panel set_todo_open ghosts_panel set_ghosts_open restore_bar sidebar sidebar_collapsed save_sidebar_state set_sidebar_collapsed toggle_sidebar focus_sidebar',
 'app/terminals':'ensure_terminals attach_terminals',
 'app/settings_flow':'open_settings settings_saved apply_settings accounts_changed choose_bar_entry change_settings settings_for_test muted toggle_mute save_folders save_muted close_settings'},
'settings_view':{
 'settings_view/save':'take_bar_choice save first_error err footer_error is_unsaved unsaved differs_from_default reset request_save request_close stop_asking escape footer refused_notice quit_row',
 'settings_view/nav':'focus_search clear_search choose listed show_row open_section_of setting_row content section_list',
 'settings_view/test_access':'listed_keys unsaved_count asking footer_bounds content_bounds scrolled_by scroll_to_y focus_row row_has_focus row_bounds point_at previewed preview_has_sidebar is_in_view'},
'terminal_area':{
 'terminal_area/events':'DragSource AreaEvent DocTarget doc_target AreaSummary',
 'terminal_area/queries':'usage_totals show_usage_card set_sidebar_hidden sessions workspace session_card_records ask_session living_terminal sidebar_hidden cards dirs chips tickets_enabled usage ticker_items needs_you tickets_awaiting chip_keys with_ticker_input header left_running',
 'terminal_area/session_info':'session_terminal session_in session_name ended_name unseen_warnings mark_warning_seen digests set_notice focus_chip show_session show_decision open_ticket focused_tab attention clicked found_commands service windows layout cwd set_cwd brief_context set_context notice view window_handle summary terminal terminal_view window_label session_label tab_label of_this_run',
 'terminal_area/tabs':'system_shell chosen_shell new_shell status_bar_hidden status_bar_text default_spec save_tabs after_change numbers renumber kind dimmed_panes settings active_terminal'},
'cards_panel':{
 'cards_panel/commands':'CardCmd',
 'cards_panel/panel_view':'is_open origin showing show switch look width settle_width drop_hidden_look drop_hidden_wide pressed_at view focus_card retro live toggle_session show_asked show_card close close_from dismiss toggle set_filter set_show_resolved set_ticket_only',
 'cards_panel/card_views':'views listed view_of',
 'cards_panel/export':'copy_text save_page',
 'cards_panel/pr_actions':'pr_of answer_pr press_merge chat watch_checks check follow_replaced',
 'cards_panel/answering':'listen answer_of send drop_stale_notes note_for',
 'cards_panel/drafts':'read_script kept draft_state typed_name read_proposal scroll_draft save undo on_card',
 'cards_panel/tabs':'render_tabs',
 'cards_panel/list':'render_row render_needs render_tickets render_cards scrolling scrolling_within'},
'ticker':{
 'ticker/layout':'Place priority measure panel_left fit_fresh place_label scale strip_height meter_width text_for_height stretch button_height icon_side bar_content text_width render_place the_panel_starts_under_its_chip_and_stays_inside_the_strip the_fresh_button_shrinks_before_anything_hides the_token_counts_take_their_rules_and_go_together the_strip_and_meters_grow_with_the_text the_limit_bars_are_72_px_at_the_default_size a_drag_snaps_to_whole_text_sizes_and_stops_at_the_limits a_bigger_bar_drops_items_in_the_same_order',
 'ticker/resize':'Resize size save_size start_resize drag_resize end_resize',
 'ticker/usage':'meter_bar render_segment rules_within segment_width render_usage',
 'ticker/menu':'with_menu open_menu render_item perform',
 'ticker/checks':'check_label render_checks',
 'ticker/cards_button':'render_cards_button',
 'ticker/activity':'render_activity render_running'},
'sidebar':{
 'sidebar/list':'start_watching set_retention_days refresh apply_snapshot set_sessions regroup groups loaded selected row_running input_event select_first request_focus move_by toggle_group set_show_all_done set_input quick_create render_list render_item',
 'sidebar/detail':'Detail existing_doc detail_id detail_ticket timeline detail_error write open_detail close_detail reload_detail edit edit_then saving begin_close',
 'sidebar/edits':'allowed_by_line save_title add_comment add_label remove_label set_agent_ready agent_ready set_priority set_state set_result_cards result_cards start_session open_working_doc open_doc_as_file open_in_editor',
 'sidebar/repo':'set_repo repo refresh_ghost read_places render_repo',
 'sidebar/detail_view':'render_detail relation_link heading chip pulsing',
 'sidebar/open':'load_snapshot open_command open_in_default_app body_text body_text_drops_the_comments_section open_command_names_the_platform_opener'},
'phone/api':{
 'phone/api/reply':'Reply reply ok refuse missing unavailable still_working busy send',
 'phone/api/cards':'Confirm Confirms ask take card_of offered needs_second answered answer put_aside keys card_json options_waiting_and_titles_are_scrubbed a_phone_saves_nothing_and_opens_no_chat merging_discarding_and_allowing_take_a_second_press a_second_press_counts_once_for_what_it_was_asked_for_and_in_time',
 'phone/api/results':'result_json content_json is_network_path picture_type read_picture reaches_network result_picture picture slot_picture result_card pictured a_network_picture_is_not_read a_result_is_told_without_folders_failed_parts_first only_pictures_named_by_the_card_are_found a_replaced_picture_changes_what_is_sent a_result_picture_up_to_5_mib_is_served_by_its_slot the_mock_and_diff_are_named_not_sent only_a_picture_of_a_size_to_send_leaves',
 'phone/api/ghosts':'stop_ghost has_run allow_ghost start_ghost of_workspace only_the_open_workspaces_ghosts_are_the_phones',
 'phone/api/todos':'todo_write add_todo tick_todo'},
'cards_model':{
 'cards_model/condense':'INFO_LINES Condensed condense condense_keeps_the_first_lines_and_marks_the_cut condense_cuts_long_lines_at_a_space_and_never_inside_a_character info_cards_condense_decisions_show_more_and_expanding_shows_all condense_closes_a_fence_it_cut_open',
 'cards_model/panel':'CardFilter ALL label admits PanelTarget same_view PanelState toggle_part toggle_expanded toggle_evidence collapse visible hold_order is_put_aside open_counts one_part_is_unfolded_at_a_time order_is_open_before_resolved_decisions_before_info_oldest_first the_ticket_filter_applies_only_while_a_ticket_is_open an_unfinished_tree_card_is_not_counted put_aside_waits_after_open_and_urgent_leads_its_group a_held_order_stays_and_new_cards_go_to_the_end put_aside_cards_leave_the_count_and_an_answered_card_stays_resolved',
 'cards_model/answers':'with_session primary_option outgoing effective_choice stepped How answer_for answer_given answer_said sending_takes_the_chosen_row_or_the_typed_answer rows the_default_is_marked_and_not_chosen arrows_move_the_choice_and_stop_at_the_ends the_other_answers_are_as_before a_passed_card_shows_the_answer_and_why a_card_answered_from_a_phone_says_so',
 'cards_model/pr':'picture_width PrLines checks_line pr_lines pr_says successor facts merge_is_off_with_its_reason_in_words a_pull_request_card_says_what_the_pointed_button_does a_replaced_card_is_followed_to_the_one_that_took_its_place a_narrow_panel_puts_before_above_after',
 'cards_model/view':'From relative_time who_line CardView Part Preview ProposalView allows is_save sightings with_proposal proposal_of OptionRow tag from EvidenceView summary ScriptView with_script DeliveryView delivery_view',
 'cards_model/card_view':'card_view shows_session a_result_card_shows_its_session_however_it_was_raised the_save_buttons_are_on_only_once_the_end_was_shown a_script_is_offered_for_saving_only_with_its_whole_text a_proposal_offers_no_save_while_its_draft_is_not_shown the_header_names_the_session_and_ticket_and_the_age_stands_apart an_agent_card_leads_with_its_answer_and_compares_its_options an_old_card_draws_its_body_and_labelled_rows enter_picks_the_first_decision_option_but_never_attaches a_resolved_card_shows_its_choice_and_no_buttons a_delivery_view_says_what_is_in_the_way_and_what_the_user_may_do'}}
def leaves(f):
    L,o=ol.items(f); r=[]
    for ind,l,s,e in o:
        if re.match(r'(pub )?mod ',l) or re.match(r'impl (AppView|SettingsView|TerminalArea|CardsPanel|TicketsSidebar|Ticker|CardFilter)\b',l): continue
        m=re.search(r'\b(?:fn|struct|enum)\s+(\w+)',l) or re.search(r'const (\w+)',l)
        t=re.match(r'impl (?:[\w:<>&]+ for )?&?(\w+)',l)
        r.append(('From' if 'From<' in l else t[1] if t else m[1] if m else l,s,e))
    return L,r
def which(f,n):
    for k,v in M[f].items():
        if n in v.split(): return k
    return f
def nm(i):
    m=re.search(r'\b(?:fn|struct|enum|mod|trait)\s+(\w+)',i)
    if m: return m[1]
    m=re.search(r'impl (?:[\w:<>]+ for )?(\w+)',i)
    if m: return m[1]
    return i
