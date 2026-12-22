import { expect, test } from "vitest";
import { isMenuTarget, targetFromParams } from "./target";

const KEY = "exe:c:\\windows\\explorer.exe";

test("the window's URL names its first target", () => {
  expect(targetFromParams(new URLSearchParams("view=menu&kind=tile&id=3"))).toEqual({ kind: "tile", id: 3 });
  expect(targetFromParams(new URLSearchParams(`view=menu&kind=dockApp&key=${encodeURIComponent(KEY)}`))).toEqual({
    kind: "dockApp",
    key: KEY,
    monitor: null,
  });
  const monitor = "\\\\?\\DISPLAY#A&0";
  expect(targetFromParams(new URLSearchParams(`kind=dockApp&key=k&monitor=${encodeURIComponent(monitor)}`))).toEqual({
    kind: "dockApp",
    key: "k",
    monitor,
  });
  expect(targetFromParams(new URLSearchParams("view=menu&kind=dockBackground"))).toEqual({ kind: "dockBackground" });
});

test("a URL without a usable target names none", () => {
  for (const query of ["view=menu", "kind=tile", "kind=tile&id=x", "kind=dockApp", "kind=other"]) {
    expect(targetFromParams(new URLSearchParams(query))).toBeNull();
  }
});

test("only well-formed targets are accepted from an event", () => {
  expect(isMenuTarget({ kind: "tile", id: 1 })).toBe(true);
  expect(isMenuTarget({ kind: "dockApp", key: KEY, monitor: null })).toBe(true);
  expect(isMenuTarget({ kind: "dockApp", key: KEY, monitor: "B" })).toBe(true);
  expect(isMenuTarget({ kind: "dockBackground" })).toBe(true);
  const malformed = [
    3,
    null,
    "tile",
    { kind: "tile" },
    { kind: "dockApp", key: 2, monitor: null },
    { kind: "dockApp", key: KEY, monitor: 2 },
    { kind: "other" },
  ];
  for (const value of malformed) {
    expect(isMenuTarget(value)).toBe(false);
  }
});
