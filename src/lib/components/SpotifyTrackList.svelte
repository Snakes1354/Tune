<script lang="ts">
  // A list of Spotify Songs. Only rows on screen are drawn; `onNearEnd`
  // asks for the next page when the user scrolls close to the bottom.
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import { app, formatTime } from "$lib/state.svelte";
  import { spotify, pickImage, artistNames, type SpTrack, type SpPlaylist } from "$lib/spotify.svelte";
  import { controls } from "$lib/controls.svelte";

  let {
    tracks,
    onPlay,
    onNearEnd,
    playlist = null,
    showAlbum = true,
    empty = "No songs here.",
    onRemoved,
  }: {
    tracks: SpTrack[];
    onPlay: (index: number) => void;
    onNearEnd?: () => void;
    playlist?: SpPlaylist | null;
    showAlbum?: boolean;
    empty?: string;
    onRemoved?: (t: SpTrack) => void;
  } = $props();

  const rowH = $derived(app.settings.compact ? 40 : 56);
  const coverSize = $derived(app.settings.compact ? 28 : 40);

  // Columns chosen in Settings → Layout.
  const cols = $derived(app.settings.songColumns);
  const withAlbum = $derived(showAlbum && cols.album);
  const mainCols = $derived([cols.number && "40px", "minmax(0, 3fr)", withAlbum && "minmax(0, 2fr)"].filter(Boolean).join(" "));
  const sideCols = $derived(["36px", cols.time && "52px", "36px"].filter(Boolean).join(" "));
  const dbl = $derived(app.settings.doubleClickToPlay);
  let scrollTop = $state(0);
  let height = $state(600);
  const start = $derived(Math.max(0, Math.floor(scrollTop / rowH) - 6));
  const end = $derived(Math.min(tracks.length, Math.ceil((scrollTop + height) / rowH) + 6));
  const visible = $derived(tracks.slice(start, end).map((t, i) => ({ t, i: start + i })));
  const currentUri = $derived(controls.source === "spotify" ? spotify.playback?.item?.uri : undefined);

  // Ask Spotify which of the songs on screen are in Liked Songs.
  $effect(() => {
    const uris = visible.map((v) => v.t.uri);
    if (uris.length) spotify.checkLiked(uris);
  });
  $effect(() => {
    if (onNearEnd && end >= tracks.length - 10 && tracks.length > 0) onNearEnd();
  });

  let menu = $state<{ track: SpTrack; x: number; y: number } | null>(null);
  let notice = $state<string | null>(null);
  function openMenu(e: MouseEvent, track: SpTrack) {
    e.stopPropagation();
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { track, x: Math.min(r.left, window.innerWidth - 250), y: Math.min(r.bottom, window.innerHeight - 320) };
  }
  function say(text: string) {
    notice = text;
    setTimeout(() => (notice = null), 2500);
  }
  async function addTo(p: SpPlaylist, t: SpTrack) {
    menu = null;
    try {
      await spotify.addToPlaylist(p, t);
      say(`Added to ${p.name}`);
    } catch (e) {
      say(String((e as Error).message ?? e));
    }
  }
  async function remove(t: SpTrack) {
    menu = null;
    if (!playlist) return;
    try {
      await spotify.removeFromPlaylist(playlist, t);
      onRemoved?.(t);
    } catch (e) {
      say(String((e as Error).message ?? e));
    }
  }
  const ownPlaylists = $derived(spotify.playlists.filter((p) => spotify.isOwn(p) && p.id !== playlist?.id));
</script>

<svelte:window onclick={() => (menu = null)} onkeydown={(e) => e.key === "Escape" && (menu = null)} />

