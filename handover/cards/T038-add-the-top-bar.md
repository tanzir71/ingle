# T038: Add the top bar

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T038 (build), phase 5 |
| Depends on | T037 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R10, R11 |

**Create:** `src/ui/TopBar.svelte`, `tests/topbar.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T038`):

1. `pnpm exec vitest run tests/topbar.test.ts` -> exit 0, output contains `4 passed (4)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

The address field shows the real address and turns into the command list.

## Context

Figma: App / 02 Command bar. Rust gets the height of the list and slides the page down.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/topbar.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import TopBar from "../src/ui/TopBar.svelte";
import { sample, sent } from "./rig";

test("shows the real address and whose sign-in it is", () => {
  render(TopBar, { snap: sample() });
  const field = screen.getByRole("button", { name: "Go to anything" });
  expect(field.textContent).toContain("app.fieldhouse.io");
  expect(field.textContent).toContain("Its own sign-in");
});

test("type, arrow down, Enter", async () => {
  render(TopBar, { snap: sample() });
  await userEvent.click(screen.getByRole("button", { name: "Go to anything" }));
  await userEvent.keyboard("n{ArrowDown}{Enter}");
  expect(sent).toEqual([{ type: "command", height: 0 }, { type: "openWorkspace", id: "w3" }]);
  expect(screen.queryByRole("listbox")).toBeNull();
});

test("Escape closes the list and gives the page its place back", async () => {
  render(TopBar, { snap: sample() });
  await userEvent.click(screen.getByRole("button", { name: "Go to anything" }));
  await userEvent.keyboard("{Escape}");
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(sent[0]).toEqual({ type: "command", height: 0 });
});

test("the buttons send their action", async () => {
  render(TopBar, { snap: sample() });
  for (const name of ["Back", "Forward", "Reload"]) await userEvent.click(screen.getByRole("button", { name }));
  expect(sent.map((a) => a.type)).toEqual(["back", "forward", "reload"]);
});
```

2. Create `src/ui/TopBar.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { Snapshot } from "../contracts/ipc";
  import { entries, type Entry } from "../lib/entries";
  import { shell } from "../lib/shell.svelte";
  import { hostOf } from "../lib/words";
  import Icon from "./Icon.svelte";
  import Tile from "./Tile.svelte";

  let { snap }: { snap: Snapshot } = $props();
  let query = $state("");
  let at = $state(0);
  let height = $state(0);

  const app = $derived(snap.workspaces.flatMap((w) => w.apps).find((a) => a.id === snap.active));
  const found = $derived(shell.commandOpen ? entries(snap, query) : []);
  const place = $derived(
    { addApp: "Add an app", settings: "Settings", firstRun: "Type an address" }[snap.view as string] ?? hostOf(snap.url),
  );
  const note = $derived.by(() => {
    if (!app || ["addApp", "settings", "firstRun"].includes(snap.view)) return "";
    const n = app.sharesWith.length;
    return n === 0 ? "Its own sign-in" : `Shares its sign-in with ${n} ${n === 1 ? "app" : "apps"}`;
  });
  const key = navigator.userAgent.includes("Mac") ? "⌘ T" : "Ctrl T";

  // Rust slides the page down by exactly the height of the list.
  $effect(() => {
    if (shell.commandOpen && height > 0) void shell.do({ type: "command", height });
  });

  function open() {
    query = "";
    at = 0;
    shell.commandOpen = true;
  }
  async function run(entry: Entry | undefined) {
    if (!entry) return;
    shell.commandOpen = false;
    await shell.do({ type: "command", height: 0 });
    await shell.do(entry.action);
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowDown") at = Math.min(at + 1, found.length - 1);
    else if (e.key === "ArrowUp") at = Math.max(at - 1, 0);
    else if (e.key === "Enter") void run(found[at]);
    else if (e.key === "Escape") void shell.closeCommand();
    else return;
    e.preventDefault();
  }
  function focus(node: HTMLInputElement) {
    node.focus();
  }
</script>

<header class="topbar">
  <button class="icon-button" aria-label="Back" onclick={() => void shell.do({ type: "back" })}><Icon name="arrow-left" /></button>
  <button class="icon-button" aria-label="Forward" onclick={() => void shell.do({ type: "forward" })}><Icon name="arrow-right" /></button>
  <button class="icon-button" aria-label="Reload" onclick={() => void shell.do({ type: "reload" })}><Icon name="arrow-clockwise" /></button>
  {#if shell.commandOpen}
    <div class="address active">
      <Icon name="magnifying-glass" />
      <input bind:value={query} use:focus aria-label="Go to" role="combobox" aria-expanded="true" aria-controls="results"
        oninput={() => (at = 0)} onkeydown={keys} onblur={() => void shell.closeCommand()} />
    </div>
  {:else}
    <button class="address" aria-label="Go to anything" onclick={open}>
      <Icon name={snap.url?.startsWith("http:") ? "globe" : "lock-simple"} />
      <span>{place}</span><span class="grow cut small soft">{note}</span><span class="mono">{key}</span>
    </button>
  {/if}
  <button class="icon-button" aria-label="Save page for later" onclick={() => void shell.save()}><Icon name="bookmark-simple" /></button>
  <button class={["icon-button", { on: snap.panel === "quiet" }]} aria-label="Quiet" onclick={() => void shell.togglePanel("quiet")}><Icon name="bell" /></button>
  <button class={["icon-button", { on: snap.panel === "app" }]} aria-label="App settings" disabled={!app} onclick={() => void shell.togglePanel("app")}><Icon name="dots-three" /></button>
</header>
{#if shell.commandOpen}
  <div class="results" id="results" role="listbox" bind:offsetHeight={height}>
    {#each found as entry, i (entry.key)}
      <button class={["result", { on: i === at }]} role="option" aria-selected={i === at} tabindex="-1"
        onpointerdown={(e) => { e.preventDefault(); void run(entry); }}>
        <span class="lead">{#if entry.icon}<Icon name={entry.icon} />{:else}<Tile name={entry.label} service={entry.service} />{/if}</span>
        <span class="cut">{entry.label}</span><span class="grow cut small soft">{entry.detail}</span>
        <span class="small soft">{entry.right}</span>
      </button>
    {/each}
    <div class="hint small soft">{found.length ? "Type an app, a workspace, a saved page or any address." : "Nothing found. Type a full address to open it."}</div>
  </div>
{/if}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: shows the real address and whose sign-in it is. (test: "shows the real address and whose sign-in it is")
- THE SYSTEM SHALL hold this rule: type, arrow down, Enter. (test: "type, arrow down, Enter")
- THE SYSTEM SHALL hold this rule: Escape closes the list and gives the page its place back. (test: "Escape closes the list and gives the page its place back")
- THE SYSTEM SHALL hold this rule: the buttons send their action. (test: "the buttons send their action")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T038`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T038`

The last line must be `GATE PASS T038`. If it is `GATE FAIL T038 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T038 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T038`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T038: Add the top bar
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
