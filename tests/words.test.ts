import { expect, test } from "vitest";
import { clock, dueWord, hostOf, laterOptions, quietOptions, stateWord } from "../src/lib/words";

const at = (y: number, m: number, d: number, h = 0, min = 0) => new Date(y, m - 1, d, h, min).getTime();
const friday = at(2026, 12, 18, 9, 45);

test("one word per state", () => {
  expect(stateWord({ kind: "signIn" })).toBe("sign in");
  expect(stateWord({ kind: "asleep" })).toBe("asleep");
  expect(stateWord({ kind: "quiet" })).toBe("quiet");
  expect(stateWord({ kind: "stopped" })).toBe("stopped");
  expect(stateWord({ kind: "count", value: 3 })).toBeNull();
  expect(stateWord({ kind: "live" })).toBeNull();
});

test("due dates read naturally", () => {
  expect(clock(at(2026, 12, 18, 9, 5))).toBe("9:05");
  expect(dueWord(at(2026, 12, 18, 16), friday)).toBe("16:00");
  expect(dueWord(at(2026, 12, 19, 9), friday)).toBe("Tomorrow");
  expect(dueWord(at(2026, 12, 21, 9), friday)).toBe("Monday");
  expect(dueWord(at(2027, 1, 3, 9), friday)).toBe("3 Jan");
});

test("later options follow the clock", () => {
  expect(laterOptions(friday).map((o) => [o.label, o.at])).toEqual([
    ["This evening", at(2026, 12, 18, 18)],
    ["Tomorrow", at(2026, 12, 19, 9)],
    ["Monday", at(2026, 12, 21, 9)],
    ["No date", null],
  ]);
  expect(laterOptions(at(2026, 12, 18, 17, 30)).map((o) => o.label)).toEqual(["Tomorrow", "Monday", "No date"]);
  expect(laterOptions(at(2026, 12, 20, 10)).map((o) => o.label)).toEqual(["This evening", "Tomorrow", "No date"]);
  expect(laterOptions(at(2026, 12, 21, 10))[2].at).toBe(at(2026, 12, 28, 9));
});

test("quiet options end when they say", () => {
  expect(quietOptions(friday).map((o) => [o.label, o.detail, o.at])).toEqual([
    ["30 minutes", "until 10:15", at(2026, 12, 18, 10, 15)],
    ["1 hour", "until 10:45", at(2026, 12, 18, 10, 45)],
    ["Until tomorrow", "9:00", at(2026, 12, 19, 9)],
    ["Until I turn it off", "", null],
  ]);
});

test("hosts", () => {
  expect(hostOf("https://app.slack.com/x")).toBe("app.slack.com");
  expect(hostOf(null)).toBe("");
});
