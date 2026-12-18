import { expect, test } from "vitest";
import { shell } from "../src/lib/shell.svelte";
import { answer, sample, sent } from "./rig";

test("do keeps the answer", async () => {
  answer.snapshot = sample({ view: "settings" });
  await shell.do({ type: "show", view: "settings" });
  expect(shell.snap?.view).toBe("settings");
});

test("the command shortcut opens and closes the list", async () => {
  await shell.shortcut("command");
  expect(shell.commandOpen).toBe(true);
  await shell.shortcut("command");
  expect(shell.commandOpen).toBe(false);
  expect(sent).toEqual([{ type: "command", height: 0 }]);
});

test("the save shortcut opens Later with the options, only on a web page", async () => {
  await shell.shortcut("later");
  expect([shell.saving, sent]).toEqual([true, [{ type: "panel", panel: "later" }]]);
  shell.snap = sample({ view: "settings" });
  await shell.save();
  expect(shell.saving).toBe(false);
});

test("a panel button closes its own panel", async () => {
  shell.snap = sample({ panel: "quiet" });
  await shell.togglePanel("quiet");
  shell.snap = sample({ panel: "quiet" });
  await shell.togglePanel("app");
  expect(sent).toEqual([{ type: "panel", panel: null }, { type: "panel", panel: "app" }]);
});
