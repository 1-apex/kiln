# 058: SP-29 shrinks: local limit stays 4; trials dropped; close once the timeouts are explained

**Status:** decided
**Decided by:** user, 2026-12-26, "do all propoesd fixes. i removed adminf rom bypass list"

**Decision:** the limit of local runs stays 4. The trials of phase 29 are dropped. The phase closes once it is known why the two tests time out: `many_threads_can_create_and_use_a_new_index_at_once` and `an_ended_session_is_not_named_by_a_number_given_out_again`.

**Why:** The user's words above. Decision 056 makes the full local test run unnecessary, so the trial rounds of the higher limit are not needed.

**Affects:** `sub-plans/SP-29-higher-limit.md`; `STATUS.md` (waiting on the user).
