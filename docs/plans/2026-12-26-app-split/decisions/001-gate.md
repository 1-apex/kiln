# 001: The gate is the time from a model edit to its test result
**Status:** decided
**Decision:** Time a model edit to its test result before and after the first batch. More modules move only if that time at least halves. This replaces the 10 s app-rebuild gate and amends ADR-0026.
**Why:** The owner chose 2a. The move can shorten this loop; `app` still recompiles after a model edit.
**Rejected:** the 10 s gate as written; no gate.
**Affects:** ADR-0026 Consequences, `docs/CI-SPEED.md` phase 67.
