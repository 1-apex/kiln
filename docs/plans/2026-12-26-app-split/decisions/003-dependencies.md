# 003: "Core only" means the only Kiln crate
**Status:** decided
**Decision:** `kiln-app-model` depends on `kiln-core` and no other Kiln crate. Third-party libraries are allowed; `gpui`, `wry` and `tao` are not. This clarifies ADR-0026.
**Why:** The owner chose 4a. The Ghosts model needs `serde_json` and `console` needs `windows-sys`.
**Rejected:** the literal reading, which leaves two listed modules in `app`.
**Affects:** ADR-0026 Decision, the dependency-direction test.
