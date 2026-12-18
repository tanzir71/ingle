import { readFileSync } from "node:fs";
import { beforeAll, expect, test } from "vitest";

type Box = { badge: number | "dot" | null; notes: { title: string; body: string }[] };
const take = () => (window as unknown as { __ingle_take: () => Box }).__ingle_take();
const script = readFileSync("src-tauri/src/page_script.js", "utf8");

beforeAll(() => {
  window.eval(script.replace("__INGLE_SITE__", location.hostname));
});

test("collects notifications once", () => {
  new Notification("Mira", { body: "Hello" });
  expect(take()).toEqual({ badge: null, notes: [{ title: "Mira", body: "Hello" }] });
  expect(take().notes).toEqual([]);
});

test("pages see permission granted", async () => {
  expect(Notification.permission).toBe("granted");
  expect(await Notification.requestPermission()).toBe("granted");
});

test("remembers the badge number", async () => {
  const badge = navigator as unknown as { setAppBadge(n?: number): Promise<void>; clearAppBadge(): Promise<void> };
  await badge.setAppBadge(4);
  expect(take().badge).toBe(4);
  await badge.setAppBadge();
  expect(take().badge).toBe("dot");
  await badge.clearAppBadge();
  expect(take().badge).toBe(0);
});

test("a noisy page cannot fill the memory", () => {
  for (let i = 0; i < 100; i++) new Notification(`n${i}`);
  expect(take().notes).toHaveLength(20);
});

test("running it twice changes nothing", () => {
  const before = (window as unknown as { __ingle_take: unknown }).__ingle_take;
  window.eval(script);
  expect((window as unknown as { __ingle_take: unknown }).__ingle_take).toBe(before);
});

test("ordinary cross-site links use the window policy, while local links and downloads stay put", () => {
  const targetFor = (href: string, download = false) => {
    const a = document.createElement("a");
    a.href = href;
    if (download) a.download = "report";
    document.body.append(a);
    window.addEventListener("click", e => e.preventDefault(), { once: true });
    a.click();
    a.remove();
    return a.target;
  };
  expect(targetFor("https://elsewhere.example/thread")).toBe("_blank");
  expect(targetFor("/thread")).toBe("");
  expect(targetFor("https://elsewhere.example/file", true)).toBe("");
});
