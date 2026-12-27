# SP-04 notes

- `check.sh` hands `<workspace|none|crate,...> <steps> [-- args]` to `steps.sh`; `--on` is parsed and dropped (SP-06).
- Source `documents.sh` for `document_kind` (SP-10); keep the `READ_BY_CRATES='` start of line, the tests rely on it.
- `document_kind` prints one `crate <folder>` line per listed line for the path (one `<path> <folder>` line per crate); compare its output with `document`, not with one `crate` line.
- The shape test fails a crate that reads a document unless it is listed for it or depends (transitively) on a listed crate.
- `--workspace` together with `-p` checks the workspace.
- `smoke` fails outside Linux; a failed smoke build shows only in `target/check/smoke.log`.
- The `script tests` CI step is unproven until the first push (SP-07).
