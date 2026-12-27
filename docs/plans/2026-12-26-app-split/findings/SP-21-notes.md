# SP-21 notes

Commits bc5f616 and 9473c8a on `run/app-split-sp-21`. No test failed in any stress run, so every cause is read in the code, not reproduced.

| Test | Cause (all: read in the code, not reproduced) | Fix | Before, a66b5b3 | After, 9473c8a |
|---|---|---|---|---|
| `warnings` two_sessions_on_one_file | 60 s wait on a real child program under a 90 s kill | 240 s wait, 300 s kill | 20/20 | 20/20 |
| `waiting` a_session_that_waits | same | same | 20/20 | 20/20 |
| `find` find_steps_through_matches | same | same; also waits on screen rows | 20/20 | 20/20 |
| `fresh` a_cards_button_continues | same | 240 s from `Harness::sized` on, 300 s kill | 20/20 | 20/20 |
| `live_card` the_card_follows | same | 240 s, 300 s | 20/20 (slowest 29 s) | 20/20 (slowest 28 s) |
| `notify` (12 tests) | same | 240 s in `setup`, 300 s | 20/20 each | 20/20 each |
| `scroll` shell_scrollback | same | same; also waits on a screen row | 20/20 | 20/20 |

TEST-PLAN "Load", baseline: steps 2 and 4 held (three lanes past compiling before the stress run; all loops going at its end, no run failed before cargo; uploads failed only later, disk full). From about 12:22 to 12:28 two lanes waited for a slot, with SP-07 and SP-12 in them.
After: step 2 held when the stress run was launched (13:21); it then waited for a slot until about 13:33. Step 4 held. During its tests, lanes 1 and 3 ran from about 13:42, lane 2 waited, and other sub-plans' builds held slots: every 30 s sample from 13:40 showed three other lanes building or testing.
