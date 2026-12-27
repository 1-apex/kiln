---
id: SP-01
title: Rule for the shared places
kind: docs
repo: kiln
model: haiku
depends_on: []
risk: none
status: done
---
## Goal
`docs/phases/README.md` lets parallel branches each add a self-contained line to the shared places of the eight busiest files, and says that pull request branches do not use `[skip ci]`.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirement R-B4 only.
- `docs/phases/README.md`, section "## Rules for all of them" only.

## Files
- Modify: `docs/phases/README.md:L75`
> - "Files" is what the parallel steps rest on. A builder that needs another source file says so before touching it. Free for all: one-line `mod` additions, icons in `crates/app/src/assets.rs`, one-line registrations in `crates/cli/src/main.rs`, each phase's own section of the docs, `GLOSSARY.md` and `MANUAL-CHECKS.md`.

## Interfaces
None.

## Tests
Checks (no code):
- "Free for all" (R-B4): the list keeps every entry it has today and adds, for the struct, `new`, `render` and dispatch functions of these eight files, one self-contained call or field per change, and import lines. The files: `crates/app/src/app.rs`, `settings_view.rs`, `terminal_area.rs`, `cards_panel.rs`, `ticker.rs`, `sidebar.rs`, `cards_model.rs`, `phone/api.rs`.
- The rule says that two branches that did so are merged by hand and that tests run after each merge.
- The two exceptions, where order matters, keep one writer: the widths in `render` of `ticker.rs`, and the early returns of `handle` in `cards_panel.rs`.
- One line in the same section: `[skip ci]` is not used on pull request branches.

## Steps
- [ ] Extend the "Free for all" sentence quoted in Files with the first three checks above. A nested list under the bullet is fine.
- [ ] Add the `[skip ci]` line as its own bullet after it.
- [ ] `rtk git diff --stat` shows only `docs/phases/README.md`; `rtk grep -n "skip ci\|one writer\|Free for all" docs/phases/README.md` finds all three.
- [ ] Commit locally: `docs: allow one-line changes in the shared places`. No push.

## Gate
Standard.

## Report
Standard.

## Out of scope
Every other line of the README, including the CI-run and cargo-count rules (later sub-plans change them), and `STATUS.md`.

## Stop and report when
Standard.
