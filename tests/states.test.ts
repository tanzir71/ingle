import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import StatePage from "../src/ui/StatePage.svelte";
import { sample, sent } from "./rig";

const at = (i: number) => sample().workspaces[0].apps[i];

test("asleep", async () => {
  render(StatePage, { snap: sample({ view: "asleep" }), app: at(5) });
  expect(screen.getByRole("heading").textContent).toBe("Figma is asleep");
  await userEvent.click(screen.getByRole("button", { name: "Wake Figma" }));
  expect(sent).toEqual([{ type: "wake", id: "a6" }]);
});

test("stopped", async () => {
  render(StatePage, { snap: sample({ view: "stopped" }), app: at(7) });
  expect(screen.getByRole("heading").textContent).toBe("Jira stopped working");
  await userEvent.click(screen.getByRole("button", { name: "Start it again" }));
  expect(sent).toEqual([{ type: "restart", id: "a8" }]);
});

test("Google refused", async () => {
  render(StatePage, { snap: sample({ view: "googleRefused" }), app: at(2) });
  expect(screen.getByRole("heading").textContent).toBe("Google did not accept this sign-in");
  await userEvent.click(screen.getByRole("button", { name: "Open in my browser" }));
  await userEvent.click(screen.getByRole("button", { name: "Try again here" }));
  expect(sent).toEqual([{ type: "openInBrowser" }, { type: "restart", id: "a3" }]);
});
