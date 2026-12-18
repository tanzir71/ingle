# T039: Add the Later panel

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T039 (build), phase 5 |
| Depends on | T038 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R12 |

**Create:** `src/ui/LaterPanel.svelte`, `tests/later-panel.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T039`):

1. `pnpm exec vitest run tests/later-panel.test.ts` -> exit 0, output contains `2 passed (2)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

Saved pages are listed by when they come back, and the current page can be saved.

## Context

Figma: App / 03 Later panel.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/later-panel.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { shell } from "../src/lib/shell.svelte";
import LaterPanel from "../src/ui/LaterPanel.svelte";
import { sample, sent } from "./rig";

test("Later groups by when it comes back", async () => {
  render(LaterPanel, { snap: sample() });
  const heads = [...document.querySelectorAll(".panel-label")].map((e) => e.textContent);
  expect(heads).toEqual(["Back now", "Coming back", "No date"]);
  await userEvent.click(screen.getByText("Returns policy, final wording"));
  await userEvent.click(screen.getByRole("button", { name: "Remove Notes from supplier call" }));
  expect(sent).toEqual([{ type: "openSaved", id: "s1" }, { type: "removeSaved", id: "s3" }]);
});

test("Later saves the current page with a time", async () => {
  shell.saving = true;
  render(LaterPanel, { snap: sample() });
  expect(screen.getByText("# launch-week")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: /No date/ }));
  expect(sent).toEqual([{ type: "saveLater", due: null }]);
  expect(shell.saving).toBe(false);
});
```

2. Create `src/ui/LaterPanel.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { SavedView, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";
  import { dueWord, laterOptions } from "../lib/words";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  const app = $derived(snap.workspaces.flatMap((w) => w.apps).find((a) => a.id === snap.active));
  const parts = $derived([
    { label: "Back now", items: snap.later.filter((i) => i.isBack) },
    { label: "Coming back", items: snap.later.filter((i) => !i.isBack && i.due !== null) },
    { label: "No date", items: snap.later.filter((i) => i.due === null) },
  ].filter((p) => p.items.length));

  async function save(due: number | null) {
    shell.saving = false;
    await shell.do({ type: "saveLater", due });
  }
  const right = (i: SavedView) => (i.due === null ? "" : dueWord(i.due, shell.now));
</script>

<aside class="panel" aria-label="Later">
  <div class="panel-head">
    <span class="grow">Later</span>
    <button class="icon-button" aria-label="Close" onclick={() => void shell.togglePanel("later")}><Icon name="x" /></button>
  </div>
  {#if shell.saving && app}
    <div class="save-box">
      <div class="top">
        <div class="strong cut">{snap.title || app.name}</div>
        <div class="small soft">From {app.name}. Bring it back:</div>
      </div>
      {#each laterOptions(shell.now) as o (o.label)}
        <button class="option" onclick={() => void save(o.at)}><span class="grow">{o.label}</span><span class="small soft">{o.detail}</span></button>
      {/each}
    </div>
  {:else if parts.length === 0}
    <p class="panel-label">Nothing saved. Press the bookmark to keep the page you are on.</p>
  {/if}
  {#each parts as part (part.label)}
    <div class="panel-label">{part.label}</div>
    {#each part.items as i (i.id)}
      <div class="saved">
        <button class="grow" onclick={() => void shell.do({ type: "openSaved", id: i.id })}>
          <div class="strong">{i.title}</div>
          <div class="small soft">{i.appName}</div>
        </button>
        <span class="small soft">{right(i)}</span>
        <button class="icon-button" aria-label="Remove {i.title}" onclick={() => void shell.do({ type: "removeSaved", id: i.id })}><Icon name="x" /></button>
      </div>
    {/each}
  {/each}
</aside>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: Later groups by when it comes back. (test: "Later groups by when it comes back")
- THE SYSTEM SHALL hold this rule: Later saves the current page with a time. (test: "Later saves the current page with a time")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T039`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T039`

The last line must be `GATE PASS T039`. If it is `GATE FAIL T039 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T039 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T039`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T039: Add the Later panel
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
