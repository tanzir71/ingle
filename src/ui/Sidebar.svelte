<script lang="ts">
  import type { Snapshot, WorkspaceView } from "../contracts/ipc";
  import { appItems, popup, workspaceItems } from "../lib/menus";
  import { shell } from "../lib/shell.svelte";
  import AppRow from "./AppRow.svelte";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  let renaming = $state<string | null>(null);

  const several = $derived(snap.workspaces.length > 1);
  const back = $derived(snap.later.some((i) => i.isBack));

  function appMenu(w: WorkspaceView, index: number) {
    const app = w.apps[index];
    void popup(appItems(app, index, w.apps.length, Date.now()), (a) => void shell.do(a), [
      { text: "App settings", run: () => void openSettings(app.id) },
    ]);
  }
  async function openSettings(id: string) {
    await shell.do({ type: "selectApp", id });
    await shell.do({ type: "panel", panel: "app" });
  }
  function workspaceMenu(w: WorkspaceView) {
    void popup(workspaceItems(snap.workspaces, w), (a) => void shell.do(a), [
      { text: "Rename", run: () => (renaming = w.id) },
    ]);
  }
  function rename(w: WorkspaceView, name: string) {
    renaming = null;
    if (name.trim() && name !== w.name) void shell.do({ type: "renameWorkspace", id: w.id, name });
  }
  function focus(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<nav class="sidebar" aria-label="Apps">
  <div class="list">
    {#each snap.workspaces as w (w.id)}
      {#if renaming === w.id}
        <input class="row workspace" value={w.name} aria-label="Workspace name" use:focus
          onblur={(e) => rename(w, e.currentTarget.value)}
          onkeydown={(e) => {
            if (e.key === "Enter") rename(w, e.currentTarget.value);
            if (e.key === "Escape") renaming = null;
          }} />
      {:else if several || snap.settings.rail}
        <button class={["row workspace", { open: w.open, unread: !w.open && (w.count > 0 || w.dot) }]}
          aria-expanded={w.open}
          onclick={() => (w.open && snap.settings.rail ? workspaceMenu(w) : void shell.do({ type: "openWorkspace", id: w.id }))}
          oncontextmenu={(e) => { e.preventDefault(); workspaceMenu(w); }}>
          <span class="grow cut">{w.name}</span>
          {#if !w.open && w.count > 0}
            <span class="count">{w.count}</span>
          {:else if !w.open && w.dot}
            <span class="dot" role="img" aria-label="new"></span>
          {/if}
        </button>
      {/if}
      {#if w.open}
        {#each w.apps as app, i (app.id)}
          <AppRow {app} selected={app.id === snap.active && !["addApp", "settings", "firstRun"].includes(snap.view)}
            onselect={() => void shell.do({ type: "selectApp", id: app.id })} onmenu={() => appMenu(w, i)} />
        {/each}
      {/if}
    {/each}
  </div>
  <div class="nav">
    {#if snap.view !== "firstRun"}
      <button class={["row nav-row", { on: snap.panel === "later" }]} title="Later" onclick={() => void shell.togglePanel("later")}>
        <Icon name="bookmark-simple" /><span class="grow">Later</span>
        {#if back}
          <span class="count">{snap.later.filter((i) => i.isBack).length}</span>
        {:else if snap.later.length}
          <span class="mono">{snap.later.length}</span>
        {/if}
      </button>
      <button class={["row nav-row", { on: snap.panel === "quiet" }]} title="Quiet" onclick={() => void shell.togglePanel("quiet")}>
        <Icon name="bell" /><span class="grow">Quiet</span>
      </button>
    {/if}
    <button class={["row nav-row", { on: snap.view === "addApp" }]} title="Add app" onclick={() => void shell.do({ type: "show", view: "addApp" })}>
      <Icon name="plus" /><span class="grow">Add app</span>
    </button>
    <button class={["row nav-row", { on: snap.view === "settings" }]} title="Settings" onclick={() => void shell.do({ type: "show", view: "settings" })}>
      <Icon name="gear-six" /><span class="grow">Settings</span>
    </button>
  </div>
</nav>
