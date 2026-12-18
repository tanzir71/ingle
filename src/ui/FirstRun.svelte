<script lang="ts">
  import { looksLikeAddress, services } from "../lib/catalog";
  import { shell } from "../lib/shell.svelte";
  import Icon from "./Icon.svelte";
  import Tile from "./Tile.svelte";

  let text = $state("");
  const four = ["slack", "gmail", "whatsapp", "notion"].map((id) => services.find((s) => s.id === id)!);
  const add = (name: string, url: string, service: string | null) =>
    shell.do({ type: "addApp", name, url, service, workspace: "new:Work", shareWith: null });
</script>

<div class="state first-run">
  <h1>Add the first app you never close</h1>
  <p>Paste its address or pick one below. You sign in on the app’s own page, and the sign-in stays on this computer.</p>
  <label class="search"><Icon name="magnifying-glass" />
    <input bind:value={text} placeholder="mail.google.com" aria-label="Address"
      onkeydown={(e) => { if (e.key === "Enter" && looksLikeAddress(text)) void add("", text, null); }} />
  </label>
  <div class="buttons" style="padding-top:0">
    {#each four as s (s.id)}
      <button class="suggestion" onclick={() => void add(s.name, s.url, s.id)}><Tile name={s.name} service={s.id} />{s.name}</button>
    {/each}
    <button class="button plain" style="height:32px" onclick={() => void shell.do({ type: "show", view: "addApp" })}>See the whole list</button>
  </div>
</div>
