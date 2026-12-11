// Puts the look from Settings onto the page as CSS colour and size names
// (see app.css), so every part of Petal follows it.

import { FONTS, ROUNDNESS, type Settings } from "./types";

/** Black or white, whichever reads better on a colour. */
export function textOn(hex: string): string {
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const v = c / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return lum > 0.45 ? "#111111" : "#ffffff";
}

/** Whether a colour is light (so glass over it should be light too). */
function isLight(hex: string): boolean {
  return textOn(hex) === "#111111";
}

/** Glass mode: see-through frosted panes tinted with the user's colour. */
function applyGlass(s: Settings) {
  const root = document.documentElement;
  const css = root.style;
  root.classList.toggle("glass", s.glass);
  // Live blur is only worth its cost over a picture: over the smooth colour
  // wash it looks the same without it (see app.css).
  root.classList.toggle("glass-pic", s.glass && !!s.backgroundImage);
  if (!s.glass) return;
  const light = s.theme === "light" || (s.theme === "custom" && isLight(s.customColours.background));
  const tint = s.glassColour;
  // Without blur (Effects off) the panes need to be less see-through to stay readable.
  const a = (n: number) => (s.effects ? n : Math.min(0.92, n + 0.3)).toFixed(2);
  css.setProperty("--glass-tint", tint);
  css.setProperty("--frost", `${s.glassFrost}px`);
  if (light) {
    css.setProperty("--glass-fill", `color-mix(in srgb, ${tint} 16%, rgb(255 255 255 / ${a(0.5)}))`);
    css.setProperty("--glass-fill-2", `color-mix(in srgb, ${tint} 12%, rgb(255 255 255 / ${a(0.68)}))`);
    css.setProperty("--glass-edge", "rgb(255 255 255 / 0.7)");
    css.setProperty("--glass-shine", "rgb(255 255 255 / 0.8)");
    css.setProperty("--glass-line", "rgb(0 0 0 / 0.08)");
  } else {
    css.setProperty("--glass-fill", `color-mix(in srgb, ${tint} 18%, rgb(16 18 26 / ${a(0.38)}))`);
    css.setProperty("--glass-fill-2", `color-mix(in srgb, ${tint} 22%, rgb(28 30 40 / ${a(0.62)}))`);
    css.setProperty("--glass-edge", "rgb(255 255 255 / 0.14)");
    css.setProperty("--glass-shine", "rgb(255 255 255 / 0.16)");
    css.setProperty("--glass-line", "rgb(255 255 255 / 0.1)");
  }
  // The soft colour wash the glass sits on (when there's no background picture).
  css.setProperty(
    "--glass-mesh",
    [
      `radial-gradient(55% 75% at 12% 18%, color-mix(in srgb, ${tint} 70%, transparent), transparent 70%)`,
      `radial-gradient(50% 65% at 88% 22%, color-mix(in srgb, ${s.accent} 60%, transparent), transparent 70%)`,
      `radial-gradient(60% 60% at 70% 95%, color-mix(in srgb, ${tint} 45%, ${s.accent}), transparent 72%)`,
      `radial-gradient(45% 50% at 25% 85%, color-mix(in srgb, ${s.accent} 35%, transparent), transparent 70%)`,
      "var(--bg)",
    ].join(", "),
  );
}

export function applyLook(s: Settings) {
  const root = document.documentElement;
  const css = root.style;
  root.dataset.theme = s.theme;
  css.setProperty("--accent", s.accent);
  css.setProperty("--on-accent", textOn(s.accent));
  if (s.theme === "custom") {
    css.setProperty("--bg", s.customColours.background);
    css.setProperty("--panel", s.customColours.panel);
    css.setProperty("--text", s.customColours.text);
  } else {
    css.removeProperty("--bg");
    css.removeProperty("--panel");
    css.removeProperty("--text");
  }
  css.setProperty("--font", (FONTS.find((f) => f.id === s.font) ?? FONTS[0]).css);
  css.setProperty("--r", String(ROUNDNESS[s.roundness] ?? 1));
  root.classList.toggle("no-effects", !s.effects);
  root.classList.toggle("compact", s.compact);
  applyGlass(s);
}
