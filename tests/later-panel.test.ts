import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { shell } from "../src/lib/shell.svelte";
import LaterPanel from "../src/ui/LaterPanel.svelte";
import { sample, sent } from "./rig";

test("Later groups by when it comes back", async () => {
  render(LaterPanel, { snap: sample() });
  const heads = [...document.querySelectorAll(".panel-label")].map((e) => e.textContent);
  expect(heads).toEqual(["Back now", "Coming back", "No date"]);
  await userEvent.click(screen.getByText("Returns policy, final wording"));
  await userEvent.click(screen.getByRole("button", { name: "Remove Notes from supplier call" }));
  expect(sent).toEqual([{ type: "openSaved", id: "s1" }, { type: "removeSaved", id: "s3" }]);
});

test("Later saves the current page with a time", async () => {
  shell.saving = true;
  render(LaterPanel, { snap: sample() });
  expect(screen.getByText("# launch-week")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: /No date/ }));
  expect(sent).toEqual([{ type: "saveLater", due: null }]);
  expect(shell.saving).toBe(false);
});
