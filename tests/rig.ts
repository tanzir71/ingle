// Shared by all interface tests: the sample snapshot and a fake Rust side.
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach } from "vitest";
import raw from "../contracts/fixtures/snapshot.json";
import type { Action, Snapshot } from "../src/contracts/ipc";
import { shell } from "../src/lib/shell.svelte";

/** The sample with nothing open: no panel, no strip, not closing. */
export function sample(change: Partial<Snapshot> = {}): Snapshot {
  const plain = { panel: null, strip: null, closing: null };
  return { ...structuredClone(raw as unknown as Snapshot), ...plain, ...change };
}

/** Every action the interface sent, in order. */
export const sent: Action[] = [];
/** What the fake Rust side answers. */
export const answer = { snapshot: sample() };

class NoResize {
  observe() {}
  unobserve() {}
  disconnect() {}
}
globalThis.ResizeObserver ??= NoResize as unknown as typeof ResizeObserver;

beforeEach(() => {
  sent.length = 0;
  answer.snapshot = sample();
  shell.snap = answer.snapshot;
  shell.commandOpen = false;
  shell.saving = false;
  mockWindows("main");
  mockIPC((command, payload) => {
    if (command === "act") {
      sent.push((payload as { action: Action }).action);
      return answer.snapshot;
    }
    // Every question is answered with its first button.
    if (command === "plugin:dialog|message") return (payload as { buttons: { OkCancelCustom: string[] } }).buttons.OkCancelCustom[0];
    return null;
  });
});
afterEach(() => clearMocks());
