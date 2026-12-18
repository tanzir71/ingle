<script lang="ts">
  import { ask } from "@tauri-apps/plugin-dialog";
  import type { AppView, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";
  import Extensions from "./Extensions.svelte";
  import Icon from "./Icon.svelte";

  let { snap, app }: { snap: Snapshot; app: AppView } = $props();
  const workspace = $derived(snap.workspaces.find((w) => w.apps.some((a) => a.id === app.id))!);
  const others = $derived(snap.workspaces.flatMap((w) => w.apps).filter((a) => a.id !== app.id));

  type Change = Partial<{ name: string; url: string; workspace: string; shareWith: string | null; notifications: boolean; showCount: boolean; keepAwake: boolean }>;
  function edit(change: Change) {
    void shell.do({
      type: "editApp", id: app.id, name: app.name, url: app.url, workspace: workspace.id,
      shareWith: app.sharesWith[0] ?? null, notifications: app.notifications, showCount: app.showCount,
      keepAwake: app.keepAwake, ...change,
    });
  }
  async function share(id: string) {
    const ok = await ask(`${app.name} will close and open again. You may need to sign in.`, { title: "Change the sign-in?", okLabel: "Change", cancelLabel: "Keep" });
    if (ok) edit({ shareWith: id || null });
  }
  async function signOut() {
    const more = app.sharesWith.length ? " The apps that share this sign-in are signed out too." : "";
    const ok = await ask(`This deletes everything ${app.name} stored on this computer.${more}`, { title: `Sign out of ${app.name}?`, okLabel: "Sign out", cancelLabel: "Keep" });
    if (ok) await shell.do({ type: "signOut", id: app.id });
  }
  async function remove() {
    const ok = await ask(`This also deletes its sign-in and its saved pages.`, { title: `Remove ${app.name}?`, okLabel: "Remove", cancelLabel: "Keep" });
    if (!ok) return;
    await shell.do({ type: "panel", panel: null });
    await shell.do({ type: "removeApp", id: app.id });
  }
</script>

<aside class="panel" aria-label="App settings">
  <div class="panel-head">
    <span class="grow cut">{app.name}</span>
    <button class="icon-button" aria-label="Close" onclick={() => void shell.togglePanel("app")}><Icon name="x" /></button>
  </div>
  <div class="panel-part app-fields">
    <label class="field">Name<input value={app.name} onchange={(e) => edit({ name: e.currentTarget.value })} /></label>
    <label class="field">Opens at<input value={app.url} onchange={(e) => edit({ url: e.currentTarget.value })} /></label>
    <label class="field">Workspace
      <select value={workspace.id} onchange={(e) => edit({ workspace: e.currentTarget.value })}>
        {#each snap.workspaces as w (w.id)}<option value={w.id}>{w.name}</option>{/each}
      </select>
    </label>
    <label class="field">Sign-in
      <select value={app.sharesWith[0] ?? ""} onchange={(e) => void share(e.currentTarget.value)}>
        <option value="">Its own, shared with no app</option>
        {#each others as o (o.id)}<option value={o.id}>Same as {o.name}</option>{/each}
      </select>
    </label>
  </div>
  <div class="panel-part switches">
    <label class="line"><span class="grow">Notifications</span>
      <input class="switch" type="checkbox" checked={app.notifications} onchange={(e) => edit({ notifications: e.currentTarget.checked })} /></label>
    <label class="line"><span class="grow">Show unread count</span>
      <input class="switch" type="checkbox" checked={app.showCount} onchange={(e) => edit({ showCount: e.currentTarget.checked })} /></label>
  </div>
  <div class="panel-part" style="gap:2px;padding:12px 8px">
    <button class="button plain" onclick={() => void shell.do({ type: app.status.kind === "asleep" ? "wake" : "sleep", id: app.id })}>{app.status.kind === "asleep" ? "Wake now" : "Put to sleep now"}</button>
    <button class="button plain" onclick={() => void signOut()}>Sign out and clear its data</button>
    <button class="button plain alert" onclick={() => void remove()}>Remove app</button>
  </div>
  {#if navigator.userAgent.includes("Windows") && app.status.kind !== "asleep" && app.status.kind !== "stopped"}
    {#key JSON.stringify([app.id, app.sharesWith])}
      <Extensions appId={app.id} shared={others.filter((a) => app.sharesWith.includes(a.id)).map((a) => a.name)} />
    {/key}
  {/if}
</aside>
