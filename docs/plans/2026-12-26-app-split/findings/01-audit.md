# Audit of ADR-0026 and phase 67

- The stated goal is more parallel work, but the decision names no way it adds any; the last run was held back by view files that ADR-0026 leaves in `app` (C-001).
- The gate asks for 10 s off a rebuild recorded at 12.5 s in total (C-003, C-005).
- The gate builds the app, which still recompiles after a model edit, because `app` uses the new crate (C-005).
- "`core` only" does not hold for a listed module (C-006).
- The module list is incomplete (C-007).

## Unverified

The docs do not say which file was touched for the 15.4 s and 12.5 s figures. Nobody has timed one model's tests, before or after a move.
