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
}
