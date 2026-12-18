<script lang="ts">
  import { ICONS, type IconName } from "../assets/icons";
  let { name }: { name: IconName } = $props();
</script>

<svg class="icon" viewBox="0 0 256 256" aria-hidden="true"><path d={ICONS[name]} /></svg>
