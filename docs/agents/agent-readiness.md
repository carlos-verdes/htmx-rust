# Agent readiness

Last checked: 2026-12-01 at `1d9e4dd`, by the `agent-readiness` skill.

| Check | Status | Evidence |
| --- | --- | --- |
| `always-on-context` | n/a | no rule files |
| `adr-digest` | gap | 8 decision records, no index with a `Rule` column |
| `adr-superseded-standing` | ok |  |
| `adr-amended` | ok |  |
| `adr-proposed` | ok |  |
| `property-testing` | gap | none of proptest, quickcheck, bolero in any Cargo.toml |
| `linter` | ok | .githooks/pre-push:6: cargo clippy --workspace --all-targets -- -D warnings |
| `stops-the-process` | gap | demo/src/main.rs: not an error: panic, unwrap_used, expect_used, indexing_slicing, unreachable, todo, unimplemented, exit, disallowed_macros |
| `formatter` | ok | .githooks/pre-push:4: cargo fmt --all --check |
| `strict-compiler` | ok | unsafe_code forbidden in 2 of 2 packages; 0 unsafe blocks or items in the code |
| `local-gate` | ok | format: CI .githooks/pre-push:4: cargo fmt --all --check; hook .githooks/pre-push:4: cargo fmt --all --check |
| `architecture` | gap | no heading, digest row or file name states one |
| `ui` | ok | Cargo.toml: maud |
| `ui-accessibility` | gap | accessibility: no rule file or decision record (9 searched) says a word of it |
| `ui-design-system` | gap | components: no rule file or decision record (9 searched) says a word of it |
