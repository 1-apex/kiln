# 045: The build writes the local settings file once

**Status:** decided
**Decided by:** delegated (planner)

**Decision:** SP-06 creates `~/.config/kiln-dev/check.env` on the PC when it is missing: the build machine, four slots each, the runners of each machine, and the tool paths the old wrapper sets. It never overwrites one. SP-29 later changes only the slot number. The file is outside the repo and holds no secret.

**Why:** Every sub-plan after SP-06 needs it, and the owner is not there to write it. The values are those of the scripts in use today.

**Rejected:** stopping the run until the owner writes it by hand.

**Affects:** SPEC.md R-C6 and Lifecycles; SP-05, SP-06, SP-29.
