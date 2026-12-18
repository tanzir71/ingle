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
