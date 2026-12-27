# Claims

### C-001 · confirmed
**Claim:** The last plan allowed one writer at a time on the shared `app` view files.
**Needed by:** decision 005
**Evidence:** `docs/plans/2026-12-25-cards-bars-panels-speed/PLAN.md:L42`
> The dependencies keep one writer at a time on `app.rs` (19, 20, 23, 25, 28), `ticker.rs` (20, 24, 25, 26), `cards_panel/` (19, 41 to 45), `ghosts_panel.rs` (04, 28, 36) and `usage_panel.rs` (20, 32).

### C-002 · confirmed
**Claim:** The last run was limited to about four cargo lanes because load makes tests time out.
**Needed by:** decision 005
**Evidence:** `docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L73`
> - **Cargo limit:** at most about 4 cargo lanes at once; load makes tests time out

### C-003 · confirmed
**Claim:** The recorded local incremental rebuild is 15.4 s, or 12.5 s with line tables only.
**Needed by:** decision 001
**Evidence:** `docs/speed-tracking.html:L75`
> {"m": "Local incremental rebuild", "base": {"v": 15.4, "u": "s", "k": "measured", "note": "12.5 s measured with line-tables-only

### C-004 · confirmed
**Claim:** The dev profile now keeps line tables only.
**Needed by:** decision 001
**Evidence:** `Cargo.toml:L27-28`
> [profile.dev]
> debug = "line-tables-only"

### C-005 · confirmed
**Claim:** The gate for further moves is 10 s saved on the rebuild after touching a model file.
**Needed by:** decision 001
**Evidence:** `docs/CI-SPEED.md:L181-182`
> - [ ] `cargo build --timings` for a touched model file, before and after.
> - [ ] Target: 10 s or more saved on that rebuild; if not, record it and do no further split.

### C-006 · confirmed
**Claim:** `ghosts_model` uses `serde_json`.
**Needed by:** decision 003
**Evidence:** `crates/app/src/ghosts_model.rs:L12`
> use serde_json::Value;

### C-007 · confirmed
**Claim:** `cards_model` refers to `result_view`, which ADR-0026 does not list.
**Needed by:** decision 009
**Evidence:** `crates/app/src/cards_model.rs:L17`
> use crate::result_view::{ResultView, result_view};

### C-008 · confirmed
**Claim:** The phone's web server refers to `Hub` and `api`, which stay in `app`.
**Needed by:** decision 009
**Evidence:** `crates/app/src/phone/server.rs:L13`
> use crate::phone::{Hub, api};

### C-009 · confirmed
**Claim:** The fake Tailscale used by tests exists only in test builds of its own crate.
**Needed by:** decision 009
**Evidence:** `crates/app/src/phone/tailscale.rs:L325-326`
> #[cfg(test)]
> pub mod fake {

### C-010 · confirmed
**Claim:** The PC has 16 threads and is limited to four cargo runs of four jobs each.
**Needed by:** Q4.3
**Evidence:** `docs/phases/README.md:L70`
> On the dev PC (16 threads) at most 4 builders run at once, and at most 4 cargo runs with 4 jobs each.

### C-011 · confirmed
**Claim:** None of the eleven moving modules uses `gpui`, and their only reference to another `app` module is `cards_model` to `result_view`, which also moves.
**Needed by:** decision 009, SPEC R-A2.
**Evidence:** `crates/app/src/cards_model.rs:L17`
> use crate::result_view::{ResultView, result_view};
**Note:** Searched `gpui`, `crate::`, `super::`; otherwise only test-module `use super::*`. 6,233 lines.

### C-012 · confirmed
**Claim:** Outside `kiln-core` and `std`, the eleven need `serde_json` (`ghosts_model`) and `windows-sys` (`console`), and their tests add `tempfile`.
**Needed by:** decision 003, ADR-0030.
**Evidence:** `crates/app/src/console.rs:L24`
> unsafe { windows_sys::Win32::System::Console::GetConsoleProcessList(ids.as_mut_ptr(), 2) }

`crates/app/src/ghosts_model.rs:L12`
> use serde_json::Value;

`crates/app/src/diff_poll.rs:L385`
> let tmp = tempfile::tempdir().unwrap();
**Note:** Two test modules also use `serde_json`.

### C-013 · confirmed
**Claim:** No `app` file outside the eleven has an `impl` block for a type declared in them, so the orphan rule does not block the move.
**Needed by:** decision 009, SPEC R-A2.
**Evidence:** `crates/app/src/image_view.rs:L869`
> impl gpui::Render for Column {
**Note:** `impl` search for the 47 type names: only this and `impl Item` in `phone/push.rs`, judged same-named local types.

### C-014 · confirmed
**Claim:** The tests inside the eleven modules use no `app` test helper, and the eleven have no `cfg(test)` item outside their test modules that `app` tests could lose.
**Needed by:** SPEC R-A4.
**Evidence:** `crates/app/src/diff_poll.rs:L334`
> #[cfg(test)]
**Note:** One per file, above the test module. Test counts not run.

### C-015 · confirmed
**Claim:** Only `main.rs` declares the eleven modules, so re-exporting each from the crate root keeps the existing `crate::` paths.
**Needed by:** SPEC R-A2, R-B5.
**Evidence:** `crates/app/src/main.rs:L12`
> mod cards_model;
**Note:** No `#[path]` or second `mod` elsewhere. Not compiled.

### C-016 · confirmed
**Claim:** ADR-0026 lists nine modules and stops further moves if phase 67.2 saves under 10 s.
**Needed by:** decision 001, decision 009, ADR-0030.
**Evidence:** `docs/adr/0026-app-model-crate.md:L11`
> Add the crate `app-model` (`kiln-app-model`), a library. It holds view models: the `cards`, `tickets`, `ghosts`, `status_bar` and `warnings` models, `panel_sides`, `chips`, `diff_poll` and `console`.

`docs/adr/0026-app-model-crate.md:L23`
> - The gain is small (about 4k lines, 6% of `app`) and local; CI time does not change. If phase 67.2 measures under 10 s saved, no more modules move.

### C-017 · judgment
**Claim:** The 10 s gate measures a rebuild that the move does not shorten, and the time from a model edit to its test result is the loop it can shorten.
**Needed by:** decision 001, ADR-0030.
**Evidence:** `docs/CI-SPEED.md:L181-182`
> - [ ] `cargo build --timings` for a touched model file, before and after.
> - [ ] Target: 10 s or more saved on that rebuild; if not, record it and do no further split.
**Note:** Untimed. Neither decision 001 nor ADR-0030 names the command; a `--workspace` run still rebuilds `app`.

### C-018 · confirmed
**Claim:** Today's `dependency_direction` test fails once `app` depends on a second Kiln crate, so the move must change it.
**Needed by:** SPEC R-A3.
**Evidence:** `crates/core/tests/deps.rs:L108-109`
> fn binaries_depend_only_on_core_among_kiln_crates(g: &Graph) {
>     for pkg in ["kiln-app", "kiln-cli", "kiln-hook"] {
**Note:** It allows only `kiln-core`.

### C-019 · confirmed
**Claim:** `writes` needs one cut: its tests call `gpui::block_on`, and its code uses `flume`.
**Needed by:** decision 010, SPEC R-A6.
**Evidence:** `crates/app/src/writes.rs:L124`
> gpui::block_on(turn.run(|| order.lock().unwrap().push(i)));
**Note:** No `pollster`, `futures`, `async-io` or `smol` is declared, so it needs a dev-dependency or small executor.

### C-020 · confirmed
**Claim:** `terminal_header` needs one cut: moving the enum `DocTarget` out of `terminal_area`.
**Needed by:** decision 010, SPEC R-A6.
**Evidence:** `crates/app/src/terminal_header.rs:L17`
> use crate::terminal_area::DocTarget;

`crates/app/src/terminal_area.rs:L180-184`
> #[derive(Debug, Clone, PartialEq, Eq)]
> pub enum DocTarget {
>     Ticket(String),
>     External(String),
> }

### C-021 · refuted
**Claim:** `ticker_model` needs only one small cut.
**Needed by:** decision 010, QA Q2.5.
**Evidence:** `crates/app/src/ticker_model.rs:L16`
> use crate::waiting::WaitingFor;

`crates/app/src/ticker_model.rs:L367`
> use crate::session_bar::Launch;

`crates/app/src/ticker_model.rs:L424`
> let what = crate::waiting::resolve(

`crates/app/src/waiting.rs:L5`
> use gpui::{Div, div, prelude::*, px, relative};
**Note:** Two: move `WaitingFor`, and move `waiting::resolve` with `session_bar::Launch` or rewrite the test helper. ADR-0030 states no count; unchanged.

### C-022 · confirmed
**Claim:** `local/card-minors` merges into `origin/main` without conflicts and touches none of the eleven modules.
**Needed by:** decision 013, SPEC R-B6.
**Evidence:** `git merge-tree --write-tree origin/main local/card-minors; echo EXIT=$?` and `git log --oneline -4` on the branch
```
d01d37bfece20ba410a0dd300682803c0c63bc07
EXIT=0
2f5338e wip: cards panel minors, stopped
```
**Note:** Tip is unfinished; build and tests not checked.

### C-023 · confirmed
**Claim:** `local/card-minors` is the only branch with unlanded changes in `crates/app`.
**Needed by:** decision 012, decision 013.
**Evidence:** `git cherry origin/main <branch>`, counting `+` lines, for each other branch whose diff touches `crates`
```
local/dictation 0
ci/macos-baselines 0
origin/ci/macos-baselines 0
ci/chrome-lockout 0
local/ghost-setup 9   (crates/core/src/ghost only)
```
**Note:** Old `origin/ci/9a.1` to `13.1` not rechecked.

### C-024 · confirmed
**Claim:** The scripts that hold the Linux and PC cargo slots are untracked under `.claude/worktrees`, and the repository is public.
**Needed by:** QA Q4.4, decision 008.
**Evidence:** `git check-ignore -v` on `remote-check.sh`, `remote-bless.sh` and `handoff-44-64/cargo-slot.ps1`, `git ls-files .claude`, `gh repo view arenalkyle/kiln --json visibility`, and a search of `remote-check.sh`
```
.git/info/exclude:13:**/.claude/worktrees/  (all three files)
ls-files: no lines
{"visibility":"PUBLIC"}
remote-check.sh:9:HOST=the build machine
remote-check.sh:62:        for s in 1 2 3 4; do
```

### C-025 · confirmed
**Claim:** Sixteen of the last plan's 47 sub-plans listed no dependency.
**Needed by:** decision 008, QA Q2.3.
**Evidence:** `docs/plans/2026-12-25-cards-bars-panels-speed/PLAN.md:L48-49`
> | SP-01 | Planning rules, Issues block, glossary, speed page in docs/ | docs | sonnet | - |
> | SP-02 | Ghost pull requests: rows 29 to 34 | code | sonnet | - |
**Note:** Count: 16 of 47 rows end in `-`.

### C-026 · confirmed
**Claim:** Of 143 pairs sharing an app file, 61 remain without the eight files, 79 without the six views and 99 without the three busiest.
**Needed by:** decision 006, QA Q2.1.
**Evidence:** a `python -I` count over `findings/shared-items.json`, dropping the named files
```
all 143 three 99 six 79 eight 61
```
**Note:** Best cases: the files are ignored completely.

### C-027 · refuted
**Claim:** The new rule for the shared places alone takes the last plan's pairs from 143 to 99.
**Needed by:** QA Q4.5, decision 007, SPEC R-B4.
**Evidence:** `python -B` in `findings/replay`, running `replay.py` with each exclusion on its own (today's files)
```
split 0 none 143 imports-only 137 small-only 119 both 99
split 1 none 117 imports-only 99 small-only 101 both 80
```
`docs/phases/README.md:L75`
> - "Files" is what the parallel steps rest on. A builder that needs another source file says so before touching it. Free for all: one-line `mod` additions, icons in `crates/app/src/assets.rs`, one-line registrations in `crates/cli/src/main.rs`, each phase's own section of the docs, `GLOSSARY.md` and `MANUAL-CHECKS.md`.
**Note:** The rule alone gives 119; 99 also drops `use`-line-only pairs, which the list does not free. Reopens the reason for Q4.5 (or free `use` lines). ADR-0030 unaffected.

### C-028 · confirmed
**Claim:** After the proposed split the replay gives 80 pairs when imports and the small shared places are not counted.
**Needed by:** QA Q-draft, SPEC R-B2, decision 011.
**Evidence:** `python -B report.py` in `findings/replay`
```
pairs sharing an app file          today  after
(a) as is                             143    117
(b) no small places, no imports        99     80
```
**Note:** Assignment to new files is judged. SPEC R-B2 and decision 011 still say 71.

### C-029 · confirmed
**Claim:** The owner's Linux lint and test jobs go to the self-hosted label, and other people's go to GitHub's machines.
**Needed by:** decision 021, decision 025, SPEC R-C7, QA Q6.1.
**Evidence:** `.github/workflows/ci.yml:L37`
>       ) && (matrix.os == 'windows-latest' && 'kiln-windows' || 'kiln-linux') || matrix.os }}

### C-030 · confirmed
**Claim:** Stopping a CI runner on the build machine needs the owner's password.
**Needed by:** decision 021, SPEC R-C5.
**Evidence:** `docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L47`
> - **the build machine:** 4 check slots, 4 jobs each (3 at once tried, 4 not yet). All Kiln CI runners were left running; stop and start commands are in the agent brief, and stopping needs the user's password

### C-031 · confirmed
**Claim:** The PC and the build machine each hold their own four slots.
**Needed by:** decision 025, SPEC R-C3, QA Q5.3.
**Evidence:** `C:/Development/kiln/.claude/worktrees/remote-check.sh:L62`
>         for s in 1 2 3 4; do

`C:/Development/kiln/.claude/worktrees/handoff-44-64/cargo-slot.ps1:L4`
> $slots = 0..3 | ForEach-Object { New-Object System.Threading.Mutex($false, "Local\kiln-cargo-slot-$_") }

### C-032 · confirmed
**Claim:** The repo already has a script that checks one crate, with test filters.
**Needed by:** decision 024, SPEC R-E1.
**Evidence:** `.github/scripts/check.sh:L25-27`
> step fmt fmt --all --check
> step clippy clippy -p "$package" --all-targets -- -D warnings
> step nextest nextest run -p "$package" "$@"

### C-033 · confirmed
**Claim:** The script for the build machine can only build and lint the whole workspace.
**Needed by:** decision 024, SPEC R-E1.
**Evidence:** `C:/Development/kiln/.claude/worktrees/remote-check.sh:L84-85`
>             build) run cargo build --workspace ;;
>             clippy) run cargo clippy --workspace --all-targets -- -D warnings ;;

### C-034 · confirmed
**Claim:** The rules already say that the full set runs once per merge batch.
**Needed by:** decision 024, SPEC R-E2.
**Evidence:** `docs/phases/README.md:L98`
> - The builder gives the reviewer the check command and its result. The full set runs once per merge batch.

### C-035 · confirmed
**Claim:** The rules forbid a cargo run on the PC while CI runs there.
**Needed by:** decision 025, SPEC R-C3, R-C7.
**Evidence:** `docs/phases/README.md:L100`
> - While CI runs on the self-hosted runners, the same PC starts no other cargo run.

### C-036 · confirmed
**Claim:** The last plan was committed at 02:20 and its run started at 10:02.
**Needed by:** QA Q6.3.
**Evidence:** `git log --format='%h %ad %s' --date=format:'%H:%M' 342b679..3696dbc`
```
41ccd4f 02:20 docs(plan): plan cards, bars, panels, Ghosts and speed in 47 sub-plans [skip ci]
db467ec 10:02 docs(plan): start the cards and bars run [skip ci]
```
**Note:** That the plan waited for a go is judged.

### C-037 · confirmed
**Claim:** Of 143 pairs, registration with the rule and the split leaves 72, against 80 for the rule and the split.
**Needed by:** decision 023, QA Q5.1.
**Evidence:** `python registration.py` in `findings/replay`
```
COUNTED as is 143, split 117, rule 99, rule+split 80
registration + split                             96/105   77/85   72/80
```

### C-038 · confirmed
**Claim:** Checks took 61% of 2,259 agent minutes in the last run.
**Needed by:** decision 024.
**Evidence:** `python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
```
agents 177 {'builder': 96, 'reviewer': 53, 'fixer': 24, 'runner': 4} excluded roles {'finder': 14, 'general-purpose': 14, 'designer': 1, 'researcher': 3}
total agent-minutes 2259.0
```
**Note:** The share is 770 + 617 of 2,259 minutes in `findings/14-transcript-times.md`.

### C-039 · confirmed
**Claim:** The first move must also change the dependency test, which allows `app` no Kiln crate but `kiln-core`.
**Needed by:** decision 022, SPEC R-A3.
**Evidence:** `crates/core/tests/deps.rs:L116-117`
>         assert!(
>             kiln.iter().all(|n| n == "kiln-core"),

### C-040 · confirmed
**Claim:** GitHub's only rules for `main` are no deletion, no force push and a pull request with one approval; no CI result is required, and admins may always bypass.
**Needed by:** QA Q7.1, SPEC R-E2.
**Evidence:** `rtk gh api repos/arenalkyle/kiln/rulesets/30285635 --jq '{b:.bypass_actors,c:.current_user_can_bypass,t:[.rules[].type]}'`
```
{"b":[{"actor_id":5,"actor_type":"RepositoryRole","bypass_mode":"always"}],"c":"always","t":["deletion","non_fast_forward","pull_request"]}
```

### C-041 · confirmed
**Claim:** Pull requests 20 and 22 were merged by their author without the required approval, so by the bypass.
**Needed by:** QA Q7.1.
**Evidence:** `rtk gh pr view 22 --repo arenalkyle/kiln --json author,mergedBy,reviewDecision,reviews --jq '{a:.author.login,m:.mergedBy.login,d:.reviewDecision,r:(.reviews|length)}'` and the same for 20
```
{"a":"arenalkyle","d":"REVIEW_REQUIRED","m":"arenalkyle","r":0}
{"a":"arenalkyle","d":"REVIEW_REQUIRED","m":"arenalkyle","r":0}
```
**Note:** The bypass is inferred; GitHub does not let authors approve their own pull request.

### C-042 · confirmed
**Claim:** On an unchanged commit, 13 of 496 step runs repeated a passed one, 5.6 minutes in all.
**Needed by:** decision 031.
**Evidence:** `python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
step-runs with known sha 496 step minutes 424.0 | step-runs with unknown sha 36
1 after PASS: n=13 step_min=5.6
```
**Note:** A lower bound: 254 repeated calls were local, with no known commit.

### C-043 · confirmed
**Claim:** A crate checked alone builds `serde_json` without `preserve_order`, unlike the whole workspace.
**Needed by:** decision 027, SPEC R-E6.
**Evidence:** `cargo tree --locked --offline <-p NAME or --workspace> -e normal,build,dev --prefix none -f "{p} [{f}]"` on Windows, compared by package
```
core packages with fewer features than in --workspace: 28 of 144
    serde_json v1.0.157 + alloc,indexmap,preserve_order,raw_value
```

### C-044 · confirmed
**Claim:** GitHub lists each of Kiln's runners with whether it is busy, readable with the login on the PC.
**Needed by:** decision 034, SPEC R-C5.
**Evidence:** `rtk gh api repos/arenalkyle/kiln/actions/runners --jq '.runners[]|"\(.name) \(.os) \(.status) busy=\(.busy)"'`
```
kiln-win-1 Windows online busy=false
The build machine-1 Linux online busy=false
```
**Note:** Eight runners, all idle at the time; a busy one was not seen.

### C-045 · confirmed
**Claim:** Windows smoke cannot run on the PC's runners as they are, because a service has no desktop.
**Needed by:** QA Q9.1, SPEC R-C7.
**Evidence:** `docs/CI.md:L14`
> Windows smoke cannot run on a self-hosted runner: a Windows service has no desktop, so GPUI starts headless and opens no window.

### C-046 · confirmed
**Claim:** cargo-nextest 0.9.154 has `--no-tests=pass` and `--stress-count` for `run`, and a `list` command.
**Needed by:** SP-04, SP-13, SP-21
**Evidence:** `rtk proxy cargo nextest --version`
```text
cargo-nextest 0.9.154 (9849ad241 2026-12-14)
```
**Evidence:** `rtk proxy cargo nextest run --help`
```text
      --no-tests <ACTION>
          - pass: Silently exit with code 0
      --stress-count <COUNT>
```
**Evidence:** `rtk proxy cargo nextest --help`
```text
  list         List tests in workspace
  run          Build and run tests [alias: r]
```
**Note:** The flag is `--no-tests <ACTION>` and `pass` is one of its values, so `--no-tests=pass` is the same setting in the `=` form.

### C-047 · confirmed
**Claim:** `gh api` fills in `{owner}` and `{repo}` from the current checkout, and `repos/{owner}/{repo}/actions/runners` returns a `busy` field per runner.
**Needed by:** SP-07
**Evidence:** `rtk gh api repos/{owner}/{repo}/actions/runners --jq '.runners[] | select(.name | startswith("kiln-win-")) | "\(.name) busy=\(.busy)"'` (run inside the checkout)
```text
kiln-win-1 busy=false
kiln-win-2 busy=false
kiln-win-3 busy=false
```
**Note:** The literal `{owner}/{repo}` placeholders were sent from inside the checkout and the call returned the repository's runners, so `gh` resolved them there. The call was not repeated outside the checkout. Each runner printed a `busy` value, so the field exists.

### C-048 · confirmed
**Claim:** GitHub's id for the Actions app is 15368.
**Needed by:** SP-11
**Evidence:** `rtk gh api apps/github-actions --jq .id`
```text
15368
```
**Evidence:** `rtk gh api repos/{owner}/{repo}/rulesets --jq '.[] | {id, name, target, enforcement}'`
```text
{"enforcement":"active","id":30285635,"name":"main needs a PR","target":"branch"}
```
**Evidence:** `rtk gh api repos/{owner}/{repo}/rulesets/30285635 --jq '[.rules[] | .type]'`
```text
["deletion","non_fast_forward","pull_request"]
```
**Evidence:** `rtk gh api repos/{owner}/{repo}/branches/main/protection/required_status_checks --jq '{contexts, checks}'`
```text
{"message":"Branch not protected","documentation_url":"https://docs.github.com/rest/branches/branch-protection#get-status-checks-protection","status":"404"}
```

### C-049 · confirmed
**Claim:** No file under `crates/` reads a document in `docs/`, a root `*.md` or `LICENSE` of this repo by a relative path.
**Needed by:** 040, SP-04
**Evidence:** `rtk git -C C:/Development/kiln/.claude/worktrees/lane-e grep -n -E "docs/|LICENSE|\.\./[A-Za-z]|CARGO_MANIFEST_DIR|include_(str|bytes)!" -- crates/`
```text
crates/app/build.rs:6:    println!("cargo:rerun-if-changed=../../assets/icons/kiln.rc");
crates/app/src/image_view.rs:816:        let docs = root.join("docs");
crates/app/src/e2e/shots.rs:168:    write(&dir.join("README.md"), README);
```
**Evidence:** `crates/app/src/image_view.rs:L815-816`
> let root = dir.path().join("repo");
> let docs = root.join("docs");

**Evidence:** `crates/app/src/e2e/shots.rs:L168`
> write(&dir.join("README.md"), README);

**Evidence:** `crates/core/src/workdoc.rs:L372`
> assert!(ws.root().join("docs/spec.md").is_file());

**Note:** The `docs/` hits are doc comments (for example in `crates/app/src/motion.rs`, which names `docs/UI.md` in its header comment) and test fixtures under a temporary root. `build.rs` reads `assets/`, not `docs/`. The `README.md` hit is a fixture write into a scenario directory, not a read of this repo's file. The `workdoc.rs` line checks a file in the test workspace (`ws.root()`), not a repo file. No runtime read of a repo doc, root `*.md` or `LICENSE` was found.

### C-050 · confirmed
**Claim:** Git Bash on the PC has `nice` and `timeout`, and no `flock`.
**Needed by:** SP-05, SP-07
**Evidence:** `command -v nice; command -v timeout; command -v flock; echo "flock_exit=$?"`
```text
/usr/bin/nice
/usr/bin/timeout
flock_exit=1
```
**Note:** `flock_exit=1` is the exit code of `command -v flock`, which printed nothing. The shell was Git Bash (`/usr/bin` paths).

### C-051 · confirmed
**Claim:** `ci.yml` has a `workflow_dispatch` trigger, and its macOS test shards are left out only when `github.event.pull_request.draft` is true.
**Needed by:** 044, SP-31
**Evidence:** `.github/workflows/ci.yml:L12`
>   workflow_dispatch:

**Evidence:** `.github/workflows/ci.yml:L141-142`
>         include: >-
>           ${{ fromJSON(github.event.pull_request.draft && '[]' || '[

**Evidence:** `.github/workflows/ci.yml:L139-140`
> # the 5 macOS jobs GitHub runs at once. A draft pull request leaves them out; on a push or a
> # manual run there is no `pull_request`, so they run.

**Note:** The shard list is empty only when `pull_request.draft` is true. On a push or manual run `github.event.pull_request` is absent, so the shards run, as the comment at L139-140 says.

### C-052 · confirmed
**Claim:** The replay rule without small places and imports gives 99 pairs on the present files and 80 with the planned table.
**Needed by:** SP-15, SP-30
**Evidence:** `python3 report.py` (run inside `findings/replay`; `python -I` failed with `ModuleNotFoundError: No module named 'split'`, so it was run without `-I`)
```text
pairs sharing an app file          today  after
(b) no small places, no imports        99     80
```
**Note:** The "after" column is the `split=1` run (`replay.py`, `for split in (0,1):`). That the `split=1` setting is the planned table was not compared against the planned table itself, so that identification is unverified here.

### C-053 · confirmed
**Claim:** `crates/app` is a binary crate without a library target.
**Needed by:** SP-13, SP-14
**Evidence:** `crates/app/Cargo.toml:L11-13`
> [[bin]]
> name = "kiln-desktop"
> path = "src/main.rs"

**Evidence:** `rtk grep -n -E "^\[lib\]|^\[\[bin\]\]|^\[package\]" crates/app/Cargo.toml`
```text
1:[package]
11:[[bin]]
```
**Evidence:** `rtk git -C C:/Development/kiln/.claude/worktrees/lane-e ls-files crates/app | rtk grep -E "lib\.rs|main\.rs"`
```text
crates/app/src/main.rs
```
**Note:** There is no `[lib]` table, no `src/lib.rs` under `crates/app`, and the only `[[bin]]` is `kiln-desktop` at `src/main.rs`.
