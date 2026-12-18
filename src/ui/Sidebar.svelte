<script lang="ts">
  import { tick } from "svelte";
  import type { Snapshot, WorkspaceView } from "../contracts/ipc";
  import { appItems, popup, workspaceItems } from "../lib/menus";
  import { shell } from "../lib/shell.svelte";
  import AppRow from "./AppRow.svelte";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  let editing = $state<WorkspaceView | "new" | null>(null);
  let name = $state("");
  let list: HTMLDivElement;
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
  async function create(name: string) {
    await shell.do({ type: "createWorkspace", name });
    await tick();
    list?.querySelector<HTMLElement>(".workspace-heading.current")?.scrollIntoView?.({ block: "nearest" });
  }
  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!editing || !name.trim()) return;
    if (editing === "new") void create(name.trim());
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
  <div class="list" bind:this={list}>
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
        <button class={["row workspace", { open: w.open, unread: !w.expanded && (w.count > 0 || w.dot) }]}
          title={`${w.expanded ? "Collapse" : "Expand"} ${w.name}${index < 9 ? ` · Go to ${shortcut} ${index + 1}` : ""}`}
          aria-label={w.name + (!w.expanded && w.count ? `, ${w.count} unread` : !w.expanded && w.dot ? ", new" : "")}
          aria-expanded={w.expanded} aria-current={w.open ? "true" : undefined}
          onclick={() => void shell.do({ type: "toggleWorkspace", id: w.id })}
          oncontextmenu={(e) => { e.preventDefault(); workspaceMenu(w); }}>
          <span class="workspace-caret" aria-hidden="true"></span>
          <span class="grow cut">{snap.settings.rail ? Array.from(w.name).slice(0, 2).join("") : w.name}</span>
          {#if !w.expanded && w.count > 0}
            <span class="count">{w.count}</span>
          {:else if !w.expanded && w.dot}
            <span class="dot" aria-hidden="true"></span>
          {/if}
        </button>
        {#if index === 0 && !snap.settings.rail && !editing}
          <button class="new-workspace" aria-label="New workspace" title="New workspace" onclick={() => edit("new")}>
            <Icon name="plus" />
          </button>
        {/if}
      </div>
      {#if w.expanded}
        {#each w.apps as app, i (app.id)}
          <AppRow {app} selected={app.id === snap.active && !["addApp", "settings", "firstRun"].includes(snap.view)}
            onselect={() => void shell.do({ type: "selectApp", id: app.id })} onmenu={() => appMenu(w, i)} />
        {:else}
          <button class="row workspace-add soft" title={`Add app to ${w.name}`} aria-label={`Add app to ${w.name}`}
            onclick={() => void shell.do({ type: "openWorkspace", id: w.id })}>
            <Icon name="plus" /><span class="grow">Add app</span>
          </button>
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
