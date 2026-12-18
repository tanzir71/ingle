# T036: Add the app row

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T036 (build), phase 5 |
| Depends on | T035 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7, R19 |

**Create:** `src/ui/Icon.svelte`, `src/ui/Tile.svelte`, `src/ui/AppRow.svelte`, `tests/app-row.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T036`):

1. `pnpm exec vitest run tests/app-row.test.ts` -> exit 0, output contains `3 passed (3)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

One row shows tile, name and exactly one state.

## Context

Figma: page Foundations, component App row.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/app-row.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import type { AppView, Status } from "../src/contracts/ipc";
import AppRow from "../src/ui/AppRow.svelte";
import { sample } from "./rig";

const app = (status: Status): AppView => ({ ...sample().workspaces[0].apps[1], status });
const show = (status: Status, selected = false) => {
  const onselect = vi.fn();
  const onmenu = vi.fn();
  render(AppRow, { app: app(status), selected, onselect, onmenu });
  return { row: screen.getByTitle("Slack"), onselect, onmenu };
};

test("a count, with the tile letter and the name", () => {
  const { row } = show({ kind: "count", value: 12 });
  expect(row.querySelector(".tile")?.textContent).toBe("S");
  expect(row.querySelector(".count")?.textContent).toBe("12");
  expect(row.className).toContain("unread");
});

test("a word instead of a count", () => {
  const { row } = show({ kind: "signIn" });
  expect(row.querySelector(".word")?.textContent).toBe("sign in");
  expect(row.querySelector(".word")?.className).toContain("alert");
  expect(row.querySelector(".count")).toBeNull();
});

test("click selects, right click opens the menu", async () => {
  const { row, onselect, onmenu } = show({ kind: "live" }, true);
  expect(row.getAttribute("aria-current")).toBe("page");
  await userEvent.click(row);
  await userEvent.pointer({ keys: "[MouseRight]", target: row });
  expect([onselect.mock.calls.length, onmenu.mock.calls.length]).toEqual([1, 1]);
});
```

2. Create `src/ui/Icon.svelte` with exactly this content:

```svelte
<script lang="ts">
  import { ICONS, type IconName } from "../assets/icons";
  let { name }: { name: IconName } = $props();
</script>

<svg class="icon" viewBox="0 0 256 256" aria-hidden="true"><path d={ICONS[name]} /></svg>
```

3. Create `src/ui/Tile.svelte` with exactly this content:

```svelte
<script lang="ts">
  import { letterOf, tintOf } from "../lib/catalog";
  let { name, service }: { name: string; service: string | null } = $props();
</script>

<span class="tile" style:background="var(--tile-{tintOf(service, name)})" aria-hidden="true">{letterOf(name)}</span>
```

4. Create `src/ui/AppRow.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { AppView } from "../contracts/ipc";
  import { stateWord } from "../lib/words";
  import Tile from "./Tile.svelte";

  let { app, selected, onselect, onmenu }: {
    app: AppView; selected: boolean; onselect: () => void; onmenu: () => void;
  } = $props();

  const word = $derived(stateWord(app.status));
  const loud = $derived(app.status.kind === "signIn" || app.status.kind === "stopped");
  const unread = $derived(app.status.kind === "count" || app.status.kind === "dot");
</script>

<button
  class={["row", `is-${app.status.kind}`, { selected, unread }]}
  aria-current={selected ? "page" : undefined}
  title={app.name}
  onclick={onselect}
  oncontextmenu={(e) => { e.preventDefault(); onmenu(); }}
>
  <Tile name={app.name} service={app.service} />
  <span class="grow cut">{app.name}</span>
  {#if app.status.kind === "count"}
    <span class="count">{app.status.value}</span>
  {:else if app.status.kind === "dot"}
    <span class="dot" role="img" aria-label="new"></span>
  {:else if word}
    <span class={["word small", loud ? "alert" : "soft"]}>{word}</span>
  {/if}
</button>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: a count, with the tile letter and the name. (test: "a count, with the tile letter and the name")
- THE SYSTEM SHALL hold this rule: a word instead of a count. (test: "a word instead of a count")
- THE SYSTEM SHALL hold this rule: click selects, right click opens the menu. (test: "click selects, right click opens the menu")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T036`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T036`

The last line must be `GATE PASS T036`. If it is `GATE FAIL T036 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T036 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T036`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T036: Add the app row
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
