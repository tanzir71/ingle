import { expect, test } from "vitest";
import { findServices, groups, letterOf, looksLikeAddress, services, tintOf } from "../src/lib/catalog";

test("every service belongs to a known group", () => {
  expect(services).toHaveLength(58);
  for (const s of services) expect(groups).toContain(s.group);
});

test("finds services by part of the name", () => {
  expect(findServices("goo").map((s) => s.id)).toEqual([
    "google-chat", "google-voice", "google-calendar", "google-drive", "google-keep", "google-meet",
  ]);
  expect(findServices("  ")).toHaveLength(58);
  expect(findServices("zzz")).toEqual([]);
});

test("tells addresses from words", () => {
  for (const yes of ["a.com", "https://x.io/y", "localhost:3000", " app.slack.com ", "[::1]:8000/app", "http://devbox", "https://intranet/path"]) expect(looksLikeAddress(yes), yes).toBe(true);
  for (const no of ["", "slack", "two words.com", "end.", ".com", "ftp://a.com", "javascript:alert(1)"]) expect(looksLikeAddress(no), no).toBe(false);
});

test("tiles have a steady colour and letter", () => {
  expect(tintOf("gmail", "Anything")).toBe("clay");
  expect(tintOf(null, "Ops board")).toBe("sky");
  expect(tintOf(null, "Fieldhouse")).toBe("lilac");
  expect([letterOf("slack"), letterOf(" élan"), letterOf("")]).toEqual(["S", "É", "?"]);
});
