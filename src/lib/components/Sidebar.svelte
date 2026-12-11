<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";
  import { app } from "$lib/state.svelte";
  import type { View } from "$lib/types";

  const v = $derived(app.view);
  const isFiles = $derived(["files", "artist", "album", "playlist"].includes(v.kind));

  let naming = $state(false);
  let newName = $state("");

  function create() {
    const id = app.createPlaylist(newName);
    naming = false;
    newName = "";
    app.go({ kind: "playlist", id });
  }

  const main: { label: string; icon: IconName; view: View; active: () => boolean }[] = [
    { label: "Home", icon: "home", view: { kind: "home" }, active: () => v.kind === "home" },
    { label: "Spotify", icon: "cloud", view: { kind: "spotify" }, active: () => ["spotify", "spPlaylist", "spAlbum", "spArtist"].includes(v.kind) },
    { label: "My Files", icon: "folder", view: { kind: "files", list: "songs" }, active: () => isFiles },
  ];
</script>

<nav>
  <div class="brand">
    <div class="logo"><Icon name="music" size={18} /></div>
    <span>Petal</span>
  </div>

  {#each main as item}
    <button class="tab" class:active={item.active()} onclick={() => app.go(item.view)}>
      <Icon name={item.icon} />{item.label}
    </button>
  {/each}

  <div class="heading">
    <span>File Playlists</span>
    <button class="icon-btn small" aria-label="New File Playlist" title="New File Playlist" onclick={() => (naming = true)}>
      <Icon name="plus" size={16} />
    </button>
  </div>

  <div class="lists">
    <button class="item" class:current={v.kind === "files" && v.list === "liked"} onclick={() => app.go({ kind: "files", list: "liked" })}>
      Liked Files
    </button>
    {#each app.data.filePlaylists as p (p.id)}
      <button class="item ellipsis" class:current={v.kind === "playlist" && v.id === p.id} onclick={() => app.go({ kind: "playlist", id: p.id })}>
        {p.name}
      </button>
    {/each}
    {#if naming}
      <form onsubmit={(e) => { e.preventDefault(); create(); }}>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          autofocus
          placeholder="Playlist name"
          aria-label="New playlist name"
          bind:value={newName}
          onblur={() => (newName.trim() ? create() : (naming = false))}
          onkeydown={(e) => e.key === "Escape" && (naming = false)} />
      </form>
    {/if}
  </div>

  <button class="tab settings" class:active={v.kind === "settings"} onclick={() => app.go({ kind: "settings" })}>
    <Icon name="settings" />Settings
  </button>
</nav>

<style>
  nav {
    width: 232px;
    flex-shrink: 0;
    padding: 18px 12px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    background: var(--panel);
    min-height: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 8px 16px;
    font-size: 21px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .logo {
    width: 32px;
    height: 32px;
    border-radius: 9px;
    background: var(--accent);
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .tab {
    height: 42px;
    border: 0;
    border-radius: 10px;
    padding: 0 12px;
    display: flex;
    align-items: center;
    gap: 12px;
    background: transparent;
    color: var(--muted);
    font-weight: 600;
    text-align: left;
  }
  .tab:hover {
    color: var(--text);
    background: var(--hover);
  }
  .tab.active {
    background: var(--accent);
    color: #fff;
  }
  .heading {
    margin: 18px 4px 4px 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .small {
    width: 28px;
    height: 28px;
  }
  .lists {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }
  .item {
    border: 0;
    background: transparent;
    text-align: left;
    padding: 8px 12px;
    border-radius: 8px;
    color: var(--muted);
  }
  .item:hover {
    color: var(--text);
    background: var(--hover);
  }
  .item.current {
    color: var(--accent);
  }
  input {
    width: 100%;
    margin-top: 4px;
    padding: 8px 12px;
    border-radius: 8px;
    border: 1px solid var(--line);
    background: var(--bg);
    outline: none;
  }
  .settings {
    margin-top: 8px;
  }
</style>
