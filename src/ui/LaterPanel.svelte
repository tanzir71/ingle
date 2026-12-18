<script lang="ts">
  import type { SavedView, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";
  import { dueWord, laterOptions } from "../lib/words";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  const app = $derived(snap.workspaces.flatMap((w) => w.apps).find((a) => a.id === snap.active));
  const parts = $derived([
    { label: "Back now", items: snap.later.filter((i) => i.isBack) },
    { label: "Coming back", items: snap.later.filter((i) => !i.isBack && i.due !== null) },
    { label: "No date", items: snap.later.filter((i) => i.due === null) },
  ].filter((p) => p.items.length));

  async function save(due: number | null) {
    shell.saving = false;
    await shell.do({ type: "saveLater", due });
  }
  const right = (i: SavedView) => (i.due === null ? "" : dueWord(i.due, shell.now));
</script>

<aside class="panel" aria-label="Later">
  <div class="panel-head">
    <span class="grow">Later</span>
    <button class="icon-button" aria-label="Close" onclick={() => void shell.togglePanel("later")}><Icon name="x" /></button>
  </div>
  {#if shell.saving && app}
    <div class="save-box">
      <div class="top">
        <div class="strong cut">{snap.title || app.name}</div>
        <div class="small soft">Saved from {app.name}. Bring it back:</div>
      </div>
      {#each laterOptions(shell.now) as o (o.label)}
        <button class="option" onclick={() => void save(o.at)}><span class="grow">{o.label}</span><span class="small soft">{o.detail}</span></button>
      {/each}
    </div>
  {:else if parts.length === 0}
    <p class="panel-label">Nothing saved. Press the bookmark to keep the page you are on.</p>
  {/if}
  {#each parts as part (part.label)}
    <div class="panel-label">{part.label}</div>
    {#each part.items as i (i.id)}
      <div class="saved">
        <button class="grow" onclick={() => void shell.do({ type: "openSaved", id: i.id })}>
          <div class="strong cut" title={i.title}>{i.title}</div>
          <div class="small soft">{i.appName}</div>
        </button>
        <span class="small soft due">{right(i)}</span>
        <button class="icon-button" aria-label="Remove {i.title}" onclick={() => void shell.do({ type: "removeSaved", id: i.id })}><Icon name="x" /></button>
      </div>
    {/each}
  {/each}
</aside>
