<script lang="ts" module>
  export interface Card {
    key: string;
    title: string;
    subtitle: string;
    coverPath?: string | null;
    coverUrl?: string | null;
    open: () => void;
  }
</script>

<script lang="ts">
  // A wrapping grid of cards (albums, artists, songs) with Cover Art on top.
  import Cover from "./Cover.svelte";

  let { cards, round = false, limit = 0 }: { cards: Card[]; round?: boolean; limit?: number } = $props();
  const shown = $derived(limit > 0 ? cards.slice(0, limit) : cards);
</script>

<div class="grid">
  {#each shown as c (c.key)}
    <button class="card" onclick={c.open}>
      <Cover path={c.coverPath} url={c.coverUrl} size={148} radius={8} {round} />
      <span class="title ellipsis" class:center={round}>{c.title}</span>
      <span class="sub ellipsis" class:center={round}>{c.subtitle}</span>
    </button>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(164px, 1fr));
    gap: 8px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    text-align: left;
    min-width: 0;
    align-items: center;
  }
  .card:hover {
    background: var(--hover);
  }
  .title {
    font-weight: 600;
    font-size: 13px;
    width: 100%;
  }
  .sub {
    font-size: 12px;
    color: var(--muted);
    width: 100%;
  }
  .center {
    text-align: center;
  }
</style>
