<script lang="ts">
  import type { Snapshot, WorkspaceView } from "../contracts/ipc";
  import { appItems, popup, workspaceItems } from "../lib/menus";
  import { shell } from "../lib/shell.svelte";
  import AppRow from "./AppRow.svelte";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  let editing = $state<WorkspaceView | "new" | null>(null);
  let name = $state("");
  const shortcut = navigator.userAgent.includes("Mac") ? "⌘ Option" : "Ctrl Alt";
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
      { text: "Rename", run: () => edit(w) },
      { text: "New workspace", run: () => edit("new") },
    ]);
  }
  function edit(target: WorkspaceView | "new") {
    name = target === "new" ? "" : target.name;
    editing = target;
  }
  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!editing || !name.trim()) return;
    if (editing === "new") void shell.do({ type: "createWorkspace", name: name.trim() });
    else void shell.do({ type: "renameWorkspace", id: editing.id, name: name.trim() });
    editing = null;
  }
  function focus(node: HTMLInputElement) {
    node.scrollIntoView?.({ block: "nearest" });
    node.focus();
    node.select();
  }
</script>

<nav class="sidebar" aria-label="Apps">
  <div class="list">
    {#if editing}
      <form class="workspace-editor" onsubmit={submit}>
        <input aria-label="Workspace name" placeholder="Name" use:focus bind:value={name}
          onkeydown={(e) => { if (e.key === "Escape") editing = null; }} />
        <button class="button plain" disabled={!name.trim()}>{editing === "new" ? "Create" : "Save"}</button>
        <button class="icon-button" type="button" aria-label="Cancel" onclick={() => (editing = null)}><Icon name="x" /></button>
      </form>
    {/if}
    {#each snap.workspaces as w, index (w.id)}
      <div class={["workspace-heading", { current: w.open }]}>
        <button class={["row workspace", { open: w.open, unread: !w.open && (w.count > 0 || w.dot) }]}
          title={index < 9 ? `${w.name} · ${shortcut} ${index + 1}` : w.name}
          aria-expanded={w.open} aria-haspopup={snap.settings.rail ? "menu" : undefined}
          onclick={() => (w.open && snap.settings.rail ? workspaceMenu(w) : void shell.do({ type: "openWorkspace", id: w.id }))}
          oncontextmenu={(e) => { e.preventDefault(); workspaceMenu(w); }}>
          <span class="grow cut">{w.name}</span>
          {#if !w.open && w.count > 0}
            <span class="count">{w.count}</span>
          {:else if !w.open && w.dot}
            <span class="dot" role="img" aria-label="new"></span>
          {/if}
        </button>
        {#if w.open && !snap.settings.rail && !editing}
          <button class="new-workspace" aria-label="New workspace" title="New workspace" onclick={() => edit("new")}>
            <Icon name="plus" />
          </button>
        {/if}
      </div>
      {#if w.open}
        {#each w.apps as app, i (app.id)}
          <AppRow {app} selected={app.id === snap.active && !["addApp", "settings", "firstRun"].includes(snap.view)}
            onselect={() => void shell.do({ type: "selectApp", id: app.id })} onmenu={() => appMenu(w, i)} />
        {/each}
      {/if}
    {/each}
    {#if !editing && (snap.settings.rail || !snap.workspaces.length)}
      <button class="row empty-workspace soft" aria-label="New workspace" title="New workspace" onclick={() => edit("new")}>
        <span class="grow">New workspace</span><Icon name="plus" />
      </button>
    {/if}
  </div>
  <div class="nav">
    {#if snap.view !== "firstRun"}
      <button class={["row nav-row", { on: snap.panel === "later" }]} title="Later" aria-label="Later, {snap.later.length} saved" onclick={() => void shell.togglePanel("later")}>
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
