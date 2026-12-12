<script lang="ts">
  // "Play on…": moves Spotify playback to a phone, speaker or this PC.
  import Icon from "./Icon.svelte";
  import { spotify, type SpDevice } from "$lib/spotify.svelte";

  let open = $state(false);
  let loading = $state(false);

  async function toggle(e: MouseEvent) {
    e.stopPropagation();
    open = !open;
    if (open) {
      loading = true;
      await spotify.loadDevices().catch(() => {});
      loading = false;
    }
  }
  function pick(d: SpDevice) {
    open = false;
    if (!d.is_active) spotify.transferTo(d);
  }
</script>

<svelte:window onclick={() => (open = false)} onkeydown={(e) => e.key === "Escape" && (open = false)} />

<div class="wrap">
  <button class="icon-btn" aria-label="Play on another device" title="Play on another device" aria-expanded={open} onclick={toggle}>
    <Icon name="devices" />
  </button>
  {#if open}
    <div class="menu" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={() => {}}>
      <div class="label">Play on</div>
      {#if loading}
        <div class="label">Looking for devices…</div>
      {:else}
        {#each spotify.devices.filter((d) => d.id) as d (d.id)}
          <button role="menuitem" class:active={d.is_active} onclick={() => pick(d)}>
            <span class="ellipsis">{d.name}</span><small>{d.is_active ? "Playing here" : d.type}</small>
          </button>
        {:else}
          <div class="label">No devices found. Open Spotify on your phone or speaker first.</div>
        {/each}
      {/if}
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .menu {
    position: absolute;
    bottom: 44px;
    right: 0;
    z-index: 50;
    width: 250px;
    padding: 6px;
    border-radius: calc(10px * var(--r, 1));
    background: var(--panel-2);
    border: 1px solid var(--line);
    box-shadow: 0 12px 32px var(--shadow);
    display: flex;
    flex-direction: column;
  }
  /* With the player bar at the top, the list opens downwards. */
  :global(.bar-top) .menu {
    bottom: auto;
    top: 44px;
  }
  .menu button {
    border: 0;
    background: none;
    text-align: left;
    padding: 8px 10px;
    border-radius: calc(6px * var(--r, 1));
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .menu button:hover {
    background: var(--hover);
  }
  .menu button.active span {
    color: var(--accent);
    font-weight: 600;
  }
  small {
    color: var(--muted);
    font-size: 11px;
  }
  .label {
    padding: 6px 10px;
    font-size: 12px;
    color: var(--muted);
  }
</style>
