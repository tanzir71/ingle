// Mirror of crates/core/src/contracts/ipc.rs. Planner-owned: cards never edit this file.
// The fixtures in contracts/fixtures prove that both sides agree.
export type Id = string;
/** Milliseconds since 1970-01-01 UTC. */
export type Ms = number;

export type Scope = { kind: "app"; id: Id } | { kind: "workspace"; id: Id } | { kind: "all" };
export type View =
  "page" | "firstRun" | "addApp" | "settings" | "asleep" | "stopped" | "googleRefused" | "closing";
export type Panel = "later" | "quiet" | "app";
export type Strip = { kind: "signedOut"; value: Ms } | { kind: "offline" };
export type Status =
  | { kind: "count"; value: number }
  | { kind: "live" | "dot" | "quiet" | "asleep" | "signIn" | "stopped" };

export interface Settings {
  openAtLogin: boolean;
  reopenApps: boolean;
  closeToTray: boolean;
  keepShortCookies: boolean;
  safeClose: boolean;
  linksInBrowser: boolean;
  theme: "system" | "light" | "dark";
  rail: boolean;
}
export interface AppView {
  id: Id; name: string; url: string; service: string | null; status: Status; sharesWith: Id[];
  notifications: boolean; showCount: boolean; keepAwake: boolean;
}
export interface WorkspaceView { id: Id; name: string; open: boolean; expanded: boolean; count: number; dot: boolean; apps: AppView[] }
export interface SavedView {
  id: Id; title: string; app: Id; appName: string; savedAt: Ms; due: Ms | null; isBack: boolean;
}
export interface QuietView { scope: Scope; name: string; until: Ms | null }
export interface Snapshot {
  workspaces: WorkspaceView[];
  active: Id | null;
  view: View;
  panel: Panel | null;
  strip: Strip | null;
  url: string | null;
  title: string;
  later: SavedView[];
  quiet: QuietView[];
  settings: Settings;
  closing: [done: number, total: number] | null;
  error: string | null;
}

export type Action =
  | { type: "hello" }
  | { type: "addApp"; name: string; url: string; service: string | null; workspace: string; shareWith: Id | null }
  | {
      type: "editApp"; id: Id; name: string; url: string; workspace: Id; shareWith: Id | null;
      notifications: boolean; showCount: boolean; keepAwake: boolean;
    }
  | { type: "removeApp" | "selectApp" | "openWorkspace" | "toggleWorkspace" | "removeWorkspace"; id: Id }
  | { type: "sleep" | "wake" | "restart" | "signOut" | "openSaved" | "removeSaved"; id: Id }
  | { type: "moveApp"; id: Id; index: number }
  | { type: "nextApp"; back: boolean }
  | { type: "createWorkspace"; name: string }
  | { type: "openWorkspaceNumber"; number: number }
  | { type: "renameWorkspace"; id: Id; name: string }
  | { type: "back" | "forward" | "reload" | "openInBrowser" | "dismissStrip" | "quit" | "quitNow" }
  | { type: "go"; url: string }
  | { type: "command"; height: number }
  | { type: "show"; view: View }
  | { type: "panel"; panel: Panel | null }
  | { type: "saveLater"; due: Ms | null }
  | { type: "startQuiet"; scope: Scope; until: Ms | null }
  | { type: "endQuiet"; scope: Scope }
  | { type: "setSettings"; settings: Settings }
  | { type: "exportSetup" | "importSetup"; path: string }
  | { type: "online"; online: boolean };

export const COMMAND = "act";
export const EVENT_SNAPSHOT = "snapshot";
export const EVENT_SHORTCUT = "shortcut";
export type Shortcut = "command" | "later";
