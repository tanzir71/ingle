<script lang="ts">
  import { open, save } from "@tauri-apps/plugin-dialog";
  import type { Settings, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";

  let { snap }: { snap: Snapshot } = $props();
  const s = $derived(snap.settings);
  const set = (change: Partial<Settings>) => shell.do({ type: "setSettings", settings: { ...s, ...change } });
  const mac = navigator.userAgent.includes("Mac");
  const main = mac ? "⌘" : "Ctrl";
  const keys = [
    ["Go to anything", `${main} T`],
    ["Save page for later", `${main} Shift S`],
    ["Next or previous app", "Ctrl Tab, Ctrl Shift Tab"],
    ["Switch workspace", `${main} ${mac ? "Option" : "Alt"} 1 to 9`],
  ];
  const filters = [{ name: "Ingle setup", extensions: ["json"] }];
  async function exportSetup() {
    const path = await save({ defaultPath: "ingle-setup.json", filters });
    if (path) await shell.do({ type: "exportSetup", path });
  }
  async function importSetup() {
    const path = await open({ multiple: false, filters });
    if (path) await shell.do({ type: "importSetup", path });
  }
</script>

{#snippet toggle(label: string, detail: string, key: "openAtLogin" | "reopenApps" | "keepShortCookies" | "safeClose" | "rail")}
  <label class="setting">
    <span class="grow">{label}{#if detail}<br /><span class="small soft">{detail}</span>{/if}</span>
    <input class="switch" type="checkbox" checked={s[key]} onchange={(e) => void set({ [key]: e.currentTarget.checked })} />
  </label>
{/snippet}

<div class="settings">
  <h1>Settings</h1>
  <section><h2>Start and close</h2><div class="grow">
    {@render toggle("Open Ingle when I sign in to this computer", "", "openAtLogin")}
    {@render toggle("Open the apps I had open last time", "", "reopenApps")}
    <label class="setting"><span class="grow">Closing the window<br /><span class="small soft">Keep running so alerts still arrive</span></span>
      <select class="pick" value={s.closeToTray ? "tray" : "quit"} onchange={(e) => void set({ closeToTray: e.currentTarget.value === "tray" })}>
        <option value="tray">Keep in tray</option><option value="quit">Quit Ingle</option>
      </select></label>
  </div></section>
  <section><h2>Sign-ins</h2><div class="grow">
    {@render toggle("Keep sign-ins that websites drop on close", "Saves short-lived cookies, encrypted with a key in your system keychain", "keepShortCookies")}
    {@render toggle("Close apps safely before quitting", "Gives each app up to 3 seconds to save your sign-in", "safeClose")}
  </div></section>
  <section><h2>Links</h2><div class="grow">
    <label class="setting"><span class="grow">Links to other sites</span>
      <select class="pick" value={s.linksInBrowser ? "browser" : "here"} onchange={(e) => void set({ linksInBrowser: e.currentTarget.value === "browser" })}>
        <option value="browser">Open in my browser</option><option value="here">Open in a small window</option>
      </select></label>
  </div></section>
  <section><h2>Look</h2><div class="grow">
    <label class="setting"><span class="grow">Theme</span>
      <select class="pick" value={s.theme} onchange={(e) => void set({ theme: e.currentTarget.value as Settings["theme"] })}>
        <option value="system">Same as system</option><option value="light">Light</option><option value="dark">Dark</option>
      </select></label>
    {@render toggle("Show the sidebar as icons only", "", "rail")}
  </div></section>
  <section><h2>Shortcuts</h2><div class="grow">
    {#each keys as [label, key] (label)}<div class="setting"><span class="grow">{label}</span><span class="mono">{key}</span></div>{/each}
  </div></section>
  <section><h2>Your setup</h2><div class="grow">
    <div class="setting"><span class="grow">Apps, workspaces and saved pages<br /><span class="small soft">Excludes cookies, URL queries and fragments. Review before sharing.</span></span>
      <div class="buttons"><button class="button secondary" onclick={() => void importSetup()}>Import</button><button class="button secondary" onclick={() => void exportSetup()}>Export</button></div></div>
  </div></section>
  <section><h2>About</h2><div class="grow">
    <div class="setting"><span class="grow">Ingle 0.1.0<br /><span class="small soft">Apache-2.0, source at github.com/tanzir71/ingle</span></span>
      <button class="button secondary" onclick={() => void navigator.clipboard.writeText(`Ingle 0.1.0\n${navigator.userAgent}`)}>Copy details</button></div>
  </div></section>
</div>
