# T045: Put the interface together

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T045 (build), phase 5 |
| Depends on | T044 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R4, R8, R19 |

**Create:** `tests/app.test.ts`

**Modify:** `src/App.svelte`, `src/main.ts`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T045`):

1. `pnpm exec vitest run tests/app.test.ts` -> exit 0, output contains `3 passed (3)`
2. `pnpm exec vitest run tests/skeleton.test.ts` -> exit 0, output contains `1 passed (1)`
3. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
4. `pnpm build` -> exit 0, output contains `built in`
<!-- END GENERATED SCOPE -->

## Goal

The whole interface runs, with strip, panels, safe close and theme.

## Context

Figma: App / 09 Signed out, 13 Closing safely (drawn in the page area) and 15 Dark.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/app.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import App from "../src/App.svelte";
import { shell } from "../src/lib/shell.svelte";
import { sample, sent } from "./rig";

test("each view shows its page", async () => {
  const heads: [Parameters<typeof sample>[0], string][] = [
    [{ view: "firstRun" }, "Add the first app you never close"],
    [{ view: "addApp" }, "Add an app"],
    [{ view: "settings" }, "Settings"],
    [{ view: "asleep", active: "a6" }, "Figma is asleep"],
    [{ view: "closing", closing: [4, 6] }, "Closing your apps"],
  ];
  render(App);
  for (const [change, head] of heads) {
    shell.snap = sample(change);
    await expect.poll(() => screen.queryAllByRole("heading").map((h) => h.textContent)).toContain(head);
  }
  expect(screen.getByText("Saving sign-ins. 4 of 6 done.")).toBeTruthy();
});

test("a web page leaves the page area empty", () => {
  shell.snap = sample();
  render(App);
  expect(document.querySelector("main")?.textContent?.trim()).toBe("");
});

test("strips, panels, errors and theme", async () => {
  shell.snap = sample({ strip: { kind: "signedOut", value: new Date(2026, 11, 18, 9, 12).getTime() }, active: "a7", panel: "app", error: "Oops" });
  shell.snap.settings.theme = "dark";
  render(App);
  expect(screen.getByText("Ops board signed you out at 9:12. Sign in below. Your other apps are not affected.")).toBeTruthy();
  expect(screen.getByRole("complementary", { name: "App settings" })).toBeTruthy();
  expect(screen.getByRole("alert").textContent).toBe("Oops");
  expect(document.documentElement.dataset.theme).toBe("dark");
  await userEvent.click(screen.getByRole("button", { name: "Hide this message" }));
  expect(sent).toEqual([{ type: "dismissStrip" }]);
});
```

2. Replace the content of `src/App.svelte` with exactly this content:

```svelte
<script lang="ts">
  import { shell } from "./lib/shell.svelte";
  import { clock } from "./lib/words";
  import AddApp from "./ui/AddApp.svelte";
  import AppPanel from "./ui/AppPanel.svelte";
  import FirstRun from "./ui/FirstRun.svelte";
  import Icon from "./ui/Icon.svelte";
  import LaterPanel from "./ui/LaterPanel.svelte";
  import QuietPanel from "./ui/QuietPanel.svelte";
  import Settings from "./ui/Settings.svelte";
  import Sidebar from "./ui/Sidebar.svelte";
  import StatePage from "./ui/StatePage.svelte";
  import TopBar from "./ui/TopBar.svelte";

  const snap = $derived(shell.snap);
  const app = $derived(snap?.workspaces.flatMap((w) => w.apps).find((a) => a.id === snap.active));

  $effect(() => {
    document.documentElement.dataset.theme = snap?.settings.theme ?? "system";
  });
</script>

{#if snap}
  <div class={["window", { rail: snap.settings.rail }]}>
    <Sidebar {snap} />
    <div class="main">
      <TopBar {snap} />
      {#if snap.strip}
        <div class="strip" role="status">
          <span class="grow cut">
            {#if snap.strip.kind === "offline"}You are offline. Your apps will catch up when the connection returns.
            {:else}{app?.name} signed you out at {clock(snap.strip.value)}. Sign in below. Your other apps are not affected.{/if}
          </span>
          {#if snap.strip.kind === "signedOut"}
            <button class="icon-button" aria-label="Hide this message" onclick={() => void shell.do({ type: "dismissStrip" })}><Icon name="x" /></button>
          {/if}
        </div>
      {/if}
      <div class="below">
        <main class="page">
          {#if snap.view === "firstRun"}<FirstRun />
          {:else if snap.view === "addApp"}<AddApp {snap} />
          {:else if snap.view === "settings"}<Settings {snap} />
          {:else if snap.view === "closing" && snap.closing}
            <div class="closing"><div class="card" role="status">
              <h2>Closing your apps</h2>
              <div class="small soft">Saving sign-ins. {snap.closing[0]} of {snap.closing[1]} done.</div>
              <div class="bar"><div style:width="{(100 * snap.closing[0]) / snap.closing[1]}%"></div></div>
              <button class="button plain" onclick={() => void shell.do({ type: "quitNow" })}>Close now</button>
            </div></div>
          {:else if snap.view !== "page" && app}<StatePage {snap} {app} />{/if}
        </main>
        {#if snap.panel === "later"}<LaterPanel {snap} />
        {:else if snap.panel === "quiet"}<QuietPanel {snap} />
        {:else if snap.panel === "app" && app}{#key app.id}<AppPanel {snap} {app} />{/key}{/if}
      </div>
    </div>
    {#if snap.error}<div class="toast" role="alert">{snap.error}</div>{/if}
  </div>
{/if}
```

3. Replace the content of `src/main.ts` with exactly this content:

```ts
import "@fontsource-variable/schibsted-grotesk";
import "@fontsource/spline-sans-mono/400.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { shell } from "./lib/shell.svelte";
import "./ui.css";

mount(App, { target: document.getElementById("app")! });
void shell.start();
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: each view shows its page. (test: "each view shows its page")
- THE SYSTEM SHALL hold this rule: a web page leaves the page area empty. (test: "a web page leaves the page area empty")
- THE SYSTEM SHALL hold this rule: strips, panels, errors and theme. (test: "strips, panels, errors and theme")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T045`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T045`

The last line must be `GATE PASS T045`. If it is `GATE FAIL T045 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T045 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not write CSS. Every class you need is in `src/ui.css`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T045`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T045: Put the interface together
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```
