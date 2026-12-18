<script lang="ts">
  import type { Scope, Snapshot } from "../contracts/ipc";
  import { shell } from "../lib/shell.svelte";
  import { dueWord, quietOptions } from "../lib/words";
  import Icon from "./Icon.svelte";

  let { snap }: { snap: Snapshot } = $props();
  const app = $derived(snap.workspaces.flatMap((w) => w.apps).find((a) => a.id === snap.active));
  const work = $derived(snap.workspaces.find((w) => w.open));
  const who = $derived([
    ...(app ? [{ label: app.name, scope: { kind: "app", id: app.id } as Scope }] : []),
    ...(work ? [{ label: `Everything in ${work.name}`, scope: { kind: "workspace", id: work.id } as Scope }] : []),
    { label: "All apps", scope: { kind: "all" } as Scope },
  ]);
  const times = $derived(quietOptions(shell.now));
  let whoAt = $state(0);
  let timeAt = $state(1);

  const start = () => shell.do({ type: "startQuiet", scope: who[Math.min(whoAt, who.length - 1)].scope, until: times[timeAt].at });
  const until = (ms: number | null) => (ms === null ? "Until you turn it off" : `Until ${dueWord(ms, shell.now)}`);
</script>

<aside class="panel" aria-label="Quiet">
  <div class="panel-head">
    <span class="grow">Quiet</span>
    <button class="icon-button" aria-label="Close" onclick={() => void shell.togglePanel("quiet")}><Icon name="x" /></button>
  </div>
  <div class="panel-label quiet-intro">Sounds and pop-ups stop. Counts keep updating.</div>
  <div class="panel-label">Who</div>
  {#each who as w, i (w.label)}
    <label class="choice"><input type="radio" name="who" value={i} bind:group={whoAt} /><span class="grow cut">{w.label}</span></label>
  {/each}
  <div class="panel-label duration">How long</div>
  {#each times as t, i (t.label)}
    <label class="choice"><input type="radio" name="time" value={i} bind:group={timeAt} /><span class="grow">{t.label}</span><span class="small soft">{t.detail}</span></label>
  {/each}
  <div class="panel-part quiet-action"><button class="button primary" style="align-self:flex-start" onclick={() => void start()}>Start quiet</button></div>
  {#if snap.quiet.length}
    <div class="panel-part">
      {#each snap.quiet as q (JSON.stringify(q.scope))}
        <div class="line">
          <div class="grow"><span class="strong">{q.name}</span><span class="small soft">{until(q.until)}</span></div>
          <button class="button plain" onclick={() => void shell.do({ type: "endQuiet", scope: q.scope })}>End</button>
        </div>
      {/each}
    </div>
  {/if}
</aside>
