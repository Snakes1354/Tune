<script lang="ts">
  // The Mini-Player: the whole window shrinks to this always-on-top bar.
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { controls } from "$lib/controls.svelte";
  import { leaveMini } from "$lib/system";

  const now = $derived(controls.now);
  const progress = $derived(now?.duration ? Math.min(100, (now.position / now.duration) * 100) : 0);
</script>

<div class="mini glass-pane" data-tauri-drag-region>
  <Cover path={now?.coverPath} url={now?.coverUrl} size={56} radius={8} />
  <div class="text" data-tauri-drag-region>
    <span class="title ellipsis" data-tauri-drag-region>{now?.title ?? "Nothing playing"}</span>
    <span class="artist ellipsis" data-tauri-drag-region>{now?.artist ?? ""}</span>
    <div class="bar" data-tauri-drag-region><div style="width:{progress}%"></div></div>
  </div>
  <button class="icon-btn" aria-label="Previous" onclick={() => controls.previous()}><Icon name="previous" size={16} /></button>
  <button class="play" aria-label={now?.playing ? "Pause" : "Play"} onclick={() => controls.toggle()}><Icon name={now?.playing ? "pause" : "play"} size={16} /></button>
  <button class="icon-btn" aria-label="Next" onclick={() => controls.next()}><Icon name="next" size={16} /></button>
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
    border-radius: calc(2px * var(--r, 1));
    background: var(--line);
    margin-top: 4px;
  }
  .bar div {
    height: 3px;
    border-radius: calc(2px * var(--r, 1));
    background: var(--accent);
  }
  .play {
    width: 40px;
    height: 40px;
    border-radius: calc(20px * var(--r, 1));
    border: 0;
    background: var(--accent);
    color: var(--on-accent);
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
