# T043: Add the state pages

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T043 (build), phase 5 |
| Depends on | T042 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R9, R10, R14 |

**Create:** `src/ui/StatePage.svelte`, `tests/states.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T043`):

1. `pnpm exec vitest run tests/states.test.ts` -> exit 0, output contains `3 passed (3)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

Asleep, stopped and the Google refusal explain themselves and offer the next step.

## Context

Figma: App / 08 Asleep, 10 Stopped, 11 Google refuses sign-in.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/states.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import StatePage from "../src/ui/StatePage.svelte";
import { sample, sent } from "./rig";

const at = (i: number) => sample().workspaces[0].apps[i];

test("asleep", async () => {
  render(StatePage, { snap: sample({ view: "asleep" }), app: at(5) });
  expect(screen.getByRole("heading").textContent).toBe("Figma is asleep");
  await userEvent.click(screen.getByRole("button", { name: "Wake Figma" }));
  expect(sent).toEqual([{ type: "wake", id: "a6" }]);
});

test("stopped", async () => {
  render(StatePage, { snap: sample({ view: "stopped" }), app: at(7) });
  expect(screen.getByRole("heading").textContent).toBe("Jira stopped working");
  await userEvent.click(screen.getByRole("button", { name: "Start it again" }));
  expect(sent).toEqual([{ type: "restart", id: "a8" }]);
});

test("Google refused", async () => {
  render(StatePage, { snap: sample({ view: "googleRefused" }), app: at(2) });
  expect(screen.getByRole("heading").textContent).toBe("Google did not accept this sign-in");
  await userEvent.click(screen.getByRole("button", { name: "Open in my browser" }));
  await userEvent.click(screen.getByRole("button", { name: "Try again here" }));
  expect(sent).toEqual([{ type: "openInBrowser" }, { type: "restart", id: "a3" }]);
});
```

2. Create `src/ui/StatePage.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { AppView, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";

  let { snap, app }: { snap: Snapshot; app: AppView } = $props();
  const details = $derived(`Ingle 0.1.0\nApp: ${app.name}\nAddress: ${snap.url ?? app.url}\nSystem: ${navigator.userAgent}`);
</script>

<div class="state">
  {#if snap.view === "asleep"}
    <h1>{app.name} is asleep</h1>
    <p>Its page is closed to free memory. It will reopen where you left it, still signed in. Until then it cannot alert you.</p>
    <div class="buttons"><button class="button primary" onclick={() => void shell.do({ type: "wake", id: app.id })}>Wake {app.name}</button></div>
  {:else if snap.view === "stopped"}
    <h1>{app.name} stopped working</h1>
    <p>Ingle restarted it three times in five minutes and it stopped each time. Your sign-in is kept and your other apps are still running.</p>
    <div class="buttons">
      <button class="button primary" onclick={() => void shell.do({ type: "restart", id: app.id })}>Start it again</button>
      <button class="button secondary" onclick={() => void navigator.clipboard.writeText(details)}>Copy details</button>
      <button class="button plain" onclick={() => void shell.do({ type: "openInBrowser" })}>Open in browser</button>
    </div>
  {:else}
    <h1>Google did not accept this sign-in</h1>
    <p>Google blocks sign-in from some apps that show web pages, and Ingle does not pretend to be another browser to get past it.</p>
    <p>Some accounts work on a second try. If yours does not, keep {app.name} in your normal browser.</p>
    <div class="buttons">
      <button class="button primary" onclick={() => void shell.do({ type: "openInBrowser" })}>Open in my browser</button>
      <button class="button secondary" onclick={() => void shell.do({ type: "restart", id: app.id })}>Try again here</button>
    </div>
  {/if}
</div>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: asleep. (test: "asleep")
- THE SYSTEM SHALL hold this rule: stopped. (test: "stopped")
- THE SYSTEM SHALL hold this rule: Google refused. (test: "Google refused")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T043`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T043`

The last line must be `GATE PASS T043`. If it is `GATE FAIL T043 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T043 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T043`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T043: Add the state pages
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
