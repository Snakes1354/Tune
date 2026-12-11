# Petal

A light, customizable music player for Windows. It plays the music files on your PC now, and your Spotify Premium music in the next update. It gets out of the way while you game.

## What works now (milestone 1)

- **My Files:** plays MP3, FLAC, M4A, WAV, OGG and Opus from your Music Folder, with real Cover Art (from inside the file, or a `cover.jpg` / `folder.jpg` next to it)
- Browse by Songs, Artists and Albums, with search
- **Liked Files** (♥) and **File Playlists** (+ in the sidebar)
- **Home page** you can customize: show, hide and reorder sections
- **Now Playing view** with a big Cover Art and the queue
- **Mini-Player:** a small always-on-top bar (button at the top right)
- **Themes:** Midnight, Light, OLED Black, Neon, any accent colour, compact mode, your own background picture
- **Shortcut keys** that work inside games (Ctrl+Alt+Space play/pause, Ctrl+Alt+arrows to skip and change volume), plus media keys
- **Resting:** when a full-screen game is in front, Petal hides to the tray and stops drawing; the music keeps playing
- Closing the window hides Petal to the tray; quit from the tray icon's menu
- Reopens where you left off

## Coming next

- Spotify: your playlists, Liked Songs, search and playback through Premium (counts toward Wrapped)
- "Find cover" for files with no Cover Art

## Getting the installer

Every push to `main` builds the installer on GitHub: open the **Actions** tab, click the latest **Build Windows installer** run, and download **Petal-Windows-installer** under Artifacts. Unzip it and run the `-setup.exe`.

Windows may say **"Windows protected your PC"** the first time, because the app isn't signed with a paid certificate. Click **More info**, then **Run anyway**.

## For developers

- Built with [Tauri 2](https://tauri.app) (Rust) and SvelteKit (TypeScript).
- `npm install`, then `npm run tauri dev` to run it, `npm run check` to type-check.
- Words used in the code and docs are defined in [GLOSSARY.md](GLOSSARY.md).
