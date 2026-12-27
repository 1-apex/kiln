> Run 1 handoff. Replaced by `HANDOFF-RUN2.md`; do not use this file for the current state.

# App split handoff (2026-12-26)

Plan: `docs/plans/2026-12-26-app-split` (untracked, never commit). Current state: `STATUS.md`. Run 2 handoff (read this next): `HANDOFF-RUN2.md`.

## Done
- SP-01 to SP-06 and SP-15 done, all on `run/2026-12-26-app-split` at `a66b5b3` (SP-01 `efe6cb4`, SP-02 `098f3ef`, SP-03 merged as `d360011`, SP-04 merged as `64c8c6b`, SP-05 merged as `492fe2c`, SP-06 merged as `a66b5b3`). SP-15 is plan folder only, no commit. Notes: `findings/SP-03-notes.md`.
- Run 1 ended at the user's limit. Run 2 (2026-12-26, second run) is open: see the "Run 2" lines in `STATUS.md`.
- Linux-only cases of SP-05 and SP-06 passed on the build machine at `20b7c1f` in an independent run (overflow 14 ok, slots 18 ok, 0 skipped).
- Repo `STATUS.md` committed as `79919bb` on `docs/next-round-part-4`. Pushed to origin (user approved).
- Worktree `.claude/worktrees/run-app-split-sp06` removed; its branch `run/2026-12-26-app-split-sp06` kept. The worktrees for SP-03 and SP-04 are no longer in `git worktree list`; their branches remain.

Minor, from the reviews:
- `steps.sh:49-66` prints only the FAIL line for a compile error or failed doctest.
- `check.sh -p none` runs nothing and exits 0.
- `documents_read` misses paths built with `join()`.
- `check.sh:59`: a malformed list line without a folder silently skips that document.
- `shape.rs:29`: `.exists()` should be `.is_file()`.
- The `ci.yml` `script tests` step and Linux smoke are unproven until the first push (SP-07).
- `slot.sh:42`: Git Bash converts `//x`-style arguments.
- `slot.sh:26-28`: a restarted sccache server can inherit fd 9 and hold the slot.
- `docs/CI.md:54` does not say `check.sh` needs Windows or Linux.

## Next
- Run 2 (see `STATUS.md`): SP-07 (`ca026d3`, merge `18f9c80`) and SP-08 (`63d3e77`, merge `d034ea5`) are on the run branch. SP-08 done; SP-07 open for step 1, the live CI proof, which needs the push. The check of the first 14 commits for secrets and personal information passed. The push waits for disk space on the build machine. Review minors: `STATUS.md`. In progress: SP-12, SP-13, SP-16 to SP-21, each on `run/app-split-sp-NN` in `.claude/worktrees/sp-NN`. Nothing ready next. Push of the run branch in batches and one draft PR are approved (decision 046); no merge.
- A lane folder named after the sp06 worktree remains on the build machine. It was not removed; delete it there.

## Waiting on the user
- Pushed the repo status commit `79919bb` to `docs/next-round-part-4` (done; decision 046 covers the run branch only).

## Limits
- Push only the run branch, in batches, after a check for secrets and personal information; one draft PR to `main` (decision 046). Merges to `main` by the owner only. Never commit the plan folder (SP-31 does).
- Leave `docs/grilling-*.md`, `tickets/` and other worktrees alone.
- No new unit starts above 70% of the 5 hour usage.
- Usage check (read only): `python -I -c "import json;print(json.load(open(r'~\AppData\Local\Kiln\data\usage.json'))['account_limits']['<account>']['five_hour'])"` prints `[recorded ms, percent, reset s]`. The top-level "limits" figure is a different login: ignore it.

## User's words
- "/dictator docs/plans/2026-12-26-app-split - do the first 2 layers and then update status"
- "stop after 2 layers and are above 60% of our 5 hour usage. if we finish 2 layers and are below 50%, do 1 more layer. If below 65% after 3 layers, do 1 more layer. Nothing else though. Don't start when above 70% of my 5 hour limit."

## Prompt for the next General
```
You are the General. Read ~\AppData\Local\Kiln\data\accounts\<account>\skills\dictator\SKILL.md and follow it. Folder: C:\Development\kiln. Handoff: C:\Development\kiln\docs\plans\2026-12-26-app-split\HANDOFF.md
```
