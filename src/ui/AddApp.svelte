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
