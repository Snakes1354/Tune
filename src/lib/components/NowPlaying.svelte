<script lang="ts">
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { app, coverUrl, formatTime } from "$lib/state.svelte";
  import { player } from "$lib/player.svelte";

  const cur = $derived(player.current);
  const liked = $derived(cur ? app.likedSet.has(cur.path) : false);
</script>

<div class="np">
  {#if cur}
    <img class="blur" src={coverUrl(cur.path)} alt="" aria-hidden="true" />
  {/if}
  <div class="shade"></div>

  <div class="inner">
    <div class="top">
      <button class="round" aria-label="Close Now Playing" onclick={() => (app.nowPlayingOpen = false)}><Icon name="chevronDown" size={20} /></button>
      <span class="kicker">Now Playing</span>
      <span style="width:44px"></span>
    </div>

    {#if cur}
      <div class="body">
        <Cover path={cur.path} size={380} radius={16} />
        <div class="side">
          <div class="titles">
            <div>
              <h1>{cur.title}</h1>
              <p>{cur.artist} · {cur.album}</p>
            </div>
            <button class="round big" aria-label={liked ? "Remove from Liked Files" : "Add to Liked Files"} onclick={() => app.toggleLike(cur.path)}>
              <Icon name={liked ? "heartFilled" : "heart"} size={22} />
            </button>
          </div>

          <div class="seek">
            <input type="range" aria-label="Position in song" min="0" max={player.duration || 0} step="1" value={player.position} oninput={(e) => player.seek(+e.currentTarget.value)} />
            <div class="times"><span>{formatTime(player.position)}</span><span>{formatTime(player.duration)}</span></div>
          </div>

          <div class="controls">
            <button class="ctl" class:on={player.shuffle} aria-label="Shuffle" aria-pressed={player.shuffle} onclick={() => player.toggleShuffle()}><Icon name="shuffle" size={22} /></button>
            <button class="ctl" aria-label="Previous" onclick={() => player.previous()}><Icon name="previous" size={28} /></button>
            <button class="playbig" aria-label={player.playing ? "Pause" : "Play"} onclick={() => player.toggle()}><Icon name={player.playing ? "pause" : "play"} size={28} /></button>
            <button class="ctl" aria-label="Next" onclick={() => player.next()}><Icon name="next" size={28} /></button>
            <button class="ctl" class:on={player.repeat !== "off"} aria-label="Repeat: {player.repeat}" onclick={() => player.cycleRepeat()}><Icon name={player.repeat === "one" ? "repeatOne" : "repeat"} size={22} /></button>
          </div>

          <div class="queue">
            <span class="kicker">Next up</span>
            {#each player.upNext.slice(0, 4) as f (f.path)}
              <div class="q">
                <Cover path={f.path} size={40} radius={6} />
                <div class="qt"><span class="ellipsis">{f.title}</span><small class="ellipsis">{f.artist}</small></div>
              </div>
            {:else}
              <small class="dim">Nothing else in the queue.</small>
            {/each}
          </div>
        </div>
      </div>
    {:else}
      <p class="empty">Nothing is playing. Pick a song from Home or My Files.</p>
    {/if}
  </div>
</div>

<style>
  .np {
    position: absolute;
    inset: 0;
    z-index: 20;
    overflow: hidden;
    background: #0b0c10;
    color: #fff;
  }
  .blur {
    position: absolute;
    inset: -80px;
    width: calc(100% + 160px);
    height: calc(100% + 160px);
    object-fit: cover;
    filter: blur(70px) saturate(1.3);
    opacity: 0.55;
  }
  .shade {
    position: absolute;
    inset: 0;
    background: rgba(8, 8, 12, 0.45);
  }
  .inner {
    position: relative;
    height: 100%;
    padding: 22px 44px 30px;
    display: flex;
    flex-direction: column;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .kicker {
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.8);
  }
  .round {
    width: 44px;
    height: 44px;
    border-radius: 22px;
    border: 0;
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .body {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 56px;
    min-height: 0;
  }
  .side {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  .titles {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
  }
  h1 {
    font-size: 44px;
    letter-spacing: -0.03em;
  }
  .titles p {
    margin: 6px 0 0;
    font-size: 18px;
    color: rgba(255, 255, 255, 0.82);
  }
  .seek input {
    width: 100%;
    accent-color: #fff;
  }
  .times {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.8);
  }
  .controls {
    display: flex;
    align-items: center;
    gap: 26px;
  }
  .ctl {
    width: 44px;
    height: 44px;
    border: 0;
    background: none;
    color: rgba(255, 255, 255, 0.85);
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .ctl.on {
    color: var(--accent);
  }
  .playbig {
    width: 72px;
    height: 72px;
    border-radius: 36px;
    border: 0;
    background: #fff;
    color: #111;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .queue {
    padding: 14px 16px;
    border-radius: 14px;
    background: rgba(0, 0, 0, 0.28);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .q {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .qt {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .qt span {
    font-weight: 600;
  }
  .qt small,
  .dim {
    color: rgba(255, 255, 255, 0.75);
  }
  .empty {
    margin: auto;
    color: rgba(255, 255, 255, 0.8);
  }
</style>
