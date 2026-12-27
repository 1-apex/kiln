# 009: The phone code stays in `app`
**Status:** decided
**Decision:** All phone modules stay in `app`. The first batch is eleven modules: the nine in ADR-0026, `result_view` and `wide_view`.
**Why:** The owner chose 4a: "(we can move the rest later)". Moving three modules would split the phone code across two crates.
**Rejected:** moving `push`, `pair` and `tailscale`; untangling the whole phone server now.
**Affects:** SPEC.md R-A2; ADR-0030.
