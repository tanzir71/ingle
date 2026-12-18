import { Menu } from "@tauri-apps/api/menu";
import type { Action, AppView, WorkspaceView } from "../contracts/ipc";

export interface Item {
  text: string;
  action: Action;
}

export function appItems(app: AppView, index: number, count: number, now: number): Item[] {
  const items: Item[] = [];
  if (app.status.kind === "asleep") {
    items.push({ text: "Wake", action: { type: "wake", id: app.id } });
  } else {
    items.push({ text: "Put to sleep", action: { type: "sleep", id: app.id } });
  }
  const scope = { kind: "app" as const, id: app.id };
  if (app.status.kind === "quiet") {
    items.push({ text: "End quiet", action: { type: "endQuiet", scope } });
  } else {
    items.push({ text: "Quiet for 1 hour", action: { type: "startQuiet", scope, until: now + 3_600_000 } });
  }
  if (index > 0) {
    items.push({ text: "Move up", action: { type: "moveApp", id: app.id, index: index - 1 } });
  }
  if (index < count - 1) {
    items.push({ text: "Move down", action: { type: "moveApp", id: app.id, index: index + 1 } });
  }
  return items;
}

export function workspaceItems(all: WorkspaceView[], one: WorkspaceView): Item[] {
  const items: Item[] = [];
  for (const w of all) {
    if (w.id !== one.id) {
      items.push({ text: `Go to ${w.name}`, action: { type: "openWorkspace", id: w.id } });
    }
  }
  if (one.apps.length === 0) {
    items.push({ text: "Remove workspace", action: { type: "removeWorkspace", id: one.id } });
  }
  return items;
}

/** Shows a system menu. Only a system menu can sit above a web page. */
export async function popup(items: Item[], run: (action: Action) => void, extra: { text: string; run: () => void }[] = []) {
  const menu = await Menu.new({
    items: [
      ...items.map((i) => ({ text: i.text, action: () => run(i.action) })),
      ...extra.map((e) => ({ text: e.text, action: e.run })),
    ],
  });
  await menu.popup();
}
