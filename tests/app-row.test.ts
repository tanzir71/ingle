import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import type { AppView, Status } from "../src/contracts/ipc";
import AppRow from "../src/ui/AppRow.svelte";
import { sample } from "./rig";

const app = (status: Status): AppView => ({ ...sample().workspaces[0].apps[1], status });
const show = (status: Status, selected = false) => {
  const onselect = vi.fn();
  const onmenu = vi.fn();
  render(AppRow, { app: app(status), selected, onselect, onmenu });
  return { row: screen.getByTitle("Slack"), onselect, onmenu };
};

test("a count, with the tile letter and the name", () => {
  const { row } = show({ kind: "count", value: 12 });
  expect(row.querySelector(".tile")?.textContent).toBe("S");
  expect(row.querySelector(".count")?.textContent).toBe("12");
  expect(row.className).toContain("unread");
});

test("a word instead of a count", () => {
  const { row } = show({ kind: "signIn" });
  expect(row.querySelector(".word")?.textContent).toBe("sign in");
  expect(row.querySelector(".word")?.className).toContain("alert");
  expect(row.querySelector(".count")).toBeNull();
});

test("click selects, right click opens the menu", async () => {
  const { row, onselect, onmenu } = show({ kind: "live" }, true);
  expect(row.getAttribute("aria-current")).toBe("page");
  await userEvent.click(row);
  await userEvent.pointer({ keys: "[MouseRight]", target: row });
  expect([onselect.mock.calls.length, onmenu.mock.calls.length]).toEqual([1, 1]);
});
