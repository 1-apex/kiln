---
id: SP-10
title: One CI result
kind: code
repo: kiln
model: sonnet
depends_on: [SP-07]
risk: parsing
status: done
---
## Goal
The `ci` workflow always ends in one job named `ci result` that is green only when every needed job passed or was rightly skipped, with the lockfile as committed and a time limit on every job.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, R-E7.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/decisions/030-main-needs-green-ci.md` and `036-final-defaults.md`.
- `.github/workflows/ci.yml`: the `on:` block, the `lint` job's header and checkout, each job's header, each `cargo` line, `smoke-windows`.
- `.github/scripts/tests/run.sh` and one test beside it (from SP-04): the pattern for tests.
- `docs/CI.md`, the sections "Where jobs run" and "Keeping other people off the machines".

## Files
- Create: `.github/scripts/docs-only.sh`
- Create: `.github/scripts/ci-result.sh`
- Modify: `.github/workflows/ci.yml`
- Modify: `docs/CI.md`
- Test: `.github/scripts/tests/ci-result.sh`
- Test: `.github/scripts/tests/docs-only.sh`

## Interfaces
- Consumes: `tests/run.sh [<test name>...]` from SP-04
- Consumes: `document_kind <path>` from SP-04
- Produces: `docs-only.sh <base commit>` prints `true` or `false`; exit non-zero when the base is not a commit.
- Produces: `ci-result.sh` reads `DRAFT`, `DOCS_ONLY` and `RESULTS`; exit 0 green, 1 red.
`docs-only.sh` has no rule of its own for documents. It sources `.github/scripts/documents.sh` (from SP-04) and asks `document_kind <path>`, which prints `document`, `other` or `crate <folder>`; only `document` counts. It lists `git diff --name-only --no-renames <base> HEAD` and prints `true` only if the list is not empty and every path is a `document`.

A documents-only change builds nothing in CI (R-E7); `PLAN.md`'s "the shape tests still run" means `check.sh` only. Add no step for such a change, script tests included.

`ci-result.sh` exits 0 only when `DRAFT` is `false` or empty (empty means not a draft) and either `DOCS_ONLY` is `false` and every entry of `RESULTS` is `success`, or `DOCS_ONLY` is `true`, `changes=success` and every other entry is `success` or `skipped`. Anything else, including an empty `DOCS_ONLY` or `RESULTS`, exits 1. It prints the entries that made it red.

`RESULTS` is `changes=<r> lint=<r> test=<r> test-windows=<r> smoke=<r> smoke-windows=<r>`, each `<r>` from `needs.<job>.result`.

## Tests
`.github/scripts/tests/ci-result.sh`, R-E7:

| Case | DRAFT | DOCS_ONLY | RESULTS | Exit |
|---|---|---|---|---|
| 1 | false | false | all success | 0 |
| 2 | false | false | one failure | 1 |
| 3 | false | false | one cancelled | 1 |
| 4 | false | false | one skipped | 1 |
| 5 | true | false | all success | 1 |
| 6 | false | true | changes success, rest skipped | 0 |
| 7 | false | true | one failure, rest skipped | 1 |
| 8 | false | empty | changes failure, rest skipped | 1 |
| 9 | true | true | changes success, rest skipped | 1 |
| 10 | empty | false | all success | 0 |

`.github/scripts/tests/docs-only.sh`, in a temporary git repo, one commit per case on top of a base:
- Case 1: `docs/a.md` prints `true`.
- Case 2: `README.md` prints `true`.
- Case 3: `docs/a.md` with `crates/cli/src/main.rs` prints `false`.
- Case 4: `crates/core/kit/skills/ghost/SKILL.md` prints `false`.
- Case 5: `docs/x.md`, listed in `READ_BY_CRATES` of `documents.sh`, prints `false`. Use the path as the list holds it; if the list cannot be set from the test, run copies of both scripts with that entry in the list.

Each case prints `ok <file> <case>` or `FAIL <file> <case>: <what>`.

## Steps
- [ ] Write both tests; see them fail because the scripts are missing. Then write the two scripts (bash, `set -u`, work in Git Bash and Linux).
- [ ] In `ci.yml`, remove `paths-ignore` under `pull_request` only. `push` keeps it.
- [ ] Add job `changes` (name `changes`) with output `docs_only`: checkout with the pinned action and settings the other jobs use (`clean` only on hosted runners, `persist-credentials: false`) plus `fetch-depth: 2`. Its step, `shell: bash`, on `pull_request` runs `v=$(bash .github/scripts/docs-only.sh HEAD^1)` and writes `docs_only=$v` to `$GITHUB_OUTPUT`; on push and by hand it writes `false`. A failing script must fail the step.
- [ ] Every other job gets `needs: changes` and `if: needs.changes.outputs.docs_only == 'false'`. `smoke-windows` gets `needs: [changes, test-windows]` and `if: ${{ !cancelled() && needs.changes.outputs.docs_only == 'false' }}`, so it still runs after a failed test.
- [ ] Add job `result`, name `ci result`, `if: always()`, `needs:` all six jobs, a checkout, then `ci-result.sh` with `DRAFT: ${{ github.event.pull_request.draft || false }}`, `DOCS_ONLY: ${{ needs.changes.outputs.docs_only }}` and `RESULTS`.
- [ ] Confirm that a run started by hand (`workflow_dispatch`) on a draft's head is complete: with no `pull_request` event, `DRAFT` is not true, `docs_only` is `false`, and all jobs run, the macOS test shards included. Only the `test` matrix may depend on the draft flag; if anything else in `ci.yml` leaves work out by event, stop and report.
- [ ] Both new jobs route as the Linux jobs do, so that other people's pull requests stay on GitHub's machines:

```
${{ (github.actor == github.repository_owner && github.triggering_actor == github.repository_owner
&& (github.event_name != 'pull_request' || (github.event.pull_request.head.repo.full_name == github.repository
&& github.event.pull_request.user.login == github.repository_owner))
) && 'kiln-linux' || 'ubuntu-latest' }}
```

- [ ] Add `timeout-minutes: 60` to all seven jobs and `--locked` to every `cargo` command but `fmt`.
- [ ] In `docs/CI.md`: rewrite the paragraph saying a documents-only change starts no run (a pull request now always runs; such a change builds nothing and `ci result` is green; a push to `main` of documents still starts nothing). Say that a document listed in `READ_BY_CRATES` (`documents.sh`) is not treated as a document: a change to it builds and tests as code does. Add that `ci result` is red on a draft's pull request run, that a run started by hand is a complete run of every job (a draft's head included), the 60 minute limit, the committed lockfile, and `changes` and `ci result` in the jobs table.
- [ ] Check: `grep -c 'timeout-minutes: 60' .github/workflows/ci.yml` prints `7`; `grep -nE 'cargo (clippy|nextest run|build|run|test)' .github/workflows/ci.yml | grep -v -- --locked` prints only comment lines or nothing.
- [ ] Last: `bash .github/scripts/tests/run.sh ci-result docs-only` prints only `ok` lines. Both run in CI through the `tests/run.sh` step SP-04 added to `lint`; leave that step in place.

## Gate
Standard.

## Report
Standard.

## Out of scope
`package.yml` and `spike.yml`; runner routing of the existing jobs; the matrix and the draft rule for macOS shards; the rules for `main` (SP-11); pushing or starting a run.

## Stop and report when
Standard. Also stop if `ci.yml` has jobs other than `lint`, `test`, `test-windows`, `smoke` and `smoke-windows`.
