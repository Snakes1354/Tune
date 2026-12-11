<script lang="ts">
  import Icon from "./Icon.svelte";
  import { app } from "$lib/state.svelte";
  import { closeButton, enterMini, minimize, toggleMaximize } from "$lib/system";
</script>

<header data-tauri-drag-region>
  <div class="name" data-tauri-drag-region>
    <span class="dot"></span>Petal
  </div>
  <div class="buttons">
    <button aria-label="Shrink to Mini-Player" title="Mini-Player" onclick={enterMini}><Icon name="mini" size={14} /></button>
    <button aria-label="Minimize" title="Minimize" onclick={minimize}><Icon name="minimize" size={14} /></button>
    <button aria-label="Maximize" title="Maximize" onclick={toggleMaximize}><Icon name="maximize" size={13} /></button>
    <button
      class="close"
      aria-label={app.settings.closeToTray ? "Close to tray" : "Quit Petal"}
      title={app.settings.closeToTray ? "Close to tray (music keeps playing)" : "Quit Petal"}
      onclick={closeButton}><Icon name="close" size={14} /></button>
  </div>
</header>

<style>
  header {
    height: 36px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-left: 14px;
    background: var(--chrome);
    color: var(--muted);
    font-size: 12px;
  }
  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 100%;
    flex: 1;
  }
  .dot {
    width: 14px;
    height: 14px;
    border-radius: calc(4px * var(--r, 1));
    background: var(--accent);
  }
  .buttons {
    display: flex;
  }
  .buttons button {
    width: 46px;
    height: 36px;
    border: 0;
    background: transparent;
    color: var(--muted);
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .buttons button:hover {
    background: var(--hover);
    color: var(--text);
  }
  .buttons .close:hover {
    background: #c42b1c;
    color: #fff;
  }
</style>
