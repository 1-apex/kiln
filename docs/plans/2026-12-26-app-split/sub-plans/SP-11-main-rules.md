---
id: SP-11
title: Rules for `main`
kind: config
repo: kiln
model: sonnet
depends_on: [SP-10]
risk: security
status: done
---
Decision 057 (`decisions/057-no-bypass-not-up-to-date.md`): no bypass; the two rule JSON files and their SP-11 tests are dropped.
## Goal
The new rules for `main` are a tracked file the owner can apply and undo with written commands, and the project files say that only the owner switches them off.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, R-E5 and R-E8.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/decisions/030-main-needs-green-ci.md`, `036-final-defaults.md`, `037-no-admin-exception.md`.
- `CLAUDE.md`, section "Workflow".
- `docs/CI.md`, the section headings and "Where jobs run".

## Files
- Create: `.github/main-rules.before.json`
- Create: `.github/main-rules.json`
- Modify: `CLAUDE.md`
- Modify: `docs/CI.md`

## Interfaces
- Produces: `.github/main-rules.json`, the request body for `PUT repos/{owner}/{repo}/rulesets/30285635`.
- Produces: `.github/main-rules.before.json`, the present rules in the same form, the request body that restores them.

The required check is the job SP-10 added to `.github/workflows/ci.yml` under the name `ci result`.

Only three things change: the approval count to 0, the new `required_status_checks` rule, and an empty `bypass_actors`. Every other present setting is carried over, including `require_extra_approval_for_unattributed_changes: true`: GitHub's documentation (page `available-rules-for-rulesets`) says "This setting has no effect if the ruleset requires zero approvals."

Risk: with no bypass, the last batch's pull request can be merged only if it contains the newest `main` and shows a green `ci result`.

The content of `main-rules.json`, by field:

| Field | Value |
|---|---|
| `name`, `target`, `enforcement`, `conditions` | as today (`main needs a PR`, `branch`, `active`, include `~DEFAULT_BRANCH`, exclude none) |
| rules `deletion`, `non_fast_forward` | as today |
| rule `pull_request` | today's parameters with `required_approving_review_count: 0` |
| rule `required_status_checks` | `strict_required_status_checks_policy: true`, `do_not_enforce_on_create: false`, `required_status_checks: [{"context": "ci result", "integration_id": 15368}]` |
| `bypass_actors` | `[]` |

## Tests
- Valid JSON: `python3 -m json.tool` exits 0 on each of the two files.
- `main-rules.before.json` equals a read-only GET of today's rules in all six of its fields.
- `main-rules.json` against `main-rules.before.json`: `name`, `target`, `enforcement`, `conditions`, the two plain rules and every `pull_request` parameter but the approval count are equal; the count goes from 1 to 0; `required_status_checks` is the only new rule; `bypass_actors` goes from one admin role to `[]` (R-E5).
- Review: `CLAUDE.md` has the line of R-E8.

## Steps
- [ ] First, save today's rules, read only: `gh api 'repos/{owner}/{repo}/rulesets/30285635'`. Write `.github/main-rules.before.json` from the answer with only the fields a `PUT` accepts: `name`, `target`, `enforcement`, `conditions`, `rules`, `bypass_actors`, each value unchanged. UTF-8 without BOM. Send no `PUT`, `POST`, `PATCH` or `DELETE` to GitHub, not even as a test.
- [ ] Write `.github/main-rules.json` as a copy of it with the three changes. Run the tests.
- [ ] Add one bullet under "Workflow" in `CLAUDE.md`: agents never switch off, change or work around the rules for `main`; only the owner does, when the runners are down.
- [ ] Add a section "Rules for `main`" to `docs/CI.md`. It says what the rules ask (a pull request, a green `ci result` on a commit that contains the newest `main`, no approval, nobody may bypass), names the two files, states the risk above, and holds the owner's command file below, in order, as PowerShell. For when the runners are down: the owner sets the ruleset's enforcement to Disabled in GitHub (Settings, Rules, Rulesets), merges, and sends the rules again. Agents do none of this.
- [ ] Copy the command file to `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-11-notes.md`.
- [ ] Last: the sub-plan's tests pass and the files are committed. Report the order at the end.

Order at the end, to be written into the notes file and your report: (1) all sub-plans are merged into the run branch; (2) every job but `ci result` is green, which is red on a draft; (3) the run marks the last batch's pull request ready (`CLAUDE.md` allows it; steps 2 to 4 are per batch pull request, decision 050); (4) it waits for a green `ci result` on the run that this starts; (5) it tells the owner; (6) the owner sends the rules, reads them back, then merges. No agent sends the rules.

The main checkout stays on another branch, so the owner runs the commands in the run's worktree, `C:/Development/kiln/.claude/worktrees/run-app-split`. In `docs/CI.md` and the notes file write it only as `<the run's worktree>`; the real path goes only in your report. Leave `.github/main-rules.before.json` in place until the owner no longer needs the restore.

The owner's command file, in PowerShell, one block per step (start with `cd '<the run's worktree>'`; `$same` is used by steps 1 and 3):

```
$same = "import json,sys; f=lambda p:(lambda d:[d[k] for k in ('name','target','enforcement','conditions','bypass_actors')]+[sorted(d['rules'],key=lambda r:r['type'])])(json.load(open(p,encoding='utf-8-sig'))); sys.exit(0 if f(sys.argv[1])==f(sys.argv[2]) else 'DIFFERENT')"
```

1. Save again and compare with the saved file. On `DIFFERENT`, stop: the rules changed since.

```
gh api 'repos/{owner}/{repo}/rulesets/30285635' | Out-File -Encoding utf8 $env:TEMP\main-rules.now.json
python -c $same $env:TEMP\main-rules.now.json .github/main-rules.before.json
```

2. Send.

```
gh api --method PUT 'repos/{owner}/{repo}/rulesets/30285635' --input .github/main-rules.json
```

3. Read back and compare the whole ruleset with the file. No output means equal.

```
gh api 'repos/{owner}/{repo}/rulesets/30285635' | Out-File -Encoding utf8 $env:TEMP\main-rules.now.json
python -c $same $env:TEMP\main-rules.now.json .github/main-rules.json
```

4. Restore, only if needed.

```
gh api --method PUT 'repos/{owner}/{repo}/rulesets/30285635' --input .github/main-rules.before.json
```

Then the owner checks that a pull request with a red or missing `ci result` cannot be merged, and merges the plan's remaining pull requests.

## Gate
Standard.

## Report
Standard. Add that no rule was sent, the order at the end, the worktree path, and that the owner is left to run the command file in `docs/CI.md`, then merge.

## Out of scope
Applying the rules; any other GitHub setting; runner setup; `ci.yml`.

## Stop and report when
Standard. Also stop if the rules read today differ from the table's "as today" values, or have a rule or bypass actor the table does not account for.
