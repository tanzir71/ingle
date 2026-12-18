import { expect, test } from "vitest";
import actions from "../contracts/fixtures/actions.json";
import type { Action } from "../src/contracts/ipc";
import { act } from "../src/lib/api";
import { sample, sent } from "./rig";

test("every action Rust understands passes through unchanged", async () => {
  for (const action of actions as unknown as Action[]) await act(action);
  expect(sent).toEqual(actions);
  expect(new Set(actions.map((a) => a.type)).size).toBe(37);
});

test("the sample has every state a row can show", () => {
  const kinds = sample().workspaces.flatMap((w) => w.apps).map((a) => a.status.kind);
  expect(new Set(kinds)).toEqual(new Set(["live", "count", "dot", "quiet", "asleep", "signIn", "stopped"]));
});
