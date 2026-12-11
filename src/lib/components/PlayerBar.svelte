<script lang="ts">
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { app, formatTime } from "$lib/state.svelte";
  import { player } from "$lib/player.svelte";

  const cur = $derived(player.current);
  const liked = $derived(cur ? app.likedSet.has(cur.path) : false);
</script>

<footer>
  <div class="now">
    {#if cur}
      <button class="cover-btn" aria-label="Open Now Playing" title="Now Playing" onclick={() => (app.nowPlayingOpen = true)}>
        <Cover path={cur.path} size={54} radius={8} />
      </button>
      <div class="text">
        <span class="title ellipsis">{cur.title}</span>
        <button class="artist ellipsis" onclick={() => app.go({ kind: "artist", name: cur.artist })}>{cur.artist}</button>
      </div>
      <button class="icon-btn" class:on={liked} aria-label={liked ? "Remove from Liked Files" : "Add to Liked Files"} onclick={() => app.toggleLike(cur.path)}>
        <Icon name={liked ? "heartFilled" : "heart"} />
      </button>
    {:else}
      <span class="muted">Nothing playing</span>
    {/if}
  </div>

  <div class="controls">
    <div class="buttons">
      <button class="icon-btn" class:on={player.shuffle} aria-label="Shuffle" aria-pressed={player.shuffle} onclick={() => player.toggleShuffle()}><Icon name="shuffle" /></button>
      <button class="icon-btn" aria-label="Previous" onclick={() => player.previous()}><Icon name="previous" size={20} /></button>
      <button class="play" aria-label={player.playing ? "Pause" : "Play"} onclick={() => player.toggle()}>
        <Icon name={player.playing ? "pause" : "play"} size={18} />
      </button>
      <button class="icon-btn" aria-label="Next" onclick={() => player.next()}><Icon name="next" size={20} /></button>
      <button class="icon-btn" class:on={player.repeat !== "off"} aria-label="Repeat: {player.repeat}" onclick={() => player.cycleRepeat()}>
        <Icon name={player.repeat === "one" ? "repeatOne" : "repeat"} />
      </button>
    </div>
    <div class="seek">
      <span>{formatTime(player.position)}</span>
      <input
        type="range"
        aria-label="Position in song"
        min="0"
        max={player.duration || 0}
        step="1"
        value={player.position}
        oninput={(e) => player.seek(+e.currentTarget.value)} />
      <span>{formatTime(player.duration)}</span>
    </div>
  </div>

  <div class="right">
    {#if player.error}<span class="error">{player.error}</span>{/if}
    {#if cur}<span class="tag">Local File</span>{/if}
    <button class="icon-btn" aria-label="Open Now Playing" title="Now Playing" onclick={() => (app.nowPlayingOpen = !app.nowPlayingOpen)}><Icon name="queue" /></button>
    <button class="icon-btn" aria-label={player.volume === 0 ? "Unmute" : "Mute"} onclick={() => player.setVolume(player.volume === 0 ? 0.8 : 0)}>
      <Icon name={player.volume === 0 ? "mute" : "volume"} />
    </button>
    <input class="vol" type="range" aria-label="Volume" min="0" max="1" step="0.01" value={player.volume} oninput={(e) => player.setVolume(+e.currentTarget.value)} />
  </div>
</footer>

<style>
  footer {
    height: 88px;
    flex-shrink: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.3fr) minmax(0, 1fr);
    align-items: center;
    gap: 16px;
    padding: 0 18px;
    background: var(--panel);
    border-top: 1px solid var(--line);
  }
  .now {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .cover-btn {
    border: 0;
    padding: 0;
    background: none;
    border-radius: 8px;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .title {
    font-weight: 600;
  }
  .artist {
    border: 0;
    padding: 0;
    background: none;
    text-align: left;
    font-size: 12px;
    color: var(--muted);
  }
  .artist:hover {
    color: var(--text);
    text-decoration: underline;
  }
  .controls {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }
  .buttons {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .play {
    width: 44px;
    height: 44px;
    border-radius: 22px;
    border: 0;
    background: var(--accent);
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .seek {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    font-size: 11px;
    color: var(--muted);
  }
  .seek input {
    flex: 1;
  }
  .right {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
    min-width: 0;
  }
  .tag {
    font-size: 11px;
    color: var(--muted);
    padding: 3px 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    white-space: nowrap;
  }
  .error {
    font-size: 12px;
    color: #ff8a8a;
  }
  .vol {
    width: 96px;
  }
</style>
