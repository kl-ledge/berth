// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, expect, test } from "vitest";
import { applyAccent as rawApply, initialAccent, useRootAccent } from "./accent";
import type { AccentView } from "./snapshot";

const pair = (accent: string, ink: string, hover: string, adjusted = false) => ({ accent, ink, hover, adjusted });
const sage: AccentView = { light: pair("#4a7c59", "#ffffff", "#3f6b4c"), dark: pair("#8fbf9f", "#10200f", "#a3cdb2") };
const blue: AccentView = { light: pair("#2f5fd0", "#ffffff", "#2552b9"), dark: pair("#7ea2ff", "#0b1633", "#93b2ff") };

const root = document.documentElement;
const stops: (() => void)[] = [];
/** `applyAccent`, stopped after the test so that no observer leaks into the next. */
const applyAccent = (view: AccentView | undefined) => {
  const stop = rawApply(view);
  stops.push(stop);
  return stop;
};
const get = (name: string) => root.style.getPropertyValue(name);

beforeEach(() => {
  root.removeAttribute("style");
  root.dataset.theme = "light";
  window.history.replaceState({}, "", "/");
});
afterEach(() => {
  cleanup();
  while (stops.length) stops.pop()?.();
});

test("the current theme's pair lands on every token the accent drives", () => {
  applyAccent(sage);
  expect(get("--at-coral")).toBe("#4a7c59");
  expect(get("--at-coral-ink")).toBe("#ffffff");
  expect(get("--primary")).toBe("#4a7c59");
  expect(get("--primary-hover")).toBe("#3f6b4c");
  expect(get("--sidebar-primary")).toBe("#4a7c59");
  expect(get("--ide-tab-front")).toBe("#4a7c59");
  expect(get("--primary-foreground")).toBe("#ffffff");
  expect(get("--sidebar-primary-foreground")).toBe("#ffffff");
});

test("the dark pair is worn in the dark theme", () => {
  root.dataset.theme = "dark";
  applyAccent(sage);
  expect(get("--at-coral")).toBe("#8fbf9f");
  expect(get("--at-coral-ink")).toBe("#10200f");
});

test("a change of data-theme re-applies the other pair", async () => {
  const stop = applyAccent(sage);
  expect(get("--at-coral")).toBe("#4a7c59");
  root.dataset.theme = "dark";
  await act(async () => {});
  expect(get("--at-coral")).toBe("#8fbf9f");
  stop();
  root.dataset.theme = "light";
  await act(async () => {});
  expect(get("--at-coral")).toBe("#8fbf9f");
});

test("nothing is set without a view and without an accent in the URL", () => {
  applyAccent(undefined);
  expect(get("--at-coral")).toBe("");
});

test("the window URL's accentset dresses the first paint, before any snapshot", () => {
  window.history.replaceState({}, "", "/?view=bar&accentset=4a7c59,ffffff,3f6b4c,8fbf9f,10200f,a3cdb2");
  expect(initialAccent()).toEqual({
    light: pair("#4a7c59", "#ffffff", "#3f6b4c"),
    dark: pair("#8fbf9f", "#10200f", "#a3cdb2"),
  });
  applyAccent(undefined);
  expect(get("--at-coral")).toBe("#4a7c59");
});

test("a malformed accentset is ignored", () => {
  window.history.replaceState({}, "", "/?accentset=zz,1,2");
  expect(initialAccent()).toBeUndefined();
});

test("a new snapshot's accent updates the tokens without remounting", () => {
  let mounts = 0;
  function Root({ view }: { view: AccentView }) {
    useRootAccent(view);
    mounts += 1;
    return <p>root</p>;
  }
  const { rerender, container } = render(<Root view={sage} />);
  const node = container.querySelector("p");
  expect(get("--at-coral")).toBe("#4a7c59");
  rerender(<Root view={blue} />);
  expect(get("--at-coral")).toBe("#2f5fd0");
  expect(container.querySelector("p")).toBe(node);
  expect(mounts).toBe(2);
});
