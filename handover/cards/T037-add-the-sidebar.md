# T037: Add the sidebar

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T037 (build), phase 5 |
| Depends on | T036 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R6, R19 |

**Create:** `src/ui/Sidebar.svelte`, `tests/sidebar.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T037`):

1. `pnpm exec vitest run tests/sidebar.test.ts` -> exit 0, output contains `4 passed (4)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

The open workspace shows its apps, the others fold to one line.

## Context

Figma: App / 01 Main window and 14 Sidebar as icons.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/sidebar.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import Sidebar from "../src/ui/Sidebar.svelte";
import { sample, sent } from "./rig";

const row = (name: string) => screen.getByTitle(name);

test("each app says one thing", () => {
  render(Sidebar, { snap: sample() });
  expect(row("Slack").textContent).toContain("4");
  expect(row("Figma").textContent).toContain("asleep");
  expect(row("Ops board").textContent).toContain("sign in");
  expect(row("Jira").textContent).toContain("stopped");
  expect(row("Linear").querySelector(".dot")).not.toBeNull();
  expect(row("Fieldhouse").getAttribute("aria-current")).toBe("page");
});

test("closed workspaces fold to one line with their count", async () => {
  render(Sidebar, { snap: sample() });
  expect(screen.queryByTitle("Calendar")).toBeNull();
  const personal = screen.getByRole("button", { name: /Personal/ });
  expect(personal.textContent).toContain("3");
  await userEvent.click(personal);
  await userEvent.click(row("Slack"));
  expect(sent).toEqual([{ type: "openWorkspace", id: "w2" }, { type: "selectApp", id: "a2" }]);
});

test("a single workspace needs no heading", () => {
  const snap = sample();
  render(Sidebar, { snap: { ...snap, workspaces: [snap.workspaces[0]] } });
  expect(screen.queryByRole("button", { name: /^Work/ })).toBeNull();
});

test("the first run hides what cannot work yet", () => {
  render(Sidebar, { snap: sample({ view: "firstRun", workspaces: [], later: [] }) });
  expect(screen.queryByTitle("Later")).toBeNull();
  expect(screen.getByTitle("Add app")).toBeTruthy();
});
```

2. Create `src/ui/Sidebar.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { Snapshot, WorkspaceView } from "../contracts/ipc";
  import { appItems, popup, workspaceItems } from "../lib/menus";
  import { shell } from "../lib/shell.svelte";
  import AppRow from "./AppRow.svelte";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  let renaming = $state<string | null>(null);

  const several = $derived(snap.workspaces.length > 1);
  const back = $derived(snap.later.some((i) => i.isBack));

  function appMenu(w: WorkspaceView, index: number) {
    const app = w.apps[index];
    void popup(appItems(app, index, w.apps.length, Date.now()), (a) => void shell.do(a), [
      { text: "App settings", run: () => void openSettings(app.id) },
    ]);
  }
  async function openSettings(id: string) {
    await shell.do({ type: "selectApp", id });
    await shell.do({ type: "panel", panel: "app" });
  }
  function workspaceMenu(w: WorkspaceView) {
    void popup(workspaceItems(snap.workspaces, w), (a) => void shell.do(a), [
      { text: "Rename", run: () => (renaming = w.id) },
    ]);
  }
  function rename(w: WorkspaceView, name: string) {
    renaming = null;
    if (name.trim() && name !== w.name) void shell.do({ type: "renameWorkspace", id: w.id, name });
  }
  function focus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<nav class="sidebar" aria-label="Apps">
  <div class="list">
    {#each snap.workspaces as w (w.id)}
      {#if renaming === w.id}
        <input class="row workspace" value={w.name} aria-label="Workspace name" use:focus
          onblur={(e) => rename(w, e.currentTarget.value)}
          onkeydown={(e) => {
            if (e.key === "Enter") rename(w, e.currentTarget.value);
            if (e.key === "Escape") renaming = null;
          }} />
      {:else if several || snap.settings.rail}
        <button class={["row workspace", { open: w.open, unread: !w.open && (w.count > 0 || w.dot) }]}
          aria-expanded={w.open}
          onclick={() => (w.open && snap.settings.rail ? workspaceMenu(w) : void shell.do({ type: "openWorkspace", id: w.id }))}
          oncontextmenu={(e) => { e.preventDefault(); workspaceMenu(w); }}>
          <span class="grow cut">{w.name}</span>
          {#if !w.open && w.count > 0}
            <span class="count">{w.count}</span>
          {:else if !w.open && w.dot}
            <span class="dot" role="img" aria-label="new"></span>
          {/if}
        </button>
      {/if}
      {#if w.open}
        {#each w.apps as app, i (app.id)}
          <AppRow {app} selected={app.id === snap.active && !["addApp", "settings", "firstRun"].includes(snap.view)}
            onselect={() => void shell.do({ type: "selectApp", id: app.id })} onmenu={() => appMenu(w, i)} />
        {/each}
      {/if}
    {/each}
  </div>
  <div class="nav">
    {#if snap.view !== "firstRun"}
      <button class={["row nav-row", { on: snap.panel === "later" }]} title="Later" onclick={() => void shell.togglePanel("later")}>
        <Icon name="bookmark-simple" /><span class="grow">Later</span>
        {#if back}
          <span class="count">{snap.later.filter((i) => i.isBack).length}</span>
        {:else if snap.later.length}
          <span class="mono">{snap.later.length}</span>
        {/if}
      </button>
      <button class={["row nav-row", { on: snap.panel === "quiet" }]} title="Quiet" onclick={() => void shell.togglePanel("quiet")}>
        <Icon name="bell" /><span class="grow">Quiet</span>
      </button>
    {/if}
    <button class={["row nav-row", { on: snap.view === "addApp" }]} title="Add app" onclick={() => void shell.do({ type: "show", view: "addApp" })}>
      <Icon name="plus" /><span class="grow">Add app</span>
    </button>
    <button class={["row nav-row", { on: snap.view === "settings" }]} title="Settings" onclick={() => void shell.do({ type: "show", view: "settings" })}>
      <Icon name="gear-six" /><span class="grow">Settings</span>
    </button>
  </div>
</nav>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: each app says one thing. (test: "each app says one thing")
- THE SYSTEM SHALL hold this rule: closed workspaces fold to one line with their count. (test: "closed workspaces fold to one line with their count")
- THE SYSTEM SHALL hold this rule: a single workspace needs no heading. (test: "a single workspace needs no heading")
- THE SYSTEM SHALL hold this rule: the first run hides what cannot work yet. (test: "the first run hides what cannot work yet")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T037`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T037`

The last line must be `GATE PASS T037`. If it is `GATE FAIL T037 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T037 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T037`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T037: Add the sidebar
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
