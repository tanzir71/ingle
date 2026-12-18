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
  let dismissed = $state<string | null>(null);
  $effect(() => {
    if (!snap?.error) dismissed = null;
  });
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
          {:else if snap.view === "addApp"}{#key snap.workspaces.find((w) => w.open)?.id}<AddApp {snap} />{/key}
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
    {#if snap.error && snap.error !== dismissed}
      <div class="toast" role="alert">
        <span class="grow">{snap.error}</span>
        <button class="icon-button" aria-label="Dismiss error" onclick={() => (dismissed = snap.error)}><Icon name="x" /></button>
      </div>
    {/if}
  </div>
{/if}
