import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import App from "../src/App.svelte";
import { shell } from "../src/lib/shell.svelte";
import { sample, sent } from "./rig";

test("each view shows its page", async () => {
  const heads: [Parameters<typeof sample>[0], string][] = [
    [{ view: "firstRun" }, "Add the first app you never close"],
    [{ view: "addApp" }, "Add an app"],
    [{ view: "settings" }, "Settings"],
    [{ view: "asleep", active: "a6" }, "Figma is asleep"],
    [{ view: "closing", closing: [4, 6] }, "Closing your apps"],
  ];
  render(App);
  for (const [change, head] of heads) {
    shell.snap = sample(change);
    await expect.poll(() => screen.queryAllByRole("heading").map((h) => h.textContent)).toContain(head);
  }
  expect(screen.getByText("Saving sign-ins. 4 of 6 done.")).toBeTruthy();
});

test("a web page leaves the page area empty", () => {
  shell.snap = sample();
  render(App);
  expect(document.querySelector("main")?.textContent?.trim()).toBe("");
});

test("strips, panels, errors and theme", async () => {
  shell.snap = sample({ strip: { kind: "signedOut", value: new Date(2026, 11, 18, 9, 12).getTime() }, active: "a7", panel: "app", error: "Oops" });
  shell.snap.settings.theme = "dark";
  render(App);
  expect(screen.getByText("Ops board signed you out at 9:12. Sign in below. Your other apps are not affected.")).toBeTruthy();
  expect(screen.getByRole("complementary", { name: "App settings" })).toBeTruthy();
  expect(screen.getByRole("alert").textContent?.trim()).toBe("Oops");
  await userEvent.click(screen.getByRole("button", { name: "Dismiss error" }));
  expect(screen.queryByRole("alert")).toBeNull();
  expect(document.documentElement.dataset.theme).toBe("dark");
  await userEvent.click(screen.getByRole("button", { name: "Hide this message" }));
  expect(sent).toEqual([{ type: "dismissStrip" }]);
});
