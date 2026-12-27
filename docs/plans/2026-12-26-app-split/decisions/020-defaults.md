# 020: Defaults for what the spec left undefined
**Status:** decided
**Decision:** Defaults set by the General, not by the owner:
- Timing: a one-line change in `cards_model`, not in its tests; warm build; nextest for its tests only; same idle machine; median of five; recorded in `docs/CI-SPEED.md`.
- The table in `findings/07-file-split.md` is what the splits follow. Old files re-export moved items. Deviations are noted in the sub-plan.
- Line limit: 800 lines without tests for the eight files and their children. A file still over it gets its size after the split as its own limit, which may only fall.
- Added lines in shared places are one self-contained call or field. Where order matters (ticker widths, early returns in `handle`), one writer stays the rule. Tests run after each merge.
- "Unchanged tests" means bodies, assertions and baseline images. Paths and imports may change. Test names are compared per OS for each move or split commit.
- `local/card-minors`: land its fixes and finish the one that was stopped.
**Why:** The early spec breaker found these gaps; none changes what a user sees.
**Rejected:** leaving them to each builder.
**Affects:** SPEC.md R-A1, R-A4, R-A5, R-B1, R-B4, R-B6, R-B7, R-B8.
