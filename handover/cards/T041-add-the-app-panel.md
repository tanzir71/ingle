# T041: Add the app panel

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T041 (build), phase 5 |
| Depends on | T040 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R2, R14 |

**Create:** `src/ui/AppPanel.svelte`, `tests/app-panel.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T041`):

1. `pnpm exec vitest run tests/app-panel.test.ts` -> exit 0, output contains `1 passed (1)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

Name, address, workspace, sign-in and switches of one app can be changed.

## Context

Figma: App / 05 App panel. Anything that deletes data asks first.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/app-panel.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import AppPanel from "../src/ui/AppPanel.svelte";
import { sample, sent } from "./rig";

test("App panel edits one thing at a time and asks before it deletes", async () => {
  const snap = sample();
  const gmail = snap.workspaces[0].apps[2];
  render(AppPanel, { snap, app: gmail });
  await userEvent.click(screen.getByLabelText("Notifications"));
  expect(sent[0]).toEqual({
    type: "editApp", id: "a3", name: "Gmail", url: "https://mail.google.com/", workspace: "w1", shareWith: "a9",
    notifications: false, showCount: true, keepAwake: false,
  });
  await userEvent.click(screen.getByRole("button", { name: "Remove app" }));
  await expect.poll(() => sent.at(-1)).toEqual({ type: "removeApp", id: "a3" });
});
```

2. Create `src/ui/AppPanel.svelte` with exactly this content:

```svelte
<script lang="ts">
  import { ask } from "@tauri-apps/plugin-dialog";
  import type { AppView, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";
  import Icon from "./Icon.svelte";

  let { snap, app }: { snap: Snapshot; app: AppView } = $props();
  const workspace = $derived(snap.workspaces.find((w) => w.apps.some((a) => a.id === app.id))!);
  const others = $derived(snap.workspaces.flatMap((w) => w.apps).filter((a) => a.id !== app.id));

  type Change = Partial<{ name: string; url: string; workspace: string; shareWith: string | null; notifications: boolean; showCount: boolean; keepAwake: boolean }>;
  function edit(change: Change) {
    void shell.do({
      type: "editApp", id: app.id, name: app.name, url: app.url, workspace: workspace.id,
      shareWith: app.sharesWith[0] ?? null, notifications: app.notifications, showCount: app.showCount,
      keepAwake: app.keepAwake, ...change,
    });
  }
  async function share(id: string) {
    const ok = await ask(`${app.name} will close and open again. You may need to sign in.`, { title: "Change the sign-in?", okLabel: "Change", cancelLabel: "Keep" });
    if (ok) edit({ shareWith: id || null });
  }
  async function signOut() {
    const more = app.sharesWith.length ? " The apps that share this sign-in are signed out too." : "";
    const ok = await ask(`This deletes everything ${app.name} stored on this computer.${more}`, { title: `Sign out of ${app.name}?`, okLabel: "Sign out", cancelLabel: "Keep" });
    if (ok) await shell.do({ type: "signOut", id: app.id });
  }
  async function remove() {
    const ok = await ask(`This also deletes its sign-in and its saved pages.`, { title: `Remove ${app.name}?`, okLabel: "Remove", cancelLabel: "Keep" });
    if (!ok) return;
    await shell.do({ type: "panel", panel: null });
    await shell.do({ type: "removeApp", id: app.id });
  }
</script>

<aside class="panel" aria-label="App settings">
  <div class="panel-head">
    <span class="grow cut">{app.name}</span>
    <button class="icon-button" aria-label="Close" onclick={() => void shell.togglePanel("app")}><Icon name="x" /></button>
  </div>
  <div class="panel-part" style="padding-top:4px">
    <label class="field">Name<input value={app.name} onchange={(e) => edit({ name: e.currentTarget.value })} /></label>
    <label class="field">Opens at<input value={app.url} onchange={(e) => edit({ url: e.currentTarget.value })} /></label>
    <label class="field">Workspace
      <select value={workspace.id} onchange={(e) => edit({ workspace: e.currentTarget.value })}>
        {#each snap.workspaces as w (w.id)}<option value={w.id}>{w.name}</option>{/each}
      </select>
    </label>
    <label class="field">Sign-in
      <select value={app.sharesWith[0] ?? ""} onchange={(e) => void share(e.currentTarget.value)}>
        <option value="">Its own, shared with no app</option>
        {#each others as o (o.id)}<option value={o.id}>Same as {o.name}</option>{/each}
      </select>
    </label>
  </div>
  <div class="panel-part">
    <label class="line"><span class="grow">Notifications</span>
      <input class="switch" type="checkbox" checked={app.notifications} onchange={(e) => edit({ notifications: e.currentTarget.checked })} /></label>
    <label class="line"><span class="grow">Show unread count</span>
      <input class="switch" type="checkbox" checked={app.showCount} onchange={(e) => edit({ showCount: e.currentTarget.checked })} /></label>
  </div>
  <div class="panel-part" style="gap:2px;padding:12px 8px">
    <button class="button plain" onclick={() => void shell.do({ type: "sleep", id: app.id })}>Put to sleep now</button>
    <button class="button plain" onclick={() => void signOut()}>Sign out and clear its data</button>
    <button class="button plain alert" onclick={() => void remove()}>Remove app</button>
  </div>
</aside>
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: App panel edits one thing at a time and asks before it deletes. (test: "App panel edits one thing at a time and asks before it deletes")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T041`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T041`

The last line must be `GATE PASS T041`. If it is `GATE FAIL T041 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T041 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T041`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T041: Add the app panel
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
