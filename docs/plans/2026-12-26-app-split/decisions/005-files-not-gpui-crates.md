# 005: Move the models and split the shared files; no gpui-side crates now
**Status:** decided
**Decided by:** delegated (General, between 1a and 1d)
**Decision:** The plan has two parts: the ADR-0026 move, and splitting the busiest shared files. It does not design gpui-side crates. The new files follow the crate lines in `findings/04-gpui-crates.md` (ui, terminal, content, cards, settings), so a later crate split has less to cut.
**Why:** The owner wants more parallel work: "we want more parallel work because that allows us to iterate far quicker." Work queued on shared files. A crate boundary does not remove a shared file, and splitting a file does. Gpui-side crates would let 52 more of 679 tests run without `app`, leave 40,282 lines in `app`, and cost a judged 7 to 9 further sub-plans, mostly in series.
**Rejected:** 1d, because its extra cost does not buy parallel work; 1b and 1c, ruled out by the owner.
**Reconsider when:** the gate in 001 passes and check time, not file ownership, is what holds work back. Start with `ui` and `terminal`: 4,114 lines and no cuts.
**Affects:** SPEC.md Goal, all sub-plans.
