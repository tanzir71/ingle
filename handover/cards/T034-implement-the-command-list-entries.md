# T034: Implement the command list entries

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T034 (build), phase 5 |
| Depends on | T033 |
| Effort | max |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R11 |

**Create:** `src/lib/entries.ts`, `tests/entries.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T034`):

1. `pnpm exec vitest run tests/entries.test.ts` -> exit 0, output contains `5 passed (5)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

Typing a few letters finds apps, workspaces, saved pages and addresses.

## Context

Uses T032 and T033. The top bar shows the result in T038.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/entries.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import { entries, score } from "../src/lib/entries";
import { sample } from "./rig";

const labels = (q: string) => entries(sample(), q).map((e) => e.label);

test("scores the start of the name above the start of a word above the rest", () => {
  expect([score("Night market", "ni"), score("Night market", "ma"), score("Night market", "ark"), score("x", "y")]).toEqual([3, 2, 1, 0]);
});

test("mixes apps, workspaces and saved pages", () => {
  expect(labels("n")).toEqual(["Notion", "Night market", "Notes from supplier call", "Linear", "Calendar", "Personal"]);
  expect(labels("per")).toEqual(["Personal"]);
});

test("says where each result lives and what it is doing", () => {
  const [slack] = entries(sample(), "slack");
  expect(slack).toMatchObject({ detail: "App in Work", right: "4", service: "slack", action: { type: "selectApp", id: "a2" } });
  expect(entries(sample(), "notion")[0].right).toBe("quiet");
  expect(entries(sample(), "person")[0].detail).toBe("Workspace with 1 app");
  expect(entries(sample(), "returns")[0].action).toEqual({ type: "openSaved", id: "s1" });
});

test("an address comes first, but only with an open app", () => {
  expect(entries(sample(), "a.com")[0].action).toEqual({ type: "go", url: "a.com" });
  expect(entries(sample({ active: null }), "a.com")).toEqual([]);
});

test("nothing typed shows the first six", () => {
  expect(entries(sample(), "")).toHaveLength(6);
});
```

2. Then do these steps:

   1. Create `src/lib/entries.ts`. Import the types `Action` and `Snapshot` from `"../contracts/ipc"`, the type `IconName` from `"../assets/icons"`, `looksLikeAddress` from `"./catalog"` and `stateWord` from `"./words"`.
   2. Add this type exactly:

   ```ts
   export interface Entry {
     key: string;
     label: string;
     detail: string;
     right: string;
     icon: IconName | null;
     /** For a tile instead of an icon. */
     service: string | null;
     action: Action;
   }
   ```

   3. `export function score(label: string, query: string): number`, both in lower case, the query trimmed: an empty query gives 1. Label starts with the query: 3. One word of the label starts with it (split at `/[\s.:/-]+/`): 2. Label contains it: 1. Otherwise 0.
   4. `export function entries(s: Snapshot, query: string): Entry[]`. First build one list in this order:
      - Every app of every workspace: `key` is the app id, `label` its name, `detail` is `App in <workspace name>`, `right` is the `stateWord` of its status, or the number as text for a count, or an empty string. `icon` is null, `service` is the app's service, `action` is `{ type: "selectApp", id }`.
      - Every workspace: `detail` is `Workspace with <n> apps` (`1 app` for one), `right` is empty, `icon` is `"square"`, `service` is null, `action` is `{ type: "openWorkspace", id }`.
      - Every saved page in `s.later`: `label` is its title, `detail` is `Saved from <appName>`, `right` is empty, `icon` is `"bookmark-simple"`, `service` is null, `action` is `{ type: "openSaved", id }`.
   5. Keep entries with a score above 0. Sort by score, highest first. Equal scores keep the order above (`Array.prototype.sort` is stable). Keep the first 6.
   6. If `looksLikeAddress(query)` is true and `s.active` is not null, put one more entry in front: `key: "go"`, `label` is the trimmed query, `detail: "Open this address in the current app"`, `right: ""`, `icon: "globe"`, `service: null`, `action: { type: "go", url: <trimmed query> }`.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: scores the start of the name above the start of a word above the rest. (test: "scores the start of the name above the start of a word above the rest")
- THE SYSTEM SHALL hold this rule: mixes apps, workspaces and saved pages. (test: "mixes apps, workspaces and saved pages")
- THE SYSTEM SHALL hold this rule: says where each result lives and what it is doing. (test: "says where each result lives and what it is doing")
- THE SYSTEM SHALL hold this rule: an address comes first, but only with an open app. (test: "an address comes first, but only with an open app")
- THE SYSTEM SHALL hold this rule: nothing typed shows the first six. (test: "nothing typed shows the first six")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T034`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T034`

The last line must be `GATE PASS T034`. If it is `GATE FAIL T034 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T034 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not add a package for dates, search or menus.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T034`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T034: Implement the command list entries
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
