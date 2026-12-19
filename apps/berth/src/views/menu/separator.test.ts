import { expect, test } from "vitest";
import type { DockItemView } from "../../lib/snapshot";
import { pinnedAppFollows, separatorAction } from "./separator";

const pinned = (key: string): DockItemView => ({
  kind: "app",
  key,
  name: key,
  iconId: null,
  pinned: true,
  running: false,
  active: false,
  separatorAfter: false,
  files: false,
  attention: false,
  prompt: false,
});

const running = (key: string): DockItemView => ({
  kind: "app",
  key,
  name: key,
  iconId: null,
  pinned: false,
  running: true,
  active: false,
  separatorAfter: false,
  files: false,
  attention: false,
  prompt: false,
});

const userSep: DockItemView = { kind: "separator", removable: true, after: "a" };
const autoSep: DockItemView = { kind: "separator", removable: false, after: null };

test("a separator can be added only when a pinned app follows", () => {
  expect(separatorAction(false, false, true)).toBeNull();
  expect(separatorAction(true, false, false)).toBeNull();
  expect(separatorAction(true, false, true)).toBe("add");
  // An existing separator can be removed even when nothing pinned follows it.
  expect(separatorAction(true, true, false)).toBe("remove");
});

test("the last pinned app is the one with no pinned app after it", () => {
  const items = [pinned("a"), userSep, pinned("b"), autoSep, running("c")];
  expect(pinnedAppFollows(items, "a")).toBe(true);
  expect(pinnedAppFollows(items, "b")).toBe(false);
  expect(pinnedAppFollows(items, "c")).toBe(false);
  expect(pinnedAppFollows(items, "missing")).toBe(false);
});
