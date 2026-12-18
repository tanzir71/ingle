import { expect, test } from "vitest";
import { entries, score } from "../src/lib/entries";
import { sample } from "./rig";

const labels = (q: string) => entries(sample(), q).map((e) => e.label);

test("scores the start of the name above the start of a word above the rest", () => {
  expect([score("Night market", "ni"), score("Night market", "ma"), score("Night market", "ark"), score("x", "y")]).toEqual([3, 2, 1, 0]);
});

test("mixes apps, workspaces and saved pages", () => {
  expect(labels("n")).toEqual(["Notion", "Night market", "Notes from supplier call", "Linear", "Calendar", "Personal"]);
  expect(labels("per")).toEqual(["Personal"]);
});

test("says where each result lives and what it is doing", () => {
  const [slack] = entries(sample(), "slack");
  expect(slack).toMatchObject({ detail: "App in Work", right: "4", service: "slack", action: { type: "selectApp", id: "a2" } });
  expect(entries(sample(), "notion")[0].right).toBe("quiet");
  expect(entries(sample(), "person")[0].detail).toBe("Workspace with 1 app");
  expect(entries(sample(), "returns")[0].action).toEqual({ type: "openSaved", id: "s1" });
});

test("an address comes first, but only with an open app", () => {
  expect(entries(sample(), "a.com")[0].action).toEqual({ type: "go", url: "a.com" });
  expect(entries(sample({ active: null }), "a.com")).toEqual([]);
});

test("nothing typed shows the first six", () => {
  expect(entries(sample(), "")).toHaveLength(6);
});

test("saved results identify the day and app", () => {
  const s = sample();
  s.later[0].savedAt = new Date(2026, 11, 15, 12).getTime();
  const result = entries(s, s.later[0].title)[0];
  expect(result.detail).toBe(`Saved from ${s.later[0].appName} on Tuesday`);
});
