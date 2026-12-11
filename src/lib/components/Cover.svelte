<script lang="ts">
  // Cover Art: a Local File's (by path) or a Spotify picture (by url).
  // Shows the Placeholder Tile when there is none.
  import { coverUrl } from "$lib/state.svelte";
  import Icon from "./Icon.svelte";

  let {
    path = null,
    url = null,
    size = 48,
    radius = 6,
    round = false,
  }: {
    path?: string | null;
    url?: string | null;
    size?: number;
    radius?: number;
    round?: boolean;
  } = $props();

  const src = $derived(url ?? (path ? coverUrl(path, size) : null));
  let failed = $state(false);
  $effect(() => {
    src;
    failed = false;
  });
  const r = $derived(round ? "50%" : `calc(${radius}px * var(--r, 1))`);
</script>

{#if src && !failed}
  <img
    {src}
    alt=""
    loading="lazy"
    decoding="async"
    style="width:{size}px;height:{size}px;border-radius:{r}"
    onerror={() => (failed = true)} />
{:else}
  <div class="tile" style="width:{size}px;height:{size}px;border-radius:{r}">
    <Icon name="music" size={Math.round(size * 0.4)} />
  </div>
{/if}

<style>
  img {
    object-fit: cover;
    flex-shrink: 0;
    display: block;
    background: var(--panel-2);
  }
  .tile {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--panel-2);
    color: var(--muted);
  }
</style>
