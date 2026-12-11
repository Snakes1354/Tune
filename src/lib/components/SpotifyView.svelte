<script lang="ts">
  import Icon from "./Icon.svelte";
</script>

<div class="page">
  <div class="card">
    <div class="badge"><Icon name="cloud" size={28} /></div>
    <h1>Spotify is coming in the next update</h1>
    <p class="muted">
      This tab will show your Spotify playlists, Liked Songs and search, and play them through your Premium account, so
      everything you play here counts toward your Spotify Wrapped.
    </p>
    <p class="muted">For now, Petal plays the music files in your Music Folder (the My Files tab).</p>
  </div>
</div>

<style>
  .page {
    padding: 40px 28px;
    display: flex;
    justify-content: center;
  }
  .card {
    max-width: 560px;
    padding: 32px;
    border-radius: 16px;
    background: var(--panel);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .badge {
    width: 56px;
    height: 56px;
    border-radius: 14px;
    background: var(--accent);
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  h1 {
    font-size: 24px;
  }
  p {
    margin: 0;
    line-height: 1.55;
  }
</style>
