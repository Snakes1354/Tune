<script lang="ts">
  import { onMount } from "svelte";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { app } from "$lib/state.svelte";
  import { player } from "$lib/player.svelte";
  import { applyShortcuts, listenToSystem } from "$lib/system";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import PlayerBar from "$lib/components/PlayerBar.svelte";
  import HomeView from "$lib/components/HomeView.svelte";
  import FilesView from "$lib/components/FilesView.svelte";
  import CollectionView from "$lib/components/CollectionView.svelte";
  import SpotifyView from "$lib/components/SpotifyView.svelte";
  import SettingsView from "$lib/components/SettingsView.svelte";
  import NowPlaying from "$lib/components/NowPlaying.svelte";
  import MiniPlayer from "$lib/components/MiniPlayer.svelte";

  onMount(async () => {
    await listenToSystem();
    const session = await app.load();
    player.restore(session);
    await applyShortcuts();
    window.addEventListener("beforeunload", () => player.saveSession());
  });

  // Theme and accent colour go on the page so every part can use them.
  $effect(() => {
    document.documentElement.dataset.theme = app.settings.theme;
    document.documentElement.style.setProperty("--accent", app.settings.accent);
  });
  $effect(() => {
    document.documentElement.classList.toggle("resting", app.resting);
  });
  // Remember which page was open.
  $effect(() => {
    app.view;
    if (app.ready) player.saveSession();
  });

  const background = $derived(
    app.settings.backgroundImage ? `url("${convertFileSrc(app.settings.backgroundImage)}")` : "none",
  );
</script>

{#if app.mini}
  <MiniPlayer />
{:else}
  <div class="app">
    <TitleBar />
    <div class="middle">
      <Sidebar />
      <main style="--bg-image:{background}" class:has-bg={!!app.settings.backgroundImage}>
        <div class="scroll" class:fixed={app.view.kind === "files" || app.view.kind === "artist" || app.view.kind === "album" || app.view.kind === "playlist"}>
          {#if !app.ready}
            <p class="muted loading">Loading…</p>
          {:else if app.view.kind === "home"}
            <HomeView />
          {:else if app.view.kind === "spotify"}
            <SpotifyView />
          {:else if app.view.kind === "files"}
            <FilesView list={app.view.list} />
          {:else if app.view.kind === "settings"}
            <SettingsView />
          {:else}
            {#key app.view}
              <CollectionView view={app.view} />
            {/key}
          {/if}
        </div>
        {#if app.nowPlayingOpen}
          <NowPlaying />
        {/if}
      </main>
    </div>
    <PlayerBar />
  </div>
{/if}

<style>
  .app {
    height: 100vh;
    display: flex;
    flex-direction: column;
  }
  .middle {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  main {
    position: relative;
    flex: 1;
    min-width: 0;
    background: var(--bg);
  }
  main.has-bg {
    background: linear-gradient(var(--bg-overlay, rgba(0, 0, 0, 0.55)), var(--bg-overlay, rgba(0, 0, 0, 0.55))),
      var(--bg-image) center / cover no-repeat, var(--bg);
  }
  :global([data-theme="light"]) main.has-bg {
    --bg-overlay: rgba(255, 255, 255, 0.75);
  }
  .scroll {
    height: 100%;
    overflow-y: auto;
  }
  .scroll.fixed {
    overflow: hidden;
  }
  .loading {
    padding: 28px;
  }
</style>
