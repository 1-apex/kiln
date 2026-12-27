# Which app files kept sub-plans apart

Of 780 pairs of sub-plans that changed `app` source in the last run, 143 shared a file and 73 shared an item inside a file, imports left out.

`python -I pairs.py` (scratchpad `pairs05`, range `342b679..3696dbc`, e2e and smoke left out)

```
sub-plans touching app source 40 pairs 780 pairs sharing a file 143
file | writers | pairs | pairs on the same item
terminal_area.rs 8 28 11
settings_view.rs 8 28 16
app.rs 7 21 10
cards_model.rs 6 15 6
cards_panel.rs 6 15 10
main.rs 5 10 10
ticker.rs 5 10 7
sidebar.rs 5 10 4
phone/api.rs 5 10 10
without terminal_area.rs -> 127
without settings_view.rs -> 113
without app.rs -> 99
--without six views 79 and cards_model 69 and phone/api 61
--same item, file head left out 73
```

The six views are `app`, `settings_view`, `terminal_area`, `cards_panel`, `ticker` and `sidebar`. The items shared most are the main struct, its `new` and `render`.

## Unverified

The counts after a split are the best case: they assume no two sub-plans meet in the new files. A pair can also be held apart by a real dependency, which the script does not see.
