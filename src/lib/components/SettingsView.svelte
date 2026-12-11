<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import { app } from "$lib/state.svelte";
  import { player } from "$lib/player.svelte";
  import { spotify } from "$lib/spotify.svelte";
  import { applyShortcuts, setStartWithWindows } from "$lib/system";
  import { SHORTCUT_NAMES, THEMES, DEFAULT_SETTINGS, type ShortcutAction } from "$lib/types";

  const ACCENTS = ["#7c5cff", "#1db98a", "#ff6b3d", "#2f8bff", "#ff2e97", "#f5b301"];

  let failedKeys = $state<ShortcutAction[]>([]);
  let recording = $state<ShortcutAction | null>(null);
  let pictureError = $state<string | null>(null);

  async function chooseFolder() {
    const picked = await open({ directory: true, title: "Choose your Music Folder" });
    if (typeof picked === "string") {
      app.settings.musicFolder = picked;
      app.saveSettings();
      await app.scan();
      player.pruneMissing();
    }
  }

  async function chooseBackground() {
    pictureError = null;
    const picked = await open({
      title: "Choose a background picture",
      filters: [{ name: "Pictures", extensions: ["jpg", "jpeg", "png", "webp"] }],
    });
    if (typeof picked !== "string") return;
    try {
      await invoke("allow_picture", { path: picked });
      app.settings.backgroundImage = picked;
      app.saveSettings();
    } catch (e) {
      pictureError = String(e);
    }
  }

  function set<K extends keyof typeof app.settings>(key: K, value: (typeof app.settings)[K]) {
    app.settings[key] = value;
    app.saveSettings();
  }

  // Shortcut keys: click "Change", then press the new keys.
  const CODE_NAMES: Record<string, string> = { " ": "Space" };
  function describe(keys: string) {
    return keys.replace("Control", "Ctrl").replace(/Arrow(\w+)/, "$1 arrow").split("+").join(" + ");
  }
  async function onKey(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    if (e.key === "Escape") {
      recording = null;
      return;
    }
    if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return;
    const mods = [e.ctrlKey && "Control", e.altKey && "Alt", e.shiftKey && "Shift"].filter(Boolean);
    if (mods.length === 0) return; // a shortcut needs Ctrl, Alt or Shift so normal typing still works
    const key = CODE_NAMES[e.key] ?? e.code;
    app.settings.shortcuts[recording] = [...mods, key].join("+");
    recording = null;
    app.saveSettings();
    failedKeys = await applyShortcuts();
  }
  async function resetShortcuts() {
    app.settings.shortcuts = { ...DEFAULT_SETTINGS.shortcuts };
    app.saveSettings();
    failedKeys = await applyShortcuts();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="page">
  <h1>Settings</h1>

  <section>
    <h2>Look</h2>
    <div class="row">
      <span>Theme</span>
      <div class="choices">
        {#each THEMES as t}
          <button class="pill" class:primary={app.settings.theme === t.id} aria-pressed={app.settings.theme === t.id} onclick={() => set("theme", t.id)}>{t.name}</button>
        {/each}
      </div>
    </div>
    <div class="row">
      <span>Accent colour</span>
      <div class="choices">
        {#each ACCENTS as c}
          <button class="swatch" class:picked={app.settings.accent === c} style="background:{c}" aria-label="Accent colour {c}" aria-pressed={app.settings.accent === c} onclick={() => set("accent", c)}></button>
        {/each}
        <label class="custom" title="Pick any colour">
          <input type="color" aria-label="Pick any accent colour" value={app.settings.accent} oninput={(e) => set("accent", e.currentTarget.value)} />
        </label>
      </div>
    </div>
    <div class="row">
      <span>Compact mode <small class="muted">smaller rows, more songs on screen</small></span>
      <input type="checkbox" class="toggle" aria-label="Compact mode" checked={app.settings.compact} onchange={(e) => set("compact", e.currentTarget.checked)} />
    </div>
    <div class="row">
      <span>Background picture</span>
      <div class="choices">
        <button class="pill" onclick={chooseBackground}>{app.settings.backgroundImage ? "Change picture" : "Choose picture"}</button>
        {#if app.settings.backgroundImage}<button class="pill" onclick={() => set("backgroundImage", null)}>Remove</button>{/if}
      </div>
    </div>
    {#if pictureError}<p class="error">{pictureError}</p>{/if}
  </section>

  <section>
    <h2>Spotify</h2>
    {#if spotify.connected}
      <div class="row">
        <span>Signed in as <strong>{spotify.profile?.display_name ?? spotify.profile?.id}</strong>
          {#if spotify.profile?.product && spotify.profile.product !== "premium"}<small class="error">Playing needs Spotify Premium.</small>{/if}
        </span>
        <button class="pill" onclick={() => spotify.signOut()}>Sign out</button>
      </div>
    {:else}
      <div class="row">
        <span>Not signed in</span>
        <button class="pill primary" onclick={() => app.go({ kind: "spotify" })}>Connect Spotify</button>
      </div>
    {/if}
    <div class="row">
      <span>Keep the Spotify app hidden <small class="muted">Petal plays through it; it stays out of sight</small></span>
      <input type="checkbox" class="toggle" aria-label="Keep the Spotify app hidden" checked={app.settings.hideSpotifyApp} onchange={(e) => { set("hideSpotifyApp", e.currentTarget.checked); invoke("set_spotify_app_hidden", { hidden: e.currentTarget.checked }); }} />
    </div>
    <div class="row">
      <span>Spotify app <small class="muted">open it to change its own settings</small></span>
      <button class="pill" onclick={() => invoke("start_spotify_app").catch((e) => (spotify.error = String(e)))}>Show Spotify app</button>
    </div>
    {#if spotify.error}<p class="error">{spotify.error}</p>{/if}
  </section>

  <section>
    <h2>Music Folder</h2>
    <div class="row">
      <span class="ellipsis">{app.settings.musicFolder ?? "Not chosen"}</span>
      <div class="choices">
        <button class="pill" onclick={chooseFolder}>Change folder</button>
        <button class="pill" disabled={app.scanning} onclick={() => app.scan().then(() => player.pruneMissing())}>{app.scanning ? "Reading…" : "Re-read folder"}</button>
      </div>
    </div>
    <p class="muted note">Plays MP3, FLAC, M4A, WAV, OGG and Opus files, including those in folders inside it.</p>
  </section>

  <section>
    <h2>Shortcut keys</h2>
    <p class="muted note">These work everywhere, even inside a game. Your keyboard's media keys also work.</p>
    {#each Object.keys(SHORTCUT_NAMES) as ShortcutAction[] as action}
      <div class="row">
        <span>{SHORTCUT_NAMES[action]}</span>
        <div class="choices">
          <kbd class:failed={failedKeys.includes(action)}>{recording === action ? "Press the new keys…" : describe(app.settings.shortcuts[action])}</kbd>
          <button class="pill" onclick={() => (recording = recording === action ? null : action)}>{recording === action ? "Cancel" : "Change"}</button>
        </div>
      </div>
    {/each}
    {#if failedKeys.length}<p class="error">Keys shown in red are already used by another app. Pick different ones.</p>{/if}
    <button class="pill" onclick={resetShortcuts}>Reset to defaults</button>
  </section>

  <section>
    <h2>Gaming and startup</h2>
    <div class="row">
      <span>Rest while a full-screen game is running <small class="muted">hides Petal to the tray; music keeps playing</small></span>
      <input type="checkbox" class="toggle" aria-label="Rest while a full-screen game is running" checked={app.settings.autoRest} onchange={(e) => { set("autoRest", e.currentTarget.checked); invoke("set_auto_rest", { enabled: e.currentTarget.checked }); }} />
    </div>
    <div class="row">
      <span>Start Petal when Windows starts</span>
      <input type="checkbox" class="toggle" aria-label="Start Petal when Windows starts" checked={app.settings.startWithWindows} onchange={(e) => setStartWithWindows(e.currentTarget.checked)} />
    </div>
  </section>
</div>

<style>
  .page {
    padding: 24px 28px 40px;
    display: flex;
    flex-direction: column;
    gap: 22px;
    max-width: 820px;
  }
  h1 {
    font-size: 32px;
  }
  h2 {
    font-size: 17px;
    margin-bottom: 6px;
  }
  section {
    padding: 18px 20px;
    border-radius: 14px;
    background: var(--panel);
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: flex-start;
  }
  .row {
    width: 100%;
    min-height: 40px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .row > span {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .choices {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
  .swatch {
    width: 28px;
    height: 28px;
    border-radius: 14px;
    border: 2px solid transparent;
  }
  .swatch.picked {
    border-color: var(--text);
  }
  .custom input {
    width: 32px;
    height: 32px;
    border: 0;
    padding: 0;
    background: none;
    cursor: pointer;
  }
  .toggle {
    width: 20px;
    height: 20px;
    accent-color: var(--accent);
    cursor: pointer;
  }
  kbd {
    padding: 6px 10px;
    border-radius: 6px;
    border: 1px solid var(--line);
    background: var(--bg);
    font-family: inherit;
    font-size: 13px;
  }
  kbd.failed,
  .error {
    color: #ff8a8a;
  }
  .note,
  .error {
    margin: 0;
    font-size: 13px;
  }
  .pill:disabled {
    opacity: 0.5;
  }
</style>
