import { expect, test } from "vitest";
import { appItems, workspaceItems } from "../src/lib/menus";
import { sample } from "./rig";

const [work, , market] = sample().workspaces;
const texts = (items: { text: string }[]) => items.map((i) => i.text);

test("app menu follows the state and the place of the app", () => {
  expect(texts(appItems(work.apps[0], 0, 8, 0))).toEqual(["Put to sleep", "Quiet for 1 hour", "Move down"]);
  expect(texts(appItems(work.apps[4], 4, 8, 0))).toEqual(["Put to sleep", "End quiet", "Move up", "Move down"]);
  expect(texts(appItems(work.apps[5], 7, 8, 0))).toEqual(["Wake", "Quiet for 1 hour", "Move up"]);
  expect(appItems(work.apps[0], 0, 8, 1000)[1].action).toEqual({
    type: "startQuiet", scope: { kind: "app", id: "a1" }, until: 3_601_000,
  });
});

test("only an empty workspace can be removed", () => {
  const all = sample().workspaces;
  expect(texts(workspaceItems(all, work))).toEqual(["Go to Personal", "Go to Night market"]);
  expect(texts(workspaceItems(all, market))).toEqual(["Go to Work", "Go to Personal", "Remove workspace"]);
});
