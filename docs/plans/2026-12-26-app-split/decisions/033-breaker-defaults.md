# 033: Defaults from the spec breaker
**Status:** decided
**Decision:** Set by the General, not by the owner:
- The lane that splits a file also cuts its `new`, `render` and dispatch functions, keeping the order of calls and of widths.
- The replay counts a name it cannot place in its old file, and lists it. Over 80 fails.
- The slot limit rises by one at a time, with three green rounds each. The number lives in the local setting; `docs/phases/README.md` names the setting.
- With no build machine set, or when it cannot be reached, checks run on the PC with four slots. A run whose connection drops stops its cargo before its slot is freed.
- The extra moves of R-A6 come after the timing in step 3, once the files they touch are split. R-B8 and the replay come last.
- The line limit counts all children of the eight files, without `#[cfg(test)]` blocks and test files. A child already over it is held at its size.
- `local/card-minors`: finish what its last commit began. If unclear, land the rest and tell the owner.
- Both timings are taken on the PC, with no runner busy.
- macOS test names come from the CI logs, before the batch and after it.
**Why:** The early breaker found these gaps; none changes what a user sees.
**Rejected:** leaving them to each builder.
**Affects:** SPEC.md R-A1, R-A4, R-A6, R-B2, R-B3, R-B6, R-B8, R-C2, R-C3, R-C6; decision 026.
