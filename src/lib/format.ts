// Pure display-formatting helpers for the settings UI.

import type { AppMode } from "./types";

export function truncateText(text: string, max: number): string {
  const collapsed = text.replace(/\s+/g, " ");
  return collapsed.length > max ? collapsed.slice(0, max) + "…" : collapsed;
}

export function modeLabel(mode: AppMode): string {
  return mode === "dictate" ? "Dictate" : mode === "translate" ? "Translate" : "Command";
}

export function formatHistoryTime(iso: string): string {
  const d = new Date(iso);
  return d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
}
