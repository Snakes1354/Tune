// Shapes shared across the app. Names follow GLOSSARY.md.

/** A music file in the Music Folder (see "Local File" in GLOSSARY.md). */
export interface LocalFile {
  path: string;
  title: string;
  artist: string;
  album: string;
  trackNumber: number | null;
  durationSecs: number;
  format: string;
  modified: number;
}

export type ThemeId = "midnight" | "light" | "oled" | "neon";
export type HomeSectionId = "recent" | "albums" | "artists" | "liked";
export type ShortcutAction = "playPause" | "next" | "previous" | "volumeUp" | "volumeDown";
export type RepeatMode = "off" | "all" | "one";

export interface HomeSection {
  id: HomeSectionId;
  visible: boolean;
}

export interface Settings {
  theme: ThemeId;
  accent: string;
  musicFolder: string | null;
  compact: boolean;
  backgroundImage: string | null;
  startWithWindows: boolean;
  /** Rest automatically while a full-screen program is running. */
  autoRest: boolean;
  homeSections: HomeSection[];
  shortcuts: Record<ShortcutAction, string>;
}

/** A playlist of Local Files, saved only on this PC. */
export interface FilePlaylist {
  id: string;
  name: string;
  paths: string[];
}

export interface SavedData {
  likedFiles: string[];
  filePlaylists: FilePlaylist[];
  /** Most recent first. */
  recentlyPlayed: string[];
}

/** Where the user left off, restored when Petal opens. */
export interface Session {
  view: View;
  queue: string[];
  queueIndex: number;
  position: number;
  volume: number;
  shuffle: boolean;
  repeat: RepeatMode;
}

export type View =
  | { kind: "home" }
  | { kind: "spotify" }
  | { kind: "files"; list: "songs" | "artists" | "albums" | "liked" }
  | { kind: "artist"; name: string }
  | { kind: "album"; name: string; artist: string }
  | { kind: "playlist"; id: string }
  | { kind: "settings" };

export const THEMES: { id: ThemeId; name: string }[] = [
  { id: "midnight", name: "Midnight" },
  { id: "light", name: "Light" },
  { id: "oled", name: "OLED Black" },
  { id: "neon", name: "Neon" },
];

export const SECTION_NAMES: Record<HomeSectionId, string> = {
  recent: "Recently played",
  albums: "Your albums",
  artists: "Your artists",
  liked: "Liked Files",
};

export const SHORTCUT_NAMES: Record<ShortcutAction, string> = {
  playPause: "Play / pause",
  next: "Next song",
  previous: "Previous song",
  volumeUp: "Volume up",
  volumeDown: "Volume down",
};

export const DEFAULT_SETTINGS: Settings = {
  theme: "midnight",
  accent: "#7c5cff",
  musicFolder: null,
  compact: false,
  backgroundImage: null,
  startWithWindows: false,
  autoRest: true,
  homeSections: [
    { id: "recent", visible: true },
    { id: "albums", visible: true },
    { id: "artists", visible: true },
    { id: "liked", visible: true },
  ],
  shortcuts: {
    playPause: "Control+Alt+Space",
    next: "Control+Alt+ArrowRight",
    previous: "Control+Alt+ArrowLeft",
    volumeUp: "Control+Alt+ArrowUp",
    volumeDown: "Control+Alt+ArrowDown",
  },
};

export const DEFAULT_DATA: SavedData = { likedFiles: [], filePlaylists: [], recentlyPlayed: [] };

export const DEFAULT_SESSION: Session = {
  view: { kind: "home" },
  queue: [],
  queueIndex: -1,
  position: 0,
  volume: 0.8,
  shuffle: false,
  repeat: "off",
};
