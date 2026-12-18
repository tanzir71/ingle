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
  aria-label={[app.name, app.status.kind === "count" ? app.status.value + " unread" : app.status.kind === "dot" ? "new" : word].filter(Boolean).join(", ")}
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
