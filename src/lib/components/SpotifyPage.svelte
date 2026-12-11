<script lang="ts">
  // One Spotify playlist, album or artist.
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import CardRow from "./CardRow.svelte";
  import SpotifyTrackList from "./SpotifyTrackList.svelte";
  import { app } from "$lib/state.svelte";
  import { spotify, pickImage, artistNames, playlistTotal, type SpTrack, type SpPlaylist, type SpAlbumRef, type SpArtist } from "$lib/spotify.svelte";
  import type { View } from "$lib/types";

  let { view }: { view: Extract<View, { kind: "spPlaylist" | "spAlbum" | "spArtist" }> } = $props();

  let loading = $state(true);
  let error = $state<string | null>(null);
  let tracks = $state<SpTrack[]>([]);
  let next: string | null = null;
  let loadingMore = false;
  let playlist = $state<SpPlaylist | null>(null);
  let header = $state<{ kicker: string; title: string; sub: string; image: string | null; uri: string }>({ kicker: "", title: "", sub: "", image: null, uri: "" });
  let albums = $state<SpAlbumRef[]>([]);
  let artist = $state<SpArtist | null>(null);

  async function load() {
    loading = true;
    error = null;
    try {
      if (view.kind === "spPlaylist") {
        const [p, page] = await Promise.all([spotify.playlist(view.id), spotify.playlistTracks(view.id)]);
        playlist = p;
        tracks = page.tracks;
        next = page.next;
        header = { kicker: "Spotify Playlist", title: p.name, sub: `${p.owner.display_name ?? ""} · ${playlistTotal(p) || page.total} songs`, image: pickImage(p.images, 300), uri: p.uri };
      } else if (view.kind === "spAlbum") {
        const { album, tracks: t } = await spotify.album(view.id);
        tracks = t;
        header = { kicker: `Album${album.release_date ? ` · ${album.release_date.slice(0, 4)}` : ""}`, title: album.name, sub: `${artistNames(album)} · ${t.length} songs`, image: pickImage(album.images, 300), uri: album.uri };
      } else {
        const res = await spotify.artist(view.id);
        artist = res.artist;
        albums = res.albums;
        header = { kicker: "Artist", title: res.artist.name, sub: "", image: pickImage(res.artist.images, 300), uri: res.artist.uri };
      }
    } catch (e) {
      error = String((e as Error).message ?? e);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    view;
    load();
  });

  async function more() {
    if (view.kind !== "spPlaylist" || !next || loadingMore) return;
    loadingMore = true;
    try {
      const page = await spotify.playlistTracks(view.id, next);
      tracks = [...tracks, ...page.tracks];
      next = page.next;
    } finally {
      loadingMore = false;
    }
  }
</script>

<div class="page" class:fixed={view.kind !== "spArtist"}>
  {#if loading}
    <p class="muted">Loading…</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else}
    <div class="header">
      <Cover url={header.image} size={150} radius={view.kind === "spArtist" ? 75 : 14} />
      <div class="info">
        <span class="kicker">{header.kicker}</span>
        <h1 class="ellipsis">{header.title}</h1>
        {#if header.sub}<span class="muted">{header.sub}</span>{/if}
        <div class="actions">
          <button class="pill primary" onclick={() => spotify.play({ contextUri: header.uri })}><Icon name="play" size={14} />Play</button>
        </div>
      </div>
    </div>

    {#if view.kind === "spArtist"}
      <section>
        <h2>Albums and singles</h2>
        <CardRow cards={albums.map((a) => ({ key: a.id, title: a.name, subtitle: artistNames(a), coverUrl: pickImage(a.images, 300), open: () => app.go({ kind: "spAlbum", id: a.id }) }))} />
      </section>
    {:else}
      <SpotifyTrackList
        {tracks}
        {playlist}
        showAlbum={view.kind !== "spAlbum"}
        onPlay={(i) => spotify.playTracks(tracks, i, header.uri)}
        onNearEnd={more}
        onRemoved={(t) => (tracks = tracks.filter((x) => x.uri !== t.uri))}
        empty={playlist && spotify.isOwn(playlist) ? "Add songs with the ⋯ button next to any Spotify song." : "No songs here."} />
    {/if}
  {/if}
</div>

<style>
  .page {
    padding: 24px 28px 32px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  .page.fixed {
    height: 100%;
    padding-bottom: 12px;
  }
  .header {
    display: flex;
    align-items: flex-end;
    gap: 24px;
  }
  .info {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  .kicker {
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  h1 {
    font-size: 40px;
    letter-spacing: -0.03em;
  }
  h2 {
    font-size: 20px;
    margin-bottom: 8px;
  }
  .actions {
    display: flex;
    gap: 8px;
    margin-top: 6px;
  }
  .error {
    color: #ff8a8a;
  }
</style>
