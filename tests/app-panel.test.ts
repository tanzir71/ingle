import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import AppPanel from "../src/ui/AppPanel.svelte";
import { sample, sent } from "./rig";

test("App panel edits one thing at a time and asks before it deletes", async () => {
  const snap = sample();
  const gmail = snap.workspaces[0].apps[2];
  render(AppPanel, { snap, app: gmail });
  await userEvent.click(screen.getByLabelText("Notifications"));
  expect(sent[0]).toEqual({
    type: "editApp", id: "a3", name: "Gmail", url: "https://mail.google.com/", workspace: "w1", shareWith: "a9",
    notifications: false, showCount: true, keepAwake: false,
  });
  await userEvent.click(screen.getByRole("button", { name: "Remove app" }));
  await expect.poll(() => sent.at(-1)).toEqual({ type: "removeApp", id: "a3" });
});
