# T011: Implement the service list

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T011 (build), phase 2 |
| Depends on | T010 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R1 |

**Create:** `crates/core/tests/catalog.rs`

**Modify:** `crates/core/src/catalog.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T011`):

1. `cargo test --locked -p ingle-core --test catalog` -> exit 0, output contains `test result: ok. 2 passed`
<!-- END GENERATED SCOPE -->

## Goal

The 58 built-in services can be listed and found by id.

## Context

`crates/core/catalog.json` exists. The interface reads the same file.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/catalog.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/catalog.rs` with exactly this content:

```rust
use ingle_core::catalog::{all, find};
use ingle_core::site::clean_url;
use std::collections::HashSet;

#[test]
fn every_service_is_complete() {
    assert_eq!(all().len(), 58);
    let mut ids = HashSet::new();
    for s in all() {
        assert!(ids.insert(&s.id), "double id {}", s.id);
        assert!(clean_url(&s.url).is_ok(), "{}", s.url);
        assert!(["Chat", "Mail and calendar", "Work", "More"].contains(&s.group.as_str()), "{}", s.group);
        assert!(["sage", "sky", "clay", "lilac", "sand", "stone"].contains(&s.tint.as_str()), "{}", s.tint);
        assert!(["start", "anywhere", "none"].contains(&s.badge.as_str()), "{}", s.badge);
    }
}

#[test]
fn finds_by_id() {
    assert_eq!(find("slack").unwrap().name, "Slack");
    assert_eq!(find("gmail").unwrap().badge, "anywhere");
    assert!(find("nope").is_none());
}
```

2. Then do these steps in `crates/core/src/catalog.rs`:

   1. Replace the content of `crates/core/src/catalog.rs`. Keep the first line ``//! The built-in list of services, read from `catalog.json`.`` Import `serde::Deserialize` and `std::sync::OnceLock`.
   2. Add this type exactly:

   ```rust
   #[derive(Debug, Clone, PartialEq, Deserialize)]
   #[serde(rename_all = "camelCase")]
   pub struct Service {
       pub id: String,
       pub name: String,
       pub url: String,
       pub group: String,
       pub tint: String,
       /// "start", "anywhere" or "none": where the title shows a count.
       pub badge: String,
       /// Starts of `host + path` that mean "signed out".
       pub sign_in: Vec<String>,
   }
   ```

   3. Write `pub fn all() -> &'static [Service]`: a `static LIST: OnceLock<Vec<Service>>` inside the function, filled once with `serde_json::from_str(include_str!("../catalog.json")).expect("catalog.json is valid")`.
   4. Write `pub fn find(id: &str) -> Option<&'static Service>`: the service with exactly this id.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: every service is complete. (test: "every_service_is_complete")
- THE SYSTEM SHALL hold this rule: finds by id. (test: "finds_by_id")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T011`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T011`

The last line must be `GATE PASS T011`. If it is `GATE FAIL T011 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T011 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T011`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T011: Implement the service list
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
