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
  const signedOut = $derived(snap.view === "page" && (snap.strip?.kind === "signedOut" || app?.status.kind === "signIn"));
  const place = $derived(
    { addApp: "Add an app", settings: "Settings", firstRun: "Type an address" }[snap.view as string] ?? hostOf(snap.url, signedOut),
  );
  const note = $derived.by(() => {
    if (!app || ["addApp", "settings", "firstRun"].includes(snap.view)) return "";
    if (snap.view === "asleep") return "Asleep";
    if (snap.view === "stopped") return "Stopped";
    if (snap.view === "googleRefused") return "Google sign-in";
    const n = app.sharesWith.length;
    return n === 0 ? "Its own sign-in" : `Shares its sign-in with ${n} ${n === 1 ? "app" : "apps"}`;
  });
  const key = navigator.userAgent.includes("Mac") ? "⌘ T" : "Ctrl T";

  // Rust slides the page down by exactly the height of the list.
  $effect(() => {
    if (!shell.commandOpen) {
      query = "";
      at = 0;
    } else if (height > 0) void shell.do({ type: "command", height });
  });

  function open() {
    shell.commandOpen = true;
  }
  async function run(entry: Entry | undefined) {
    if (!entry) return;
    shell.commandOpen = false;
    await shell.do({ type: "command", height: 0 });
    await shell.do(entry.action);
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowDown") at = Math.max(0, Math.min(at + 1, found.length - 1));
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
      <input bind:value={query} use:focus aria-label="Go to" role="combobox" aria-expanded="true" aria-controls="results" aria-activedescendant={found[at] ? `result-${at}` : undefined}
        oninput={() => (at = 0)} onkeydown={keys} onblur={() => void shell.closeCommand()} />
    </div>
  {:else}
    <button class="address" aria-label="Go to anything" onclick={open}>
      <Icon name={snap.url?.startsWith("http:") ? "globe" : "lock-simple"} />
      <span class="cut">{place}</span><span class="grow cut small soft">{note}</span><span class="mono">{key}</span>
    </button>
  {/if}
  <button class="icon-button" aria-label="Save page for later" onclick={() => void shell.save()}><Icon name="bookmark-simple" /></button>
  <button class={["icon-button", { on: snap.panel === "quiet" }]} aria-label="Quiet" onclick={() => void shell.togglePanel("quiet")}><Icon name="bell" /></button>
  <button class={["icon-button", { on: snap.panel === "app" }]} aria-label="App settings" disabled={!app} onclick={() => void shell.togglePanel("app")}><Icon name="dots-three" /></button>
</header>
{#if shell.commandOpen}
  <div class="results" id="results" role="listbox" bind:offsetHeight={height}>
    {#each found as entry, i (entry.key)}
      <button class={["result", { on: i === at }]} id="result-{i}" role="option" aria-selected={i === at} tabindex="-1"
        onpointerdown={(e) => { e.preventDefault(); void run(entry); }}>
        <span class="lead">{#if entry.icon}<Icon name={entry.icon} />{:else}<Tile name={entry.label} service={entry.service} />{/if}</span>
        <span class="cut">{entry.label}</span><span class="grow cut small soft">{entry.detail}</span>
        <span class="small soft">{entry.right}</span>
      </button>
    {/each}
    <div class="hint small soft">{found.length ? "Type an app, a workspace, a saved page or any address." : "Nothing found. Type a full address to open it."}</div>
  </div>
{/if}
