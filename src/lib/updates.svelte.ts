// In-app updates: Petal looks for a newer version on its GitHub Releases
// page and installs it when the user clicks. Updates are signed, and the
// updater refuses any that weren't signed with Petal's own key.

import { check, type Update } from "@tauri-apps/plugin-updater";
import { app } from "./state.svelte";
import { player } from "./player.svelte";

export type UpdateStatus = "idle" | "checking" | "upToDate" | "available" | "downloading" | "installing" | "error";

class Updates {
  status = $state<UpdateStatus>("idle");
  /** The newer version's number, e.g. "0.4.0". */
  version = $state<string | null>(null);
  /** What changed, as written on the release. */
  notes = $state<string | null>(null);
  /** Download progress from 0 to 1, or -1 when the size isn't known. */
  progress = $state(0);
  error = $state<string | null>(null);
  private found: Update | null = null;

  get available() {
    return this.status === "available";
  }

  /** Looks for a newer version. `quiet` hides failures (used at startup). */
  async check(quiet = false) {
    if (this.status === "checking" || this.status === "downloading" || this.status === "installing") return;
    this.status = "checking";
    this.error = null;
    try {
      this.found = await check({ timeout: 20_000 });
      if (this.found) {
        this.version = this.found.version;
        this.notes = this.found.body?.trim() || null;
        this.status = "available";
      } else {
        this.status = "upToDate";
      }
    } catch (e) {
      this.status = quiet ? "idle" : "error";
      if (!quiet) this.error = "Couldn't check for updates. Check your internet connection and try again. (If no version has been published on GitHub yet, there's nothing to find.)";
      console.warn("update check failed", e);
    }
  }

  /** Downloads and installs the update; Petal closes and the installer reopens it. */
  async install() {
    const update = this.found;
    if (!update) return;
    this.status = "downloading";
    this.progress = 0;
    this.error = null;
    player.saveSession();
    let total = 0;
    let got = 0;
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0;
          this.progress = total ? 0 : -1;
        } else if (event.event === "Progress") {
          got += event.data.chunkLength;
          if (total) this.progress = Math.min(1, got / total);
        } else if (event.event === "Finished") {
          this.status = "installing";
        }
      });
    } catch (e) {
      this.status = "error";
      this.error = `The update didn't install: ${String((e as Error)?.message ?? e)}`;
    }
  }

  /** At startup, if allowed in Settings: one quiet check, after Petal has settled and not mid-game. */
  checkSoon() {
    if (!app.settings.checkForUpdates) return;
    const tryNow = () => {
      if (app.resting) setTimeout(tryNow, 60_000);
      else this.check(true);
    };
    setTimeout(tryNow, 15_000);
  }
}

export const updates = new Updates();
