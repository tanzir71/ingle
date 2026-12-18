import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { expect, test } from "vitest";
import Extensions from "../src/ui/Extensions.svelte";

test("extension consent, listing and removal are scoped to the selected profile", async () => {
  const actions: unknown[] = [];
  let installed = false;
  let consent = false;
  mockIPC((command, args) => {
    if (command === "plugin:dialog|open") return "C:/test/extension";
    if (command === "plugin:dialog|message") return consent ? (args as { buttons: { OkCancelCustom: string[] } }).buttons.OkCancelCustom[0] : "Cancel";
    if (command === "browser_extensions") {
      const { operation } = args as { operation: { type: string } };
      if (operation.type === "list") return installed ? [{ name: "Example", id: "ext1", enabled: true }] : [];
      actions.push(args);
      installed = operation.type === "add";
      return [];
    }
    return null;
  });
  render(Extensions, { appId: "a1", shared: ["Work mail"] });
  const button = (name: string) => screen.getByRole("button", { name });
  await userEvent.click(button("Browser extensions"));
  expect(screen.getByText(/Also applies to Work mail/)).toBeTruthy();
  await userEvent.click(button("Load unpacked extension"));
  expect(actions).toEqual([]);
  consent = true;
  await userEvent.click(button("Load unpacked extension"));
  expect(actions).toEqual([{ appId: "a1", operation: { type: "add", path: "C:/test/extension" } }]);
  expect(screen.getByText("Example")).toBeTruthy();
  await userEvent.click(button("Remove Example"));
  expect(actions.at(-1)).toEqual({ appId: "a1", operation: { type: "remove", id: "ext1" } });
  expect(screen.queryByText("Example")).toBeNull();
});

test("extension errors stay visible in the panel", async () => {
  mockIPC(() => { throw new Error("Choose a folder containing manifest.json"); });
  render(Extensions, { appId: "a1", shared: [] });
  await userEvent.click(screen.getByRole("button", { name: "Browser extensions" }));
  expect((await screen.findByRole("alert")).textContent).toContain("manifest.json");
});
