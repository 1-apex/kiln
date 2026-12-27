# 007: The places every feature adds to stay, but small
**Status:** decided
**Decision:** Split each file by feature. The main struct, `new`, `render` and dispatch functions stay as small shared places. Parallel work may add lines there and in imports, merged by hand.
**Why:** The owner chose 2a: "(b can maybe be done later? seems like a good route to go)". 73 of the 143 pairs met inside the same item.
Without imports the rule alone leaves 119 pairs, not 99 (C-027), so the General added them.
**Rejected:** features that register themselves, kept as later work; moving code only.
**Affects:** SPEC.md R-B3, R-B4; the "Free for all" list in `docs/phases/README.md`.
