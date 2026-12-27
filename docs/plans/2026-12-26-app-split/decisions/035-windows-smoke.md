# 035: The Windows smoke test stays on GitHub's machine for now
**Status:** decided
**Decision:** The Windows GUI smoke runs on GitHub's machine until the new machine is there. With pull requests from other people, it is one of two exceptions to "only for mac".
**Why:** The owner chose 1a. The PC's runners are services without a desktop (C-045), and it is the only way known to work.
**Rejected:** a virtual machine on the PC; no Windows smoke until then.
**Affects:** SPEC.md R-C7.
