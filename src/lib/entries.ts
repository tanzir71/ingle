import type { Action, Snapshot } from "../contracts/ipc";
import type { IconName } from "../assets/icons";
import { looksLikeAddress } from "./catalog";
import { stateWord } from "./words";

export interface Entry {
  key: string;
  label: string;
  detail: string;
  right: string;
  icon: IconName | null;
  /** For a tile instead of an icon. */
  service: string | null;
  action: Action;
}

export function score(label: string, query: string): number {
  const q = query.trim().toLowerCase();
  if (!q) return 1;
  const text = label.toLowerCase();
  if (text.startsWith(q)) return 3;
  if (text.split(/[\s.:/-]+/).some((word) => word.startsWith(q))) return 2;
  if (text.includes(q)) return 1;
  return 0;
}

export function entries(s: Snapshot, query: string): Entry[] {
  const list: Entry[] = [];
  for (const w of s.workspaces) {
    for (const app of w.apps) {
      const right = app.status.kind === "count" ? String(app.status.value) : (stateWord(app.status) ?? "");
      list.push({
        key: app.id,
        label: app.name,
        detail: `App in ${w.name}`,
        right,
        icon: null,
        service: app.service,
        action: { type: "selectApp", id: app.id },
      });
    }
  }
  for (const w of s.workspaces) {
    const n = w.apps.length;
    list.push({
      key: w.id,
      label: w.name,
      detail: `Workspace with ${n} ${n === 1 ? "app" : "apps"}`,
      right: "",
      icon: "square",
      service: null,
      action: { type: "openWorkspace", id: w.id },
    });
  }
  for (const saved of s.later) {
    list.push({
      key: saved.id,
      label: saved.title,
      detail: `Saved from ${saved.appName} on ${new Date(saved.savedAt).toLocaleDateString("en", { weekday: "long" })}`,
      right: "",
      icon: "bookmark-simple",
      service: null,
      action: { type: "openSaved", id: saved.id },
    });
  }
  const ranked = list
    .map((entry) => ({ entry, rank: score(entry.label, query) }))
    .filter((item) => item.rank > 0)
    .sort((a, b) => b.rank - a.rank)
    .slice(0, 6)
    .map((item) => item.entry);
  if (looksLikeAddress(query) && s.active !== null) {
    const url = query.trim();
    ranked.unshift({
      key: "go",
      label: url,
      detail: "Open this address in the current app",
      right: "",
      icon: "globe",
      service: null,
      action: { type: "go", url },
    });
  }
  return ranked;
}
