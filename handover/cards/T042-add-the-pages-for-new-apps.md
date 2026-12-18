# T042: Add the pages for new apps

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T042 (build), phase 5 |
| Depends on | T041 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R1, R2 |

**Create:** `src/ui/AddApp.svelte`, `src/ui/FirstRun.svelte`, `tests/add.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T042`):

1. `pnpm exec vitest run tests/add.test.ts` -> exit 0, output contains `3 passed (3)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

An app can be added from the list or from an address, also on the first start.

## Context

Figma: App / 06 Add app and 07 First run.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/add.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import AddApp from "../src/ui/AddApp.svelte";
import FirstRun from "../src/ui/FirstRun.svelte";
import { sample, sent } from "./rig";

test("pick a service and add it", async () => {
  render(AddApp, { snap: sample() });
  await userEvent.type(screen.getByLabelText("Address or service"), "what");
  await userEvent.click(screen.getByRole("button", { name: /WhatsApp/ }));
  await userEvent.click(screen.getByRole("button", { name: "Add to Work" }));
  expect(sent).toEqual([
    { type: "addApp", name: "WhatsApp", url: "https://web.whatsapp.com", service: "whatsapp", workspace: "w1", shareWith: null },
  ]);
});

test("a pasted address goes into a new workspace with a shared sign-in", async () => {
  render(AddApp, { snap: sample() });
  await userEvent.type(screen.getByLabelText("Address or service"), "www.example.com/board");
  await userEvent.selectOptions(screen.getByLabelText("Workspace"), "new");
  await userEvent.type(screen.getByLabelText("Workspace name"), "Studio");
  await userEvent.selectOptions(screen.getByLabelText("Sign-in"), "a3");
  await userEvent.click(screen.getByRole("button", { name: "Add to Studio" }));
  expect(sent).toEqual([
    { type: "addApp", name: "example.com", url: "https://www.example.com/board", service: null, workspace: "new:Studio", shareWith: "a3" },
  ]);
});

test("first run: one click or one address", async () => {
  render(FirstRun);
  await userEvent.click(screen.getByRole("button", { name: /Gmail/ }));
  await userEvent.type(screen.getByLabelText("Address"), "nonsense{Enter}");
  await userEvent.clear(screen.getByLabelText("Address"));
  await userEvent.type(screen.getByLabelText("Address"), "a.com{Enter}");
  expect(sent).toEqual([
    { type: "addApp", name: "Gmail", url: "https://mail.google.com", service: "gmail", workspace: "new:Work", shareWith: null },
    { type: "addApp", name: "", url: "a.com", service: null, workspace: "new:Work", shareWith: null },
  ]);
});
```

2. Create `src/ui/AddApp.svelte` with exactly this content:

```svelte
<script lang="ts">
  import type { Snapshot } from "../contracts/ipc";
  import { findServices, groups, looksLikeAddress, type Service } from "../lib/catalog";
  import { shell } from "../lib/shell.svelte";
  import { hostOf } from "../lib/words";
  import Icon from "./Icon.svelte";
  import Tile from "./Tile.svelte";

  let { snap }: { snap: Snapshot } = $props();
  let text = $state("");
  let service = $state<string | null>(null);
  let name = $state("");
  let url = $state("");
  let chosen = $state(false);
  let workspace = $state("");
  let newName = $state("");
  let shareWith = $state("");

  const found = $derived(looksLikeAddress(text) ? [] : findServices(text));
  const apps = $derived(snap.workspaces.flatMap((w) => w.apps));
  const target = $derived(workspace || snap.workspaces.find((w) => w.open)?.id || "new");
  const targetName = $derived(target === "new" ? newName.trim() || "Work" : snap.workspaces.find((w) => w.id === target)?.name);

  function pick(s: Service) {
    [service, name, url, chosen] = [s.id, s.name, s.url, true];
  }
  function typed() {
    if (!looksLikeAddress(text)) {
      if (service === null) chosen = false;
      return;
    }
    const full = text.includes("://") ? text.trim() : `https://${text.trim()}`;
    [service, name, url, chosen] = [null, hostOf(full).replace(/^www\./, ""), full, true];
  }
  const add = () =>
    shell.do({
      type: "addApp", name, url, service, shareWith: shareWith || null,
      workspace: target === "new" ? `new:${targetName}` : target,
    });
