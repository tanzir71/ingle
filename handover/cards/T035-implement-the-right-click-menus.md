# T035: Implement the right-click menus

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T035 (build), phase 5 |
| Depends on | T034 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R6, R14 |

**Create:** `src/lib/menus.ts`, `tests/menus.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T035`):

1. `pnpm exec vitest run tests/menus.test.ts` -> exit 0, output contains `2 passed (2)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

Apps and workspaces have a system menu.

## Context

Only a system menu can sit above a web page. The sidebar opens it in T037.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/menus.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import { appItems, workspaceItems } from "../src/lib/menus";
import { sample } from "./rig";

const [work, , market] = sample().workspaces;
const texts = (items: { text: string }[]) => items.map((i) => i.text);

test("app menu follows the state and the place of the app", () => {
  expect(texts(appItems(work.apps[0], 0, 8, 0))).toEqual(["Put to sleep", "Quiet for 1 hour", "Move down"]);
  expect(texts(appItems(work.apps[4], 4, 8, 0))).toEqual(["Put to sleep", "End quiet", "Move up", "Move down"]);
  expect(texts(appItems(work.apps[5], 7, 8, 0))).toEqual(["Wake", "Quiet for 1 hour", "Move up"]);
  expect(appItems(work.apps[0], 0, 8, 1000)[1].action).toEqual({
    type: "startQuiet", scope: { kind: "app", id: "a1" }, until: 3_601_000,
  });
});

test("only an empty workspace can be removed", () => {
  const all = sample().workspaces;
  expect(texts(workspaceItems(all, work))).toEqual(["Go to Personal", "Go to Night market"]);
  expect(texts(workspaceItems(all, market))).toEqual(["Go to Work", "Go to Personal", "Remove workspace"]);
});
```

2. Then do these steps:

   1. Create `src/lib/menus.ts`. Import `Menu` from `"@tauri-apps/api/menu"` and the types `Action`, `AppView` and `WorkspaceView` from `"../contracts/ipc"`.
   2. Add `export interface Item { text: string; action: Action }`.
   3. `export function appItems(app: AppView, index: number, count: number, now: number): Item[]`, in this order:
      - `Wake` with `{ type: "wake", id }` when the status kind is `asleep`, otherwise `Put to sleep` with `{ type: "sleep", id }`.
      - `End quiet` with `{ type: "endQuiet", scope }` when the status kind is `quiet`, otherwise `Quiet for 1 hour` with `{ type: "startQuiet", scope, until: now + 3_600_000 }`. `scope` is `{ kind: "app", id: app.id }`.
      - `Move up` with `{ type: "moveApp", id, index: index - 1 }`, only when `index` is above 0.
      - `Move down` with `{ type: "moveApp", id, index: index + 1 }`, only when `index` is below `count - 1`.
   4. `export function workspaceItems(all: WorkspaceView[], one: WorkspaceView): Item[]`: for every other workspace `Go to <name>` with `{ type: "openWorkspace", id }`. Then, only when `one` has no apps, `Remove workspace` with `{ type: "removeWorkspace", id: one.id }`.
   5. Add this function exactly:

   ```ts
   /** Shows a system menu. Only a system menu can sit above a web page. */
   export async function popup(items: Item[], run: (action: Action) => void, extra: { text: string; run: () => void }[] = []) {
     const menu = await Menu.new({
       items: [
         ...items.map((i) => ({ text: i.text, action: () => run(i.action) })),
         ...extra.map((e) => ({ text: e.text, action: e.run })),
       ],
     });
     await menu.popup();
   }
   ```

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: app menu follows the state and the place of the app. (test: "app menu follows the state and the place of the app")
- THE SYSTEM SHALL hold this rule: only an empty workspace can be removed. (test: "only an empty workspace can be removed")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T035`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T035`

The last line must be `GATE PASS T035`. If it is `GATE FAIL T035 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T035 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not add a package for dates, search or menus.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T035`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T035: Implement the right-click menus
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
