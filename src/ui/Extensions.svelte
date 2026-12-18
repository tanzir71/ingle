<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";

  type Extension = { id: string; name: string; enabled: boolean };
  type Operation = { type: "list" } | { type: "add"; path: string } | { type: "remove"; id: string };

  let { appId, shared }: { appId: string; shared: string[] } = $props();
  let expanded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let changed = $state(false);
  let installed = $state<Extension[]>([]);
  const scope = $derived(shared.length ? `Also applies to ${shared.join(", ")} because they share this sign-in.` : "Only for this sign-in.");

  const request = (operation: Operation) => invoke<Extension[]>("browser_extensions", { appId, operation });

  async function manage(action: "list" | "add" | "remove", item?: Extension) {
    if (busy) return;
    busy = true;
    error = "";
    try {
      if (action === "add") {
        const path = await open({ directory: true, multiple: false, title: "Choose the folder containing manifest.json" });
        if (!path) return;
        const ok = await ask(`Only load extensions you trust. An extension may read or change pages and access your sign-in. ${scope}\n\n${path}`, {
          title: "Load unpacked extension?", okLabel: "Load extension", cancelLabel: "Cancel",
        });
        if (!ok) return;
        await request({ type: "add", path });
        changed = true;
      } else if (action === "remove" && item) {
        const ok = await ask(`Remove ${item.name}? ${scope}`, { title: "Remove extension", okLabel: "Remove", cancelLabel: "Cancel" });
        if (!ok) return;
        await request({ type: "remove", id: item.id });
        changed = true;
      }
      installed = await request({ type: "list" });
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="panel-part extensions">
  <button class="button plain" aria-expanded={expanded} onclick={() => {
    expanded = !expanded;
    if (expanded) void manage("list");
  }}>
    <span class="grow">Browser extensions</span>
    <span class="caret" aria-hidden="true"></span>
  </button>
  {#if expanded}
    <div class="extension-list" aria-busy={busy}>
      <span class="small soft">{scope}</span>
      {#each installed as item (item.id)}
        <div class="line">
          <span class="grow cut" title={item.name}>{item.name}{item.enabled ? "" : " (disabled)"}</span>
          <button class="icon-button" aria-label="Remove {item.name}" title="Remove" disabled={busy} onclick={() => void manage("remove", item)}><Icon name="x" /></button>
        </div>
      {/each}
      <button class="button secondary" disabled={busy} onclick={() => void manage("add")}>Load unpacked extension</button>
      <span class="small soft">Choose a Chrome extension folder containing manifest.json and keep it in place.</span>
      {#if busy}<span class="small soft" role="status">Checking extensions…</span>{/if}
      {#if changed}<span class="small soft" role="status">Reload open pages to apply changes.</span>{/if}
      {#if error}<span class="small alert" role="alert">{error}</span>{/if}
    </div>
  {/if}
</div>
