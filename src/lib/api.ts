import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { COMMAND, EVENT_SHORTCUT, EVENT_SNAPSHOT, type Action, type Shortcut, type Snapshot } from "../contracts/ipc";

export function act(action: Action): Promise<Snapshot> {
  return invoke<Snapshot>(COMMAND, { action });
}

export function onSnapshot(fn: (snapshot: Snapshot) => void): Promise<UnlistenFn> {
  return listen<Snapshot>(EVENT_SNAPSHOT, (event) => fn(event.payload));
}

export function onShortcut(fn: (name: Shortcut) => void): Promise<UnlistenFn> {
  return listen<Shortcut>(EVENT_SHORTCUT, (event) => fn(event.payload));
}
