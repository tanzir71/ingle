import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import QuietPanel from "../src/ui/QuietPanel.svelte";
import { sample, sent } from "./rig";

test("Quiet starts for the chosen scope and time, and ends", async () => {
  render(QuietPanel, { snap: sample() });
  await userEvent.click(screen.getByLabelText("Everything in Work"));
  await userEvent.click(screen.getByLabelText("Until I turn it off"));
  await userEvent.click(screen.getByRole("button", { name: "Start quiet" }));
  await userEvent.click(screen.getAllByRole("button", { name: "End" })[0]);
  expect(sent).toEqual([
    { type: "startQuiet", scope: { kind: "workspace", id: "w1" }, until: null },
    { type: "endQuiet", scope: { kind: "app", id: "a5" } },
  ]);
});
