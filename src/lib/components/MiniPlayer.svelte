<script lang="ts">
  // The Mini-Player: the whole window shrinks to this always-on-top bar.
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { player } from "$lib/player.svelte";
  import { leaveMini } from "$lib/system";

  const cur = $derived(player.current);
  const progress = $derived(player.duration ? (player.position / player.duration) * 100 : 0);
</script>

<div class="mini" data-tauri-drag-region>
  <Cover path={cur?.path} size={56} radius={8} />
  <div class="text" data-tauri-drag-region>
    <span class="title ellipsis" data-tauri-drag-region>{cur?.title ?? "Nothing playing"}</span>
    <span class="artist ellipsis" data-tauri-drag-region>{cur?.artist ?? ""}</span>
    <div class="bar" data-tauri-drag-region><div style="width:{progress}%"></div></div>
  </div>
  <button class="icon-btn" aria-label="Previous" onclick={() => player.previous()}><Icon name="previous" size={16} /></button>
  <button class="play" aria-label={player.playing ? "Pause" : "Play"} onclick={() => player.toggle()}><Icon name={player.playing ? "pause" : "play"} size={16} /></button>
  <button class="icon-btn" aria-label="Next" onclick={() => player.next()}><Icon name="next" size={16} /></button>
  <button class="icon-btn" aria-label="Back to the full window" title="Full window" onclick={leaveMini}><Icon name="expand" size={14} /></button>
</div>

<style>
  .mini {
    height: 100vh;
    padding: 10px 12px 10px 10px;
    display: flex;
    align-items: center;
    gap: 10px;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .title {
    font-weight: 600;
  }
  .artist {
    font-size: 12px;
    color: var(--muted);
  }
  .bar {
    height: 3px;
    border-radius: 2px;
    background: var(--line);
    margin-top: 4px;
  }
  .bar div {
    height: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  .play {
    width: 40px;
    height: 40px;
    border-radius: 20px;
    border: 0;
    background: var(--accent);
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .icon-btn {
    flex-shrink: 0;
    width: 32px;
    height: 32px;
  }
</style>
