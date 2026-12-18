import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { shell } from "../src/lib/shell.svelte";
import TopBar from "../src/ui/TopBar.svelte";
import { sample, sent } from "./rig";

test("shows the real address and whose sign-in it is", () => {
  render(TopBar, { snap: sample() });
  const field = screen.getByRole("button", { name: "Go to anything" });
  expect(field.textContent).toContain("app.fieldhouse.io");
  expect(field.textContent).toContain("Its own sign-in");
});

test("type, arrow down, Enter", async () => {
  render(TopBar, { snap: sample() });
  await userEvent.click(screen.getByRole("button", { name: "Go to anything" }));
  await userEvent.keyboard("n{ArrowDown}{Enter}");
  expect(sent).toEqual([{ type: "command", height: 0 }, { type: "openWorkspace", id: "w3" }]);
  expect(screen.queryByRole("listbox")).toBeNull();
});

test("Escape closes the list and gives the page its place back", async () => {
  render(TopBar, { snap: sample() });
  await userEvent.click(screen.getByRole("button", { name: "Go to anything" }));
  await userEvent.keyboard("{Escape}");
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(sent[0]).toEqual({ type: "command", height: 0 });
});

test("the buttons send their action", async () => {
  render(TopBar, { snap: sample() });
  for (const name of ["Back", "Forward", "Reload"]) await userEvent.click(screen.getByRole("button", { name }));
  expect(sent.map((a) => a.type)).toEqual(["back", "forward", "reload"]);
});

test("reopening with the shortcut starts a fresh query", async () => {
  render(TopBar, { snap: sample() });
  await userEvent.click(screen.getByLabelText("Go to anything"));
  await userEvent.keyboard("n{ArrowDown}{Escape}");
  await shell.shortcut("command");
  expect((screen.getByRole("combobox") as HTMLInputElement).value).toBe("");
  await userEvent.keyboard("{Enter}");
  expect(sent.at(-1)).toEqual({ type: "selectApp", id: "a1" });
});

test.each([["asleep", "Asleep"], ["stopped", "Stopped"], ["googleRefused", "Google sign-in"]] as const)(
  "%s explains the recovery state", (view, note) => {
    render(TopBar, { snap: sample({ view }) });
    expect(screen.getByLabelText("Go to anything").textContent).toContain(note);
  },
);

test("the sign-in address shows the path without credentials, query or fragment", () => {
  render(TopBar, { snap: sample({ url: "https://u:secret@example.com/login?key=secret#secret", strip: { kind: "signedOut", value: 0 } }) });
  const text = screen.getByLabelText("Go to anything").textContent;
  expect(text).toContain("example.com/login");
  expect(text).not.toContain("secret");
});
