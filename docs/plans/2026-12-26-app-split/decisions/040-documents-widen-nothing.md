# 040: Documents widen nothing in the narrowed check

**Status:** decided
**Decided by:** delegated (main session)

**Decision:** A change to `docs/`, a root `*.md` or `LICENSE` adds no crate to a narrowed check. A document that a crate reads counts as part of that crate, in the check script and in CI. One list holds these, and a test fails when a crate reads one that is not listed. None is read today. The full set per merge batch stays.

**Why:** Most sub-plans edit a document; read literally, 027 would make each of them check the whole workspace.

**Rejected:** the literal reading of 027.

**Affects:** SPEC.md R-E1, R-E7; narrows 027; SP-04, SP-10.
