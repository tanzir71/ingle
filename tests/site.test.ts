import { existsSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

const html = readFileSync("site/index.html", "utf8");
const css = readFileSync("site/style.css", "utf8");
const page = new DOMParser().parseFromString(html, "text/html");

test("every file the page names exists", () => {
  const names = [...page.querySelectorAll("img, link[href]")].map((e) => e.getAttribute("src") ?? e.getAttribute("href")!);
  const fonts = [...css.matchAll(/url\("([^"]+)"\)/g)].map((m) => m[1]);
  expect(names.length + fonts.length).toBeGreaterThan(8);
  for (const name of [...names, ...fonts]) expect(existsSync(`site/${name}`), name).toBe(true);
});

test("every link inside the page has a target", () => {
  for (const a of page.querySelectorAll<HTMLAnchorElement>('a[href^="#"]')) {
    expect(page.querySelector(a.getAttribute("href")!), a.getAttribute("href")!).not.toBeNull();
  }
});

test("images have sizes and an alt text", () => {
  for (const img of page.querySelectorAll("img")) {
    expect(img.hasAttribute("alt") && img.hasAttribute("width") && img.hasAttribute("height"), img.outerHTML).toBe(true);
  }
});

test("one headline, and the words of the design", () => {
  expect([...page.querySelectorAll("h1")].map((h) => h.textContent)).toEqual(["A browser for the apps you never close"]);
  expect([...page.querySelectorAll("h2")].map((h) => h.textContent)).toEqual([
    "Still signed in on Monday", "One workspace open, the rest in view", "One field to go anywhere",
    "What Ingle will not promise", "Open source, all of it",
  ]);
});

test("loads nothing from other servers", () => {
  expect(/(src|href)="https?:[^"]+\.(css|js|woff2?|png|svg)"/.test(html)).toBe(false);
  expect(page.querySelector("script")).toBeNull();
  expect(css.includes("http")).toBe(false);
});
