<script lang="ts">
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { app, coverUrl, formatTime } from "$lib/state.svelte";
  import { player } from "$lib/player.svelte";
  import { spotify, pickImage, artistNames } from "$lib/spotify.svelte";
  import { controls } from "$lib/controls.svelte";

  const now = $derived(controls.now);
  // The background: the cover blurred (a tiny copy is enough, since the blur
  // hides detail), the accent colour, or plain, as set in Settings.
  const style = $derived(app.settings.nowPlayingBackground === "cover" && !app.settings.effects ? "accent" : app.settings.nowPlayingBackground);
  const backdrop = $derived(
    style === "cover" && now ? (now.coverUrl ?? (now.coverPath ? coverUrl(now.coverPath, 48) : null)) : null,
  );

  // What plays next: Petal's own queue, or the Spotify app's.
  const upNext = $derived(
    controls.source === "spotify"
      ? spotify.queue.slice(0, 4).map((t) => ({ key: t.uri, title: t.name, artist: artistNames(t), path: null, url: pickImage(t.album?.images, 64) }))
      : player.upNext.slice(0, 4).map((f) => ({ key: f.path, title: f.title, artist: f.artist, path: f.path, url: null })),
  );
  $effect(() => {
    // Only ask Spotify for the queue when it's shown.
    if (controls.source === "spotify" && app.settings.showNextUp) {
      spotify.playback?.item?.uri;
      spotify.loadQueue();
    }
  });
</script>

<div class="np" class:accent={style === "accent"}>
  {#if backdrop}
    <img class="blur" src={backdrop} alt="" aria-hidden="true" />
  {/if}
  <div class="shade"></div>

  <div class="inner">
    <div class="top">
      <button class="round" aria-label="Close Now Playing" onclick={() => (app.nowPlayingOpen = false)}><Icon name="chevronDown" size={20} /></button>
      <span class="kicker">Now Playing{now?.deviceName ? ` on ${now.deviceName}` : ""}</span>
      <span style="width:44px"></span>
    </div>

    {#if now}
      <div class="body">
        <Cover path={now.coverPath} url={now.bigCoverUrl} size={380} radius={16} />
        <div class="side">
          <div class="titles">
            <div class="names">
              <h1>{now.title}</h1>
              <p>{now.artist}{now.album ? ` · ${now.album}` : ""}</p>
            </div>
            <button class="round big" aria-label={now.liked ? "Remove from liked" : "Add to liked"} onclick={() => controls.toggleLike()}>
              <Icon name={now.liked ? "heartFilled" : "heart"} size={22} />
            </button>
          </div>

          <div class="seek">
            <input type="range" aria-label="Position in song" min="0" max={now.duration || 0} step="1" value={now.position} onchange={(e) => controls.seek(+e.currentTarget.value)} />
            <div class="times"><span>{formatTime(now.position)}</span><span>{formatTime(now.duration)}</span></div>
          </div>

          <div class="controls">
            <button class="ctl" class:on={now.shuffle} aria-label="Shuffle" aria-pressed={now.shuffle} onclick={() => controls.toggleShuffle()}><Icon name="shuffle" size={22} /></button>
            <button class="ctl" aria-label="Previous" onclick={() => controls.previous()}><Icon name="previous" size={28} /></button>
            <button class="playbig" aria-label={now.playing ? "Pause" : "Play"} onclick={() => controls.toggle()}><Icon name={now.playing ? "pause" : "play"} size={28} /></button>
            <button class="ctl" aria-label="Next" onclick={() => controls.next()}><Icon name="next" size={28} /></button>
            <button class="ctl" class:on={now.repeat !== "off"} aria-label="Repeat: {now.repeat}" onclick={() => controls.cycleRepeat()}><Icon name={now.repeat === "one" ? "repeatOne" : "repeat"} size={22} /></button>
          </div>

          {#if app.settings.showNextUp}
          <div class="queue">
            <span class="kicker">Next up</span>
            {#each upNext as q (q.key)}
              <div class="q">
                <Cover path={q.path} url={q.url} size={40} radius={6} />
                <div class="qt"><span class="ellipsis">{q.title}</span><small class="ellipsis">{q.artist}</small></div>
              </div>
            {:else}
              <small class="dim">Nothing else in the queue.</small>
            {/each}
          </div>
          {/if}
        </div>
      </div>
    {:else}
      <p class="empty">Nothing is playing. Pick a song from Home, Spotify or My Files.</p>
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
  .np.accent {
    background: linear-gradient(160deg, color-mix(in srgb, var(--accent) 55%, #0b0c10), #0b0c10 75%);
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
    border-radius: calc(22px * var(--r, 1));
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
  .names {
    min-width: 0;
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
    border-radius: calc(36px * var(--r, 1));
    border: 0;
    background: #fff;
    color: #111;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .queue {
    padding: 14px 16px;
    border-radius: calc(14px * var(--r, 1));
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
