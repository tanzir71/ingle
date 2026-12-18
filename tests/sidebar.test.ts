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
  expect(sent).toEqual([{ type: "openWorkspace", id: "w2" }, { type: "selectApp", id: "a2" }]);
});

test("a single workspace needs no heading", () => {
  const snap = sample();
  render(Sidebar, { snap: { ...snap, workspaces: [snap.workspaces[0]] } });
  expect(screen.queryByRole("button", { name: /^Work/ })).toBeNull();
});

test("the first run hides what cannot work yet", () => {
  render(Sidebar, { snap: sample({ view: "firstRun", workspaces: [], later: [] }) });
  expect(screen.queryByTitle("Later")).toBeNull();
  expect(screen.getByTitle("Add app")).toBeTruthy();
});
