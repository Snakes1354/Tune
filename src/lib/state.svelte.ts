// App-wide state: settings, saved lists, the Local File library and the
// current view. Saved to disk through the Rust `save_json` command.

import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { audioDir } from "@tauri-apps/api/path";
import {
  DEFAULT_DATA,
  DEFAULT_SESSION,
  DEFAULT_SETTINGS,
  type LocalFile,
  type SavedData,
  type Session,
  type Settings,
  type View,
} from "./types";

/** Fills in any setting missing from an older saved file. */
function withDefaults<T extends object>(defaults: T, loaded: unknown): T {
  if (!loaded || typeof loaded !== "object") return structuredClone(defaults);
  const merged = { ...structuredClone(defaults), ...(loaded as object) } as T;
  return merged;
}

function debounce(fn: () => void, ms: number) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  return () => {
    clearTimeout(timer);
    timer = setTimeout(fn, ms);
  };
}

export interface Album {
  name: string;
  artist: string;
  /** A file from the album, used to show its Cover Art. */
  coverPath: string;
  paths: string[];
}

class AppState {
  settings = $state<Settings>(structuredClone(DEFAULT_SETTINGS));
  data = $state<SavedData>(structuredClone(DEFAULT_DATA));
  view = $state<View>({ kind: "home" });
  nowPlayingOpen = $state(false);
  mini = $state(false);
  resting = $state(false);
  ready = $state(false);

  files = $state<LocalFile[]>([]);
  scanning = $state(false);
  scanError = $state<string | null>(null);

  byPath = $derived(new Map(this.files.map((f) => [f.path, f])));

  albums = $derived.by(() => {
    const map = new Map<string, Album>();
    for (const f of this.files) {
      const key = `${f.album}\u0000${f.artist}`;
      let a = map.get(key);
      if (!a) {
        a = { name: f.album, artist: f.artist, coverPath: f.path, paths: [] };
        map.set(key, a);
      }
      a.paths.push(f.path);
    }
    return [...map.values()].sort((a, b) => a.name.localeCompare(b.name));
  });

  artists = $derived.by(() => {
    const map = new Map<string, { name: string; coverPath: string; count: number }>();
    for (const f of this.files) {
      const a = map.get(f.artist);
      if (a) a.count++;
      else map.set(f.artist, { name: f.artist, coverPath: f.path, count: 1 });
    }
    return [...map.values()].sort((a, b) => a.name.localeCompare(b.name));
  });

  likedSet = $derived(new Set(this.data.likedFiles));

  private saveSettingsSoon = debounce(() => {
    invoke("save_json", { name: "settings", value: $state.snapshot(this.settings) });
  }, 400);
  private saveDataSoon = debounce(() => {
    invoke("save_json", { name: "data", value: $state.snapshot(this.data) });
  }, 400);

  async load(): Promise<Session> {
    const [s, d, sess] = await Promise.all([
      invoke("load_json", { name: "settings" }),
      invoke("load_json", { name: "data" }),
      invoke("load_json", { name: "session" }),
    ]);
    this.settings = withDefaults(DEFAULT_SETTINGS, s);
    this.settings.shortcuts = { ...DEFAULT_SETTINGS.shortcuts, ...this.settings.shortcuts };
    // Add Home sections that are newer than the saved settings.
    for (const s of DEFAULT_SETTINGS.homeSections) {
      if (!this.settings.homeSections.some((h) => h.id === s.id)) this.settings.homeSections.push({ ...s });
    }
    this.data = withDefaults(DEFAULT_DATA, d);
    const session = withDefaults(DEFAULT_SESSION, sess);
    this.view = session.view;

    if (!this.settings.musicFolder) {
      try {
        this.settings.musicFolder = await audioDir();
        this.saveSettings();
      } catch {
        /* no Music folder on this PC; the user picks one in Settings */
      }
    }
    if (this.settings.backgroundImage) {
      await invoke("allow_picture", { path: this.settings.backgroundImage }).catch(() => {
        this.settings.backgroundImage = null;
      });
    }
    invoke("set_auto_rest", { enabled: this.settings.autoRest });
    this.ready = true;
    await this.scan();
    return session;
  }

  async scan() {
    if (!this.settings.musicFolder) return;
    this.scanning = true;
    this.scanError = null;
    try {
      this.files = await invoke<LocalFile[]>("scan_music_folder", {
        folder: this.settings.musicFolder,
      });
    } catch (e) {
      this.scanError = String(e);
      this.files = [];
    } finally {
      this.scanning = false;
    }
  }

  saveSettings() {
    this.saveSettingsSoon();
  }
  saveData() {
    this.saveDataSoon();
  }

  go(view: View) {
    this.view = view;
    this.nowPlayingOpen = false;
  }

  // ---- Liked Files ----
  toggleLike(path: string) {
    const i = this.data.likedFiles.indexOf(path);
    if (i >= 0) this.data.likedFiles.splice(i, 1);
    else this.data.likedFiles.unshift(path);
    this.saveData();
  }

  // ---- File Playlists ----
  createPlaylist(name: string): string {
    const id = crypto.randomUUID();
    this.data.filePlaylists.push({ id, name: name.trim() || "New playlist", paths: [] });
    this.saveData();
    return id;
  }
  renamePlaylist(id: string, name: string) {
    const p = this.data.filePlaylists.find((p) => p.id === id);
    if (p && name.trim()) {
      p.name = name.trim();
      this.saveData();
    }
  }
  deletePlaylist(id: string) {
    this.data.filePlaylists = this.data.filePlaylists.filter((p) => p.id !== id);
    if (this.view.kind === "playlist" && this.view.id === id) this.go({ kind: "files", list: "songs" });
    this.saveData();
  }
  addToPlaylist(id: string, path: string) {
    const p = this.data.filePlaylists.find((p) => p.id === id);
    if (p && !p.paths.includes(path)) {
      p.paths.push(path);
      this.saveData();
    }
  }
  removeFromPlaylist(id: string, path: string) {
    const p = this.data.filePlaylists.find((p) => p.id === id);
    if (p) {
      p.paths = p.paths.filter((x) => x !== path);
      this.saveData();
    }
  }

  // ---- Recently played ----
  markPlayed(path: string) {
    const list = this.data.recentlyPlayed.filter((p) => p !== path);
    list.unshift(path);
    this.data.recentlyPlayed = list.slice(0, 30);
    this.saveData();
  }

  /** Files for a list of paths, skipping any that have left the Music Folder. */
  filesFor(paths: string[]): LocalFile[] {
    const out: LocalFile[] = [];
    for (const p of paths) {
      const f = this.byPath.get(p);
      if (f) out.push(f);
    }
    return out;
  }
}

export const app = new AppState();

/** URL for a Local File's Cover Art, served by Rust's cover:// protocol. */
export function coverUrl(path: string): string {
  return convertFileSrc(path, "cover");
}

/** URL the webview plays a Local File from. */
export function audioUrl(path: string): string {
  return convertFileSrc(path);
}

export function formatTime(secs: number): string {
  if (!Number.isFinite(secs) || secs < 0) secs = 0;
  const m = Math.floor(secs / 60);
  const s = Math.floor(secs % 60);
  return `${m}:${s.toString().padStart(2, "0")}`;
}
