# T040: Add the Quiet panel

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T040 (build), phase 5 |
| Depends on | T039 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R13 |

**Create:** `src/ui/QuietPanel.svelte`, `tests/quiet-panel.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T040`):

1. `pnpm exec vitest run tests/quiet-panel.test.ts` -> exit 0, output contains `1 passed (1)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

The user picks who is quiet and for how long.

## Context

Figma: App / 04 Quiet panel.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/quiet-panel.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import QuietPanel from "../src/ui/QuietPanel.svelte";
import { sample, sent } from "./rig";

test("Quiet starts for the chosen scope and time, and ends", async () => {
  render(QuietPanel, { snap: sample() });
  await userEvent.click(screen.getByLabelText("Everything in Work"));
  await userEvent.click(screen.getByLabelText("Until I turn it off"));
  await userEvent.click(screen.getByRole("button", { name: "Start quiet" }));
  await userEvent.click(screen.getAllByRole("button", { name: "End" })[0]);
  expect(sent).toEqual([
    { type: "startQuiet", scope: { kind: "workspace", id: "w1" }, until: null },
    { type: "endQuiet", scope: { kind: "app", id: "a5" } },
  ]);
});
```

2. Create `src/ui/QuietPanel.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { Scope, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";
  import { dueWord, quietOptions } from "../lib/words";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  const app = $derived(snap.workspaces.flatMap((w) => w.apps).find((a) => a.id === snap.active));
  const work = $derived(snap.workspaces.find((w) => w.open));
  const who = $derived([
    ...(app ? [{ label: app.name, scope: { kind: "app", id: app.id } as Scope }] : []),
    ...(work ? [{ label: `Everything in ${work.name}`, scope: { kind: "workspace", id: work.id } as Scope }] : []),
    { label: "All apps", scope: { kind: "all" } as Scope },
  ]);
  const times = $derived(quietOptions(shell.now));
  let whoAt = $state(0);
  let timeAt = $state(1);

  const start = () => shell.do({ type: "startQuiet", scope: who[Math.min(whoAt, who.length - 1)].scope, until: times[timeAt].at });
  const until = (ms: number | null) => (ms === null ? "Until you turn it off" : `Until ${dueWord(ms, shell.now)}`);
</script>

<aside class="panel" aria-label="Quiet">
  <div class="panel-head">
    <span class="grow">Quiet</span>
    <button class="icon-button" aria-label="Close" onclick={() => void shell.togglePanel("quiet")}><Icon name="x" /></button>
  </div>
  <div class="panel-label" style="padding-top:0">Sounds and pop-ups stop. Counts keep updating.</div>
  <div class="panel-label">Who</div>
  {#each who as w, i (w.label)}
    <label class="choice"><input type="radio" name="who" value={i} bind:group={whoAt} /><span class="grow cut">{w.label}</span></label>
  {/each}
  <div class="panel-label">How long</div>
  {#each times as t, i (t.label)}
    <label class="choice"><input type="radio" name="time" value={i} bind:group={timeAt} /><span class="grow">{t.label}</span><span class="small soft">{t.detail}</span></label>
  {/each}
  <div class="panel-part"><button class="button primary" style="align-self:flex-start" onclick={() => void start()}>Start quiet</button></div>
  {#if snap.quiet.length}
    <div class="panel-part">
      {#each snap.quiet as q (JSON.stringify(q.scope))}
        <div class="line">
          <div class="grow"><span class="strong">{q.name}</span><span class="small soft">{until(q.until)}</span></div>
          <button class="button plain" onclick={() => void shell.do({ type: "endQuiet", scope: q.scope })}>End</button>
        </div>
      {/each}
    </div>
  {/if}
</aside>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: Quiet starts for the chosen scope and time, and ends. (test: "Quiet starts for the chosen scope and time, and ends")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T040`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T040`

The last line must be `GATE PASS T040`. If it is `GATE FAIL T040 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T040 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T040`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T040: Add the Quiet panel
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
