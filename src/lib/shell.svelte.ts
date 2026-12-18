import type { Action, Shortcut, Snapshot } from "../contracts/ipc";
import { act, onShortcut, onSnapshot } from "./api";

/** The state of the interface. Everything that matters comes from Rust in `snap`. */
class Shell {
  snap = $state<Snapshot | null>(null);
  commandOpen = $state(false);
  /** The Later panel shows "bring it back" options for the current page. */
  saving = $state(false);
  now = $state(Date.now());

  async start(): Promise<void> {
    await onSnapshot((s) => (this.snap = s));
    await onShortcut((name) => this.shortcut(name));
    window.addEventListener("online", () => this.do({ type: "online", online: true }));
    window.addEventListener("offline", () => this.do({ type: "online", online: false }));
    setInterval(() => (this.now = Date.now()), 15_000);
    await this.do({ type: "hello" });
  }

  async do(action: Action): Promise<void> {
    this.snap = await act(action);
  }

  async shortcut(name: Shortcut): Promise<void> {
    if (name === "command") {
      this.commandOpen = !this.commandOpen;
      if (!this.commandOpen) await this.closeCommand();
    } else {
      await this.save();
    }
  }

  async closeCommand(): Promise<void> {
    this.commandOpen = false;
    await this.do({ type: "command", height: 0 });
  }

  async save(): Promise<void> {
    this.saving = this.snap?.view === "page";
    await this.do({ type: "panel", panel: "later" });
  }

  async togglePanel(panel: "later" | "quiet" | "app"): Promise<void> {
    this.saving = false;
    await this.do({ type: "panel", panel: this.snap?.panel === panel ? null : panel });
  }
}

export const shell = new Shell();