</script>

<div class="add">
  <div class="catalog">
    <h1>Add an app</h1>
    <label class="search"><Icon name="magnifying-glass" />
      <input bind:value={text} oninput={typed} placeholder="Paste any address, or search the list" aria-label="Address or service"
        onkeydown={(e) => { if (e.key === "Enter" && chosen) void add(); else if (e.key === "Enter" && found.length) pick(found[0]); }} />
    </label>
    <div class="groups">
      {#each groups as g (g)}
        {@const list = found.filter((s) => s.group === g)}
        {#if list.length}
          <div>
            <div class="group-name small soft">{g}</div>
            {#each list as s (s.id)}
              <button class={["service", { on: chosen && service === s.id }]} onclick={() => pick(s)}><Tile name={s.name} service={s.id} /><span>{s.name}</span></button>
            {/each}
          </div>
        {/if}
      {/each}
    </div>
    {#if found.length === 0 && !looksLikeAddress(text)}<p class="soft">Not in the list. Paste its address instead.</p>{/if}
  </div>
  {#if chosen}
    <aside class="panel" aria-label="New app">
      <div class="panel-part" style="padding-top:26px">
        <div class="line" style="align-items:center"><Tile {name} {service} /><span class="strong cut">{name}</span></div>
        <label class="field">Name<input bind:value={name} /></label>
        <label class="field">Opens at<input bind:value={url} /></label>
        <label class="field">Workspace
          <select value={target} onchange={(e) => (workspace = e.currentTarget.value)}>
            {#each snap.workspaces as w (w.id)}<option value={w.id}>{w.name}</option>{/each}
            <option value="new">New workspace</option>
          </select>
        </label>
        {#if target === "new"}<label class="field">Workspace name<input bind:value={newName} placeholder="Work" /></label>{/if}
        {#if apps.length}
          <label class="field">Sign-in
            <select bind:value={shareWith}>
              <option value="">New, kept apart from other apps</option>
              {#each apps as a (a.id)}<option value={a.id}>Same as {a.name}</option>{/each}
            </select>
          </label>
        {/if}
        <div class="small soft">To use two accounts, add the app twice. Each copy keeps its own sign-in.</div>
        <button class="button primary" style="align-self:flex-start" onclick={() => void add()}>Add to {targetName}</button>
      </div>
    </aside>
  {/if}
</div>
```

3. Create `src/ui/FirstRun.svelte` with exactly this content:

```svelte
<script lang="ts">
  import { looksLikeAddress, services } from "../lib/catalog";
  import { shell } from "../lib/shell.svelte";
  import Icon from "./Icon.svelte";
  import Tile from "./Tile.svelte";

  let text = $state("");
  const four = ["slack", "gmail", "whatsapp", "notion"].map((id) => services.find((s) => s.id === id)!);
  const add = (name: string, url: string, service: string | null) =>
    shell.do({ type: "addApp", name, url, service, workspace: "new:Work", shareWith: null });
</script>

<div class="state">
  <h1>Add the first app you never close</h1>
  <p>Paste its address or pick one below. You sign in on the app’s own page, and the sign-in stays on this computer.</p>
  <label class="search"><Icon name="magnifying-glass" />
    <input bind:value={text} placeholder="mail.google.com" aria-label="Address"
      onkeydown={(e) => { if (e.key === "Enter" && looksLikeAddress(text)) void add("", text, null); }} />
  </label>
  <div class="buttons" style="padding-top:0">
    {#each four as s (s.id)}
      <button class="suggestion" onclick={() => void add(s.name, s.url, s.id)}><Tile name={s.name} service={s.id} />{s.name}</button>
    {/each}
    <button class="button plain" style="height:32px" onclick={() => void shell.do({ type: "show", view: "addApp" })}>See the whole list</button>
  </div>
</div>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: pick a service and add it. (test: "pick a service and add it")
- THE SYSTEM SHALL hold this rule: a pasted address goes into a new workspace with a shared sign-in. (test: "a pasted address goes into a new workspace with a shared sign-in")
- THE SYSTEM SHALL hold this rule: first run: one click or one address. (test: "first run: one click or one address")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T042`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T042`

The last line must be `GATE PASS T042`. If it is `GATE FAIL T042 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T042 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T042`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T042: Add the pages for new apps
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
