# T031: Add the link to Rust

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T031 (build), phase 5 |
| Depends on | C4 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R11, R12 |

**Create:** `src/lib/api.ts`, `src/lib/shell.svelte.ts`, `tests/api.test.ts`, `tests/shell.test.ts`, `tests/rig.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T031`):

1. `pnpm exec vitest run tests/api.test.ts tests/shell.test.ts` -> exit 0, output contains `5 passed (5)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

The interface sends actions and keeps the latest snapshot.

## Context

First interface card. `tests/rig.ts` is the fake Rust side for all interface tests.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/rig.ts` with exactly this content:

```ts
// Shared by all interface tests: the sample snapshot and a fake Rust side.
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach } from "vitest";
import raw from "../contracts/fixtures/snapshot.json";
import type { Action, Snapshot } from "../src/contracts/ipc";
import { shell } from "../src/lib/shell.svelte";

/** The sample with nothing open: no panel, no strip, not closing. */
export function sample(change: Partial<Snapshot> = {}): Snapshot {
  const plain = { panel: null, strip: null, closing: null };
  return { ...structuredClone(raw as unknown as Snapshot), ...plain, ...change };
}

/** Every action the interface sent, in order. */
export const sent: Action[] = [];
/** What the fake Rust side answers. */
export const answer = { snapshot: sample() };

class NoResize {
  observe() {}
  unobserve() {}
  disconnect() {}
}
globalThis.ResizeObserver ??= NoResize as unknown as typeof ResizeObserver;

beforeEach(() => {
  sent.length = 0;
  answer.snapshot = sample();
  shell.snap = answer.snapshot;
  shell.commandOpen = false;
  shell.saving = false;
  mockWindows("main");
  mockIPC((command, payload) => {
    if (command === "act") {
      sent.push((payload as { action: Action }).action);
      return answer.snapshot;
    }
    // Every question is answered with its first button.
    if (command === "plugin:dialog|message") return (payload as { buttons: { OkCancelCustom: string[] } }).buttons.OkCancelCustom[0];
    return null;
  });
});
afterEach(() => clearMocks());
```

2. Create `tests/api.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import { act } from "../src/lib/api";
import { answer, sent } from "./rig";

test("act sends the action under the name Rust expects", async () => {
  const reply = await act({ type: "selectApp", id: "a2" });
  expect(sent).toEqual([{ type: "selectApp", id: "a2" }]);
  expect(reply).toEqual(answer.snapshot);
});
```

3. Create `tests/shell.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import { shell } from "../src/lib/shell.svelte";
import { answer, sample, sent } from "./rig";

test("do keeps the answer", async () => {
  answer.snapshot = sample({ view: "settings" });
  await shell.do({ type: "show", view: "settings" });
  expect(shell.snap?.view).toBe("settings");
});

test("the command shortcut opens and closes the list", async () => {
  await shell.shortcut("command");
  expect(shell.commandOpen).toBe(true);
  await shell.shortcut("command");
  expect(shell.commandOpen).toBe(false);
  expect(sent).toEqual([{ type: "command", height: 0 }]);
});

test("the save shortcut opens Later with the options, only on a web page", async () => {
  await shell.shortcut("later");
  expect([shell.saving, sent]).toEqual([true, [{ type: "panel", panel: "later" }]]);
  shell.snap = sample({ view: "settings" });
  await shell.save();
  expect(shell.saving).toBe(false);
});

test("a panel button closes its own panel", async () => {
  shell.snap = sample({ panel: "quiet" });
  await shell.togglePanel("quiet");
  shell.snap = sample({ panel: "quiet" });
  await shell.togglePanel("app");
  expect(sent).toEqual([{ type: "panel", panel: null }, { type: "panel", panel: "app" }]);
});
```

4. Create `src/lib/api.ts` with exactly this content:

```ts
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { COMMAND, EVENT_SHORTCUT, EVENT_SNAPSHOT, type Action, type Shortcut, type Snapshot } from "../contracts/ipc";

export function act(action: Action): Promise<Snapshot> {
  return invoke<Snapshot>(COMMAND, { action });
}

export function onSnapshot(fn: (snapshot: Snapshot) => void): Promise<UnlistenFn> {
  return listen<Snapshot>(EVENT_SNAPSHOT, (event) => fn(event.payload));
}

export function onShortcut(fn: (name: Shortcut) => void): Promise<UnlistenFn> {
  return listen<Shortcut>(EVENT_SHORTCUT, (event) => fn(event.payload));
}
```

5. Create `src/lib/shell.svelte.ts` with exactly this content:

```ts
import type { Action, Shortcut, Snapshot } from "../contracts/ipc";
import { act, onShortcut, onSnapshot } from "./api";

/** The state of the interface. Everything that matters comes from Rust in `snap`. */
class Shell {
  snap = $state<Snapshot | null>(null);
  commandOpen = $state(false);
  /** The Later panel shows "bring it back" options for the current page. */
  saving = $state(false);
  now = $state(Date.now());

  async start(): Promise<void> {
    await onSnapshot((s) => (this.snap = s));
    await onShortcut((name) => this.shortcut(name));
    window.addEventListener("online", () => this.do({ type: "online", online: true }));
    window.addEventListener("offline", () => this.do({ type: "online", online: false }));
    setInterval(() => (this.now = Date.now()), 15_000);
    await this.do({ type: "hello" });
  }

  async do(action: Action): Promise<void> {
    this.snap = await act(action);
  }

  async shortcut(name: Shortcut): Promise<void> {
    if (name === "command") {
      this.commandOpen = !this.commandOpen;
      if (!this.commandOpen) await this.closeCommand();
    } else {
      await this.save();
    }
  }

  async closeCommand(): Promise<void> {
    this.commandOpen = false;
    await this.do({ type: "command", height: 0 });
  }

  async save(): Promise<void> {
    this.saving = this.snap?.view === "page";
    await this.do({ type: "panel", panel: "later" });
  }

  async togglePanel(panel: "later" | "quiet" | "app"): Promise<void> {
    this.saving = false;
    await this.do({ type: "panel", panel: this.snap?.panel === panel ? null : panel });
  }
}

export const shell = new Shell();
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: act sends the action under the name Rust expects. (test: "act sends the action under the name Rust expects")
- THE SYSTEM SHALL hold this rule: do keeps the answer. (test: "do keeps the answer")
- THE SYSTEM SHALL hold this rule: the command shortcut opens and closes the list. (test: "the command shortcut opens and closes the list")
- THE SYSTEM SHALL hold this rule: the save shortcut opens Later with the options, only on a web page. (test: "the save shortcut opens Later with the options, only on a web page")
- THE SYSTEM SHALL hold this rule: a panel button closes its own panel. (test: "a panel button closes its own panel")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T031`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T031`

The last line must be `GATE PASS T031`. If it is `GATE FAIL T031 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T031 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T031`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T031: Add the link to Rust
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
