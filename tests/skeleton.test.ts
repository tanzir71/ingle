import { render, screen } from "@testing-library/svelte";
import { expect, test } from "vitest";
import App from "../src/App.svelte";

test("the interface starts", () => {
  render(App);
  expect(document.body.innerHTML).not.toBe("");
  expect(screen).toBeTruthy();
});
