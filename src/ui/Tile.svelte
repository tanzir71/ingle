<script lang="ts">
  import { letterOf, tintOf } from "../lib/catalog";
  let { name, service }: { name: string; service: string | null } = $props();
</script>

<span class="tile" style:background="var(--tile-{tintOf(service, name)})" aria-hidden="true">{letterOf(name)}</span>