{#if tracks.length === 0}
  <p class="empty muted">{empty}</p>
{:else}
  <div class="head" style="grid-template-columns:{mainCols} {sideCols}">
    {#if cols.number}<span>#</span>{/if}<span>Title</span>{#if withAlbum}<span>Album</span>{/if}<span></span>{#if cols.time}<span class="r">Time</span>{/if}<span></span>
  </div>
  <div class="scroller" bind:clientHeight={height} onscroll={(e) => (scrollTop = e.currentTarget.scrollTop)}>
    <div style="height:{tracks.length * rowH}px;position:relative">
      {#each visible as { t, i } (t.uri + i)}
        {@const isCur = t.uri === currentUri}
        {@const liked = !!spotify.likedState[t.uri]}
        <div class="row" class:cur={isCur} style="top:{i * rowH}px;height:{rowH}px;grid-template-columns:minmax(0, 1fr) {sideCols}">
          <button
            class="main"
            style="grid-template-columns:{mainCols}"
            onclick={() => !dbl && onPlay(i)}
            ondblclick={() => dbl && onPlay(i)}
            onkeydown={(e) => dbl && e.key === "Enter" && onPlay(i)}
            aria-label="Play {t.name} by {artistNames(t)}">
            {#if cols.number}<span class="num">{#if isCur && spotify.isPlaying}<Icon name="play" size={12} />{:else}{i + 1}{/if}</span>{/if}
            <span class="title-cell">
              {#if cols.cover}<Cover url={pickImage(t.album?.images, 64)} size={coverSize} radius={5} />{/if}
              <span class="tt">
                <span class="title ellipsis">{t.name}</span>
                {#if !app.settings.compact}<span class="artist ellipsis">{artistNames(t)}</span>{/if}
              </span>
            </span>
            {#if withAlbum}<span class="album ellipsis">{t.album?.name ?? ""}</span>{/if}
          </button>
          <button class="icon-btn like" class:on={liked} class:show={liked} aria-label={liked ? "Remove from Liked Songs" : "Add to Liked Songs"} onclick={() => spotify.toggleLike(t)}>
            <Icon name={liked ? "heartFilled" : "heart"} size={16} />
          </button>
          {#if cols.time}<span class="time muted">{formatTime(t.duration_ms / 1000)}</span>{/if}
          <button class="icon-btn more" aria-label="More options for {t.name}" onclick={(e) => openMenu(e, t)}>
            <Icon name="more" size={16} />
          </button>
        </div>
      {/each}
    </div>
  </div>
{/if}

{#if notice}<div class="notice" role="status">{notice}</div>{/if}

{#if menu}
  {@const m = menu}
  <div class="menu" role="menu" tabindex="-1" style="left:{m.x}px;top:{m.y}px" onclick={(e) => e.stopPropagation()} onkeydown={() => {}}>
    <button role="menuitem" onclick={() => { spotify.addToQueue(m.track); menu = null; say("Added to the queue"); }}>Add to queue</button>
    {#if m.track.artists[0]}
      <button role="menuitem" onclick={() => { app.go({ kind: "spArtist", id: m.track.artists[0].id }); menu = null; }}>Go to artist</button>
    {/if}
    {#if m.track.album?.id}
      <button role="menuitem" onclick={() => { app.go({ kind: "spAlbum", id: m.track.album.id }); menu = null; }}>Go to album</button>
    {/if}
    {#if playlist && spotify.isOwn(playlist)}
      <button role="menuitem" onclick={() => remove(m.track)}>Remove from this playlist</button>
    {/if}
    <div class="sep"></div>
    <div class="label">Add to Spotify Playlist</div>
    {#each ownPlaylists as p (p.id)}
      <button role="menuitem" class="ellipsis" onclick={() => addTo(p, m.track)}>{p.name}</button>
    {:else}
      <div class="label">Make one on the Spotify tab</div>
    {/each}
  </div>
{/if}

<style>
  .empty {
    padding: 24px 12px;
  }
  .head,
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 36px 52px 36px;
    align-items: center;
  }
  .head {
    grid-template-columns: 40px minmax(0, 3fr) minmax(0, 2fr) 36px 52px 36px;
    padding: 0 12px 8px;
    font-size: 12px;
    color: var(--muted);
    border-bottom: 1px solid var(--line);
  }
  .r {
    text-align: right;
  }
  .scroller {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .row {
    position: absolute;
    left: 0;
    right: 0;
    padding-right: 6px;
    border-radius: calc(8px * var(--r, 1));
  }
  .row:hover {
    background: var(--hover);
  }
  .row.cur .title,
  .row.cur .num {
    color: var(--accent);
  }
  .main {
    display: grid;
    grid-template-columns: 40px minmax(0, 3fr) minmax(0, 2fr);
    align-items: center;
    height: 100%;
    border: 0;
    background: none;
    text-align: left;
    padding: 0 0 0 12px;
    min-width: 0;
  }
  .num {
    color: var(--muted);
    font-size: 13px;
  }
  .title-cell {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .tt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .title {
    font-weight: 600;
  }
  .artist,
  .album {
    font-size: 12px;
    color: var(--muted);
    padding-right: 12px;
  }
  .album {
    font-size: 13px;
  }
  .time {
    text-align: right;
    font-size: 13px;
  }
  .like,
  .more {
    width: 32px;
    height: 32px;
    opacity: 0;
  }
  .row:hover .like,
  .row:hover .more,
  .like.show,
  .like:focus-visible,
  .more:focus-visible {
    opacity: 1;
  }
  .menu {
    position: fixed;
    z-index: 50;
    width: 240px;
    max-height: 320px;
    overflow-y: auto;
    padding: 6px;
    border-radius: calc(10px * var(--r, 1));
    background: var(--panel-2);
    border: 1px solid var(--line);
    box-shadow: 0 12px 32px var(--shadow);
    display: flex;
    flex-direction: column;
  }
  .menu button {
    border: 0;
    background: none;
    text-align: left;
    padding: 8px 10px;
    border-radius: calc(6px * var(--r, 1));
  }
  .menu button:hover {
    background: var(--hover);
  }
  .label {
    padding: 6px 10px 4px;
    font-size: 11px;
    color: var(--muted);
  }
  .sep {
    height: 1px;
    background: var(--line);
    margin: 4px 0;
  }
  .notice {
    position: fixed;
    bottom: 104px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 60;
    padding: 10px 16px;
    border-radius: calc(10px * var(--r, 1));
    background: var(--text);
    color: var(--bg);
    font-weight: 600;
    font-size: 13px;
  }
</style>
