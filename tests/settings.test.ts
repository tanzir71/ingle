import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import Settings from "../src/ui/Settings.svelte";
import { sample, sent } from "./rig";

test("one switch changes one setting", async () => {
  const snap = sample();
  render(Settings, { snap });
  await userEvent.click(screen.getByLabelText("Show the sidebar as icons only"));
  await userEvent.selectOptions(screen.getByLabelText("Theme"), "dark");
  await userEvent.selectOptions(screen.getByLabelText(/Closing the window/), "quit");
  expect(sent).toEqual([
    { type: "setSettings", settings: { ...snap.settings, rail: true } },
    { type: "setSettings", settings: { ...snap.settings, theme: "dark" } },
    { type: "setSettings", settings: { ...snap.settings, closeToTray: false } },
  ]);
});
