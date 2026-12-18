import { expect, test } from "vitest";
import { act } from "../src/lib/api";
import { answer, sent } from "./rig";

test("act sends the action under the name Rust expects", async () => {
  const reply = await act({ type: "selectApp", id: "a2" });
  expect(sent).toEqual([{ type: "selectApp", id: "a2" }]);
  expect(reply).toEqual(answer.snapshot);
});
