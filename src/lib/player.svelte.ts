// Plays Local Files through one <audio> element, keeps the queue, and
// reports to Windows' media overlay so media keys work.

import { invoke } from "@tauri-apps/api/core";
import { app, audioUrl, coverUrl } from "./state.svelte";
import type { LocalFile, RepeatMode, Session } from "./types";

function shuffled<T>(items: T[]): T[] {
  const a = [...items];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

class Player {
  private audio = new Audio();
  /** The queue in the order the user chose, kept so shuffle can be undone. */
  private ordered: string[] = [];
  /** After playing one searched song: Shuffle picks from the whole library instead of the queue. */
  private shufflePool: string[] | null = null;

  /** Replaced as a whole, never changed in place. */
  queue = $state.raw<string[]>([]);
  index = $state(-1);
  playing = $state(false);
  position = $state(0);
  duration = $state(0);
  volume = $state(0.8);
  shuffle = $state(false);
  repeat = $state<RepeatMode>("off");
  error = $state<string | null>(null);

  current = $derived<LocalFile | undefined>(
    this.index >= 0 ? app.byPath.get(this.queue[this.index]) : undefined,
  );
  upNext = $derived(app.filesFor(this.queue.slice(this.index + 1, this.index + 21)));

  private lastSessionSave = 0;
  /** The queue as last written to disk (starts as the empty one). */
  private savedQueue: string[] = [];
  /** Called when a Local File starts playing, so Spotify can pause. */
  onStartedPlaying: () => void = () => {};

  constructor() {
    this.audio.preload = "auto";
    this.audio.addEventListener("play", () => {
      this.playing = true;
      this.onStartedPlaying();
    });
    this.audio.addEventListener("pause", () => {
      this.playing = false;
      this.saveSession();
    });
    this.audio.addEventListener("loadedmetadata", () => (this.duration = this.audio.duration));
    this.audio.addEventListener("timeupdate", () => {
      // Nothing to update on screen while Resting or hidden in the tray.
      // The clock shows whole seconds, so the screen is only updated once a
      // second instead of every time the browser reports (about 4 times).
      if (!app.resting && !document.hidden) {
        const t = this.audio.currentTime;
        if (Math.floor(t) !== Math.floor(this.position) || Math.abs(t - this.position) > 1) this.position = t;
      }
      if (Date.now() - this.lastSessionSave > 15_000) this.saveSession();
    });
    this.audio.addEventListener("ended", () => this.onEnded());
    this.audio.addEventListener("error", () => {
      this.error = "This file couldn't be played. Skipping it.";
      setTimeout(() => (this.error = null), 4000);
      if (this.index < this.queue.length - 1) this.next();
    });

    const ms = navigator.mediaSession;
    if (ms) {
      ms.setActionHandler("play", () => this.play());
      ms.setActionHandler("pause", () => this.pause());
      ms.setActionHandler("nexttrack", () => this.next());
      ms.setActionHandler("previoustrack", () => this.previous());
      ms.setActionHandler("seekto", (d) => d.seekTime != null && this.seek(d.seekTime));
    }
  }

  /** Puts back the queue, song, place and volume from last time, paused. */
  restore(session: Session) {
    this.volume = session.volume;
    this.audio.volume = session.volume;
    this.shuffle = session.shuffle;
    this.repeat = session.repeat;
    const queue = session.queue.filter((p) => app.byPath.has(p));
    if (queue.length === 0) return;
    this.ordered = queue;
    this.queue = queue;
    if (session.queueFromFile && queue.length === session.queue.length) this.savedQueue = queue;
    const current = session.queueSong ?? session.queue[session.queueIndex];
    const i = current ? queue.indexOf(current) : 0;
    this.load(i >= 0 ? i : 0, false, i >= 0 ? session.position : 0);
  }

  private load(i: number, autoplay: boolean, startAt = 0) {
    const path = this.queue[i];
    const file = path ? app.byPath.get(path) : undefined;
    if (!file) return;
    this.index = i;
    this.position = startAt;
    this.duration = file.durationSecs;
    this.audio.src = audioUrl(file.path);
    if (startAt > 0) {
      this.audio.addEventListener("loadedmetadata", () => (this.audio.currentTime = startAt), {
        once: true,
      });
    }
    if (autoplay) {
      this.audio.play().catch(() => {});
      app.markPlayed(file.path);
    }
    this.updateMediaSession(file);
    this.saveSession();
  }

  /** Plays a list of files, starting at one of them. */
  playList(files: LocalFile[], start = 0) {
    if (files.length === 0) return;
    this.shufflePool = null;
    const paths = files.map((f) => f.path);
    this.ordered = paths;
    if (this.shuffle) {
      const first = paths[start];
      this.queue = [first, ...shuffled(paths.filter((_, i) => i !== start))];
      this.load(0, true);
    } else {
      this.queue = paths;
      this.load(start, true);
    }
  }

  /**
   * Plays just one song (picked from search results): it plays and stops,
   * or plays again with Repeat on. With Shuffle on, random songs from the
   * whole library follow it.
   */
  playOne(file: LocalFile) {
    this.ordered = [file.path];
    this.shufflePool = app.sortedFiles.map((f) => f.path);
    this.queue = this.shuffle ? [file.path, ...shuffled(this.shufflePool.filter((p) => p !== file.path))] : [file.path];
    this.load(0, true);
  }

  /** Adds a file to play right after the current one. */
  playNext(file: LocalFile) {
    if (this.index < 0) return this.playList([file]);
    const q = [...this.queue];
    q.splice(this.index + 1, 0, file.path);
    this.queue = q;
    this.ordered.push(file.path);
  }

  play() {
    if (this.index < 0) {
      if (app.files.length) this.playList(app.files);
      return;
    }
    this.audio.play().catch(() => {});
  }
  pause() {
    this.audio.pause();
  }
  toggle() {
    if (this.playing) this.pause();
    else this.play();
  }

  next() {
    if (this.queue.length === 0) return;
    if (this.index < this.queue.length - 1) this.load(this.index + 1, true);
    else if (this.repeat === "all") this.load(0, true);
    else this.pause();
  }

  /** Goes back to the start of the song, or to the previous song if near the start. */
  previous() {
    if (this.audio.currentTime > 3 || this.index <= 0) {
      this.seek(0);
      return;
    }
    this.load(this.index - 1, true);
  }

  private onEnded() {
    if (this.repeat === "one") {
      this.seek(0);
      this.audio.play().catch(() => {});
    } else {
      this.next();
    }
  }

  seek(secs: number) {
    this.audio.currentTime = Math.max(0, secs);
    this.position = this.audio.currentTime;
  }

  setVolume(v: number) {
    this.volume = Math.min(1, Math.max(0, v));
    this.audio.volume = this.volume;
    this.saveSession();
  }

  toggleShuffle() {
    this.shuffle = !this.shuffle;
    const current = this.queue[this.index];
    if (this.shuffle) {
      const rest = (this.shufflePool ?? this.queue).filter((p, i) => (this.shufflePool ? p !== current : i !== this.index));
      this.queue = current ? [current, ...shuffled(rest)] : shuffled(rest);
      this.index = current ? 0 : -1;
    } else {
      this.queue = [...this.ordered];
      this.index = current ? this.queue.indexOf(current) : -1;
      // A song Shuffle picked from the library isn't in the original list: keep just it.
      if (current && this.index < 0) {
        this.queue = [current];
        this.index = 0;
      }
    }
    this.saveSession();
  }

  cycleRepeat() {
    this.repeat = this.repeat === "off" ? "all" : this.repeat === "all" ? "one" : "off";
    this.saveSession();
  }

  /** Called when the Music Folder is re-read: drops files that are gone. */
  pruneMissing() {
    const current = this.queue[this.index];
    if (current && !app.byPath.has(current)) {
      this.audio.pause();
      this.audio.removeAttribute("src");
      this.queue = [];
      this.ordered = [];
      this.index = -1;
    }
  }

  private updateMediaSession(file: LocalFile) {
    const ms = navigator.mediaSession;
    if (!ms || typeof MediaMetadata === "undefined") return;
    ms.metadata = new MediaMetadata({
      title: file.title,
      artist: file.artist,
      album: file.album,
      artwork: [{ src: coverUrl(file.path) }],
    });
  }

  /**
   * Saves where you are. The queue can hold a whole library, so it goes in
   * its own file, written only when it changes; the small session file
   * (song, place, volume) is what gets written every few seconds.
   */
  saveSession() {
    this.lastSessionSave = Date.now();
    if (!sameList(this.queue, this.savedQueue)) {
      this.savedQueue = this.queue;
      invoke("save_json", { name: "queue", value: { queue: this.queue } });
    }
    const session: Session = {
      view: $state.snapshot(app.view),
      queue: [],
      queueSong: this.queue[this.index] ?? null,
      queueIndex: this.index,
      position: this.audio.currentTime || 0,
      volume: this.volume,
      shuffle: this.shuffle,
      repeat: this.repeat,
    };
    invoke("save_json", { name: "session", value: session });
  }
}

/** Comparing is far cheaper than writing a big queue to disk again. */
function sameList(a: string[], b: string[]) {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
  return true;
}

export const player = new Player();
