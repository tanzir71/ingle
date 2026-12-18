# T025: Add the script for web pages

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T025 (build), phase 4 |
| Depends on | T024 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7, R13, R16 |

**Create:** `src-tauri/src/page_script.js`, `tests/page-script.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T025`):

1. `pnpm exec vitest run tests/page-script.test.ts` -> exit 0, output contains `5 passed (5)`
<!-- END GENERATED SCOPE -->

## Goal

Every page hands over its notifications and badge number, and gets no way to call Rust.

## Context

The engine injects this script in T027 and reads it every two seconds.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/page-script.test.ts` with exactly this content:

```ts
import { readFileSync } from "node:fs";
import { beforeAll, expect, test } from "vitest";

type Box = { badge: number | "dot" | null; notes: { title: string; body: string }[] };
const take = () => (window as unknown as { __ingle_take: () => Box }).__ingle_take();
const script = readFileSync("src-tauri/src/page_script.js", "utf8");

beforeAll(() => {
  window.eval(script);
});

test("collects notifications once", () => {
  new Notification("Mira", { body: "Hello" });
  expect(take()).toEqual({ badge: null, notes: [{ title: "Mira", body: "Hello" }] });
  expect(take().notes).toEqual([]);
});

test("pages see permission granted", async () => {
  expect(Notification.permission).toBe("granted");
  expect(await Notification.requestPermission()).toBe("granted");
});

test("remembers the badge number", async () => {
  const badge = navigator as unknown as { setAppBadge(n?: number): Promise<void>; clearAppBadge(): Promise<void> };
  await badge.setAppBadge(4);
  expect(take().badge).toBe(4);
  await badge.setAppBadge();
  expect(take().badge).toBe("dot");
  await badge.clearAppBadge();
  expect(take().badge).toBe(0);
});

test("a noisy page cannot fill the memory", () => {
  for (let i = 0; i < 100; i++) new Notification(`n${i}`);
  expect(take().notes).toHaveLength(20);
});

test("running it twice changes nothing", () => {
  const before = (window as unknown as { __ingle_take: unknown }).__ingle_take;
  window.eval(script);
  expect((window as unknown as { __ingle_take: unknown }).__ingle_take).toBe(before);
});
```

2. Create `src-tauri/src/page_script.js` with exactly this content:

```js
// Runs in every hosted page before its own scripts. Collects notifications and badge numbers.
// Rust reads them with __ingle_take(). The page gets no way to call Rust.
(() => {
  if (window.top !== window || window.__ingle_take) return;
  const box = { badge: null, notes: [] };
  const add = (title, options) => {
    if (box.notes.length < 20) {
      box.notes.push({ title: String(title), body: String((options && options.body) || "") });
    }
  };
  class Note extends EventTarget {
    constructor(title, options) {
      super();
      this.title = String(title);
      this.body = (options && options.body) || "";
      this.onclick = this.onclose = this.onerror = this.onshow = null;
      add(title, options);
    }
    close() {}
    static get permission() {
      return "granted";
    }
    static get maxActions() {
      return 0;
    }
    static requestPermission(callback) {
      if (callback) callback("granted");
      return Promise.resolve("granted");
    }
  }
  const set = (target, name, value) => {
    try {
      Object.defineProperty(target, name, { value, writable: true, configurable: true });
    } catch (_) {
      /* the page keeps its own version */
    }
  };
  set(window, "Notification", Note);
  if (window.ServiceWorkerRegistration) {
    set(ServiceWorkerRegistration.prototype, "showNotification", (title, options) => {
      add(title, options);
      return Promise.resolve();
    });
  }
  set(navigator, "setAppBadge", (count) => {
    box.badge = count === undefined ? "dot" : Number(count) || 0;
    return Promise.resolve();
  });
  set(navigator, "clearAppBadge", () => {
    box.badge = 0;
    return Promise.resolve();
  });
  Object.defineProperty(window, "__ingle_take", {
    value: () => ({ badge: box.badge, notes: box.notes.splice(0) }),
  });
})();
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: collects notifications once. (test: "collects notifications once")
- THE SYSTEM SHALL hold this rule: pages see permission granted. (test: "pages see permission granted")
- THE SYSTEM SHALL hold this rule: remembers the badge number. (test: "remembers the badge number")
- THE SYSTEM SHALL hold this rule: a noisy page cannot fill the memory. (test: "a noisy page cannot fill the memory")
- THE SYSTEM SHALL hold this rule: running it twice changes nothing. (test: "running it twice changes nothing")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T025`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T025`

The last line must be `GATE PASS T025`. If it is `GATE FAIL T025 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T025 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T025`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T025: Add the script for web pages
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
