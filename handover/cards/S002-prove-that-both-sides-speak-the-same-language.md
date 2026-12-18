# S002: Prove that both sides speak the same language

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | S002 (seam), phase 5 |
| Depends on | T045 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Seam | S002: host -> shell (contract-test): act, snapshot |
| Requirements | R16 |

**Create:** `crates/core/tests/contract.rs`, `tests/contract.test.ts`

**Modify:** none

**Read only:** `contracts/fixtures/actions.json`, `contracts/fixtures/snapshot.json`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card S002`):

1. `cargo test --locked -p ingle-core --test contract` -> exit 0, output contains `test result: ok. 2 passed`
2. `pnpm exec vitest run tests/contract.test.ts` -> exit 0, output contains `2 passed (2)`
<!-- END GENERATED SCOPE -->

## Goal

Rust and the interface read the same sample messages from `contracts/fixtures`.

## Context

Seam host → shell. If a name differs on one side, this test finds it.

## Contracts (do not modify)

`Action` and `Snapshot` in `crates/core/src/contracts/ipc.rs` and `src/contracts/ipc.ts`.

## Touch list

No existing file changes. Two new test files, one per side. The join is the command `act` and the event `snapshot`. The sample messages are the JSON path `contracts/fixtures/actions.json` and `contracts/fixtures/snapshot.json`.

## Steps

1. Create `crates/core/tests/contract.rs` with exactly this content:

```rust
//! Both sides of the app read the same sample messages.
use ingle_core::contracts::ipc::{Action, Snapshot};
use serde_json::Value;
use std::collections::HashSet;

#[test]
fn every_action_is_understood() {
    let raw: Vec<Value> = serde_json::from_str(include_str!("../../../contracts/fixtures/actions.json")).unwrap();
    let mut kinds = HashSet::new();
    for value in &raw {
        let action: Action = serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("{value}: {e}"));
        kinds.insert(std::mem::discriminant(&action));
    }
    assert_eq!((raw.len(), kinds.len()), (35, 35));
}

#[test]
fn the_snapshot_survives_a_round_trip() {
    let raw: Value = serde_json::from_str(include_str!("../../../contracts/fixtures/snapshot.json")).unwrap();
    let snapshot: Snapshot = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(serde_json::to_value(snapshot).unwrap(), raw);
}
```

2. Create `tests/contract.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import actions from "../contracts/fixtures/actions.json";
import type { Action } from "../src/contracts/ipc";
import { act } from "../src/lib/api";
import { sample, sent } from "./rig";

test("every action Rust understands passes through unchanged", async () => {
  for (const action of actions as unknown as Action[]) await act(action);
  expect(sent).toEqual(actions);
  expect(new Set(actions.map((a) => a.type)).size).toBe(35);
});

test("the sample has every state a row can show", () => {
  const kinds = sample().workspaces.flatMap((w) => w.apps).map((a) => a.status.kind);
  expect(new Set(kinds)).toEqual(new Set(["live", "count", "dot", "quiet", "asleep", "signIn", "stopped"]));
});
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: every action is understood. (test: "every_action_is_understood")
- THE SYSTEM SHALL hold this rule: the snapshot survives a round trip. (test: "the_snapshot_survives_a_round_trip")
- THE SYSTEM SHALL hold this rule: every action Rust understands passes through unchanged. (test: "every action Rust understands passes through unchanged")
- THE SYSTEM SHALL hold this rule: the sample has every state a row can show. (test: "the sample has every state a row can show")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check S002`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card S002`

The last line must be `GATE PASS S002`. If it is `GATE FAIL S002 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL S002 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the samples. If a test fails, the contract is wrong: write a BLOCKED entry.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS S002`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### S002: Prove that both sides speak the same language
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
