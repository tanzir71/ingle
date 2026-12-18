import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import Sidebar from "../src/ui/Sidebar.svelte";
import { sample, sent } from "./rig";

const row = (name: string) => screen.getByTitle(name);

test("each app says one thing", () => {
  render(Sidebar, { snap: sample() });
  expect(row("Slack").textContent).toContain("4");
  expect(row("Figma").textContent).toContain("asleep");
  expect(row("Ops board").textContent).toContain("sign in");
  expect(row("Jira").textContent).toContain("stopped");
  expect(row("Linear").querySelector(".dot")).not.toBeNull();
  expect(row("Fieldhouse").getAttribute("aria-current")).toBe("page");
});

test("closed workspaces fold to one line with their count", async () => {
  render(Sidebar, { snap: sample() });
  expect(screen.queryByTitle("Calendar")).toBeNull();
  const personal = screen.getByRole("button", { name: /Personal/ });
  expect(personal.textContent).toContain("3");
  await userEvent.click(personal);
  await userEvent.click(row("Slack"));
  expect(sent).toEqual([{ type: "toggleWorkspace", id: "w2" }, { type: "selectApp", id: "a2" }]);
});

test("even the only workspace has a heading and a standalone creation flow", async () => {
  const snap = sample();
  render(Sidebar, { snap: { ...snap, workspaces: [snap.workspaces[0]] } });
  expect(screen.getByRole("button", { name: "Work" }).getAttribute("aria-expanded")).toBe("true");
  await userEvent.click(row("New workspace"));
  const input = screen.getByRole("textbox", { name: "Workspace name" });
  expect(input.getAttribute("placeholder")).toBe("Name");
  await userEvent.keyboard("  Personal  {Enter}");
  expect(sent).toEqual([{ type: "createWorkspace", name: "Personal" }]);
});

test("the rail names each status and can cancel workspace creation", async () => {
  const snap = sample();
  snap.settings.rail = true;
  render(Sidebar, { snap });
  expect(screen.getByRole("button", { name: "Slack, 4 unread" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "Linear, new" })).toBeTruthy();
  await userEvent.click(row("New workspace"));
  await userEvent.keyboard("Temporary{Escape}");
  expect(screen.queryByLabelText("Workspace name")).toBeNull();
  expect(sent).toEqual([]);
});

test("the first run hides what cannot work yet", () => {
  render(Sidebar, { snap: sample({ view: "firstRun", workspaces: [], later: [] }) });
  expect(screen.queryByTitle("Later")).toBeNull();
  expect(screen.getByTitle("Add app")).toBeTruthy();
});

test("all groups can stay expanded or folded independently, including in the rail", async () => {
  const snap = sample();
  const { rerender } = render(Sidebar, { snap });
  for (const rail of [false, true]) {
    for (let mask = 0; mask < 8; mask++) {
      const workspaces = snap.workspaces.map((w, i) => ({ ...w, expanded: Boolean(mask & (1 << i)) }));
      await rerender({ snap: { ...snap, workspaces, settings: { ...snap.settings, rail } } });
      expect(Boolean(screen.queryByTitle("Slack"))).toBe(Boolean(mask & 1));
      expect(Boolean(screen.queryByTitle("Calendar"))).toBe(Boolean(mask & 2));
      expect(Boolean(screen.queryByTitle("Add app to Night market"))).toBe(Boolean(mask & 4));
      expect(screen.getAllByTitle("New workspace")).toHaveLength(1);
    }
  }
  await userEvent.click(screen.getByRole("button", { name: "Work" }));
  await userEvent.click(screen.getByTitle("Add app to Night market"));
  expect(sent).toEqual([{ type: "toggleWorkspace", id: "w1" }, { type: "openWorkspace", id: "w3" }]);
});
