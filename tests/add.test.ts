import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import AddApp from "../src/ui/AddApp.svelte";
import FirstRun from "../src/ui/FirstRun.svelte";
import { sample, sent } from "./rig";

test("pick a service and add it", async () => {
  render(AddApp, { snap: sample() });
  await userEvent.type(screen.getByLabelText("Address or service"), "what");
  await userEvent.click(screen.getByRole("button", { name: /WhatsApp/ }));
  await userEvent.click(screen.getByRole("button", { name: "Add to Work" }));
  expect(sent).toEqual([
    { type: "addApp", name: "WhatsApp", url: "https://web.whatsapp.com", service: "whatsapp", workspace: "w1", shareWith: null },
  ]);
});

test("a pasted address goes into a new workspace with a shared sign-in", async () => {
  render(AddApp, { snap: sample() });
  await userEvent.type(screen.getByLabelText("Address or service"), "www.example.com/board");
  await userEvent.selectOptions(screen.getByLabelText("Workspace"), "new");
  await userEvent.type(screen.getByLabelText("Workspace name"), "Studio");
  await userEvent.selectOptions(screen.getByLabelText("Sign-in"), "a3");
  await userEvent.click(screen.getByRole("button", { name: "Add to Studio" }));
  expect(sent).toEqual([
    { type: "addApp", name: "example.com", url: "https://www.example.com/board", service: null, workspace: "new:Studio", shareWith: "a3" },
  ]);
});

test("first run: one click or one address", async () => {
  render(FirstRun);
  await userEvent.click(screen.getByRole("button", { name: /Gmail/ }));
  await userEvent.type(screen.getByLabelText("Address"), "nonsense{Enter}");
  await userEvent.clear(screen.getByLabelText("Address"));
  await userEvent.type(screen.getByLabelText("Address"), "a.com{Enter}");
  expect(sent).toEqual([
    { type: "addApp", name: "Gmail", url: "https://mail.google.com", service: "gmail", workspace: "new:Work", shareWith: null },
    { type: "addApp", name: "", url: "a.com", service: null, workspace: "new:Work", shareWith: null },
  ]);
});

test("changing the search forgets the old service and its shared account", async () => {
  render(AddApp, { snap: sample() });
  await userEvent.click(screen.getByRole("button", { name: "Slack" }));
  await userEvent.selectOptions(screen.getByLabelText("Sign-in"), "a3");
  await userEvent.type(screen.getByLabelText("Address or service"), "Gmail{Enter}");
  expect(sent).toEqual([]);
  expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Gmail");
  await userEvent.keyboard("{Enter}");
  expect(sent[0]).toMatchObject({ type: "addApp", service: "gmail", shareWith: null });
});

test("the complete catalog is available and a second panel preserves the draft", async () => {
  const { container, rerender } = render(AddApp, { snap: sample() });
  expect(container.querySelectorAll(".service")).toHaveLength(21);
  await userEvent.click(screen.getByRole("button", { name: "Show all 58 apps" }));
  expect(container.querySelectorAll(".service")).toHaveLength(58);
  await userEvent.click(screen.getByRole("button", { name: "Slack" }));
  await userEvent.type(screen.getByLabelText("Name"), " Studio");
  await rerender({ snap: sample({ panel: "quiet" }) });
  expect(screen.queryByLabelText("New app")).toBeNull();
  expect(screen.getByPlaceholderText("App name or URL")).toBe(screen.getByLabelText("Address or service"));
  await rerender({ snap: sample() });
  expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Slack Studio");
});
