import { expect, test } from "vitest";
import type { DockItemView } from "../../lib/snapshot";
import { dragLayout, rankMove } from "./reorder";

const app = (key: string, pinned: boolean): DockItemView => ({
  kind: "app",
  key,
  name: key,
  iconId: null,
  pinned,
  running: !pinned,
  active: false,
  separatorAfter: false,
  files: false,
  attention: false,
  prompt: false,
});
const AUTO: DockItemView = { kind: "separator", removable: false, after: null };
const REST = { base: 32, gap: 12 };

test("with no pinned app, a running app dropped anywhere is pinned first", () => {
  // The core shows no automatic separator then: a from 16, b from 60 (centre 76).
  const items = [app("a", false), app("b", false)];
  expect(dragLayout(items, REST, "b", 20)).toEqual({ slot: 0, offsets: [44, -56] });
  expect(dragLayout(items, REST, "b", 90)).toEqual({ slot: 0, offsets: [44, 14] });
});

test("an unknown app is not dragged", () => {
  expect(dragLayout([app("a", true)], REST, "z", 10)).toEqual({ slot: null, offsets: [0] });
});

test("rankMove stays among the pinned apps, a running one only goes left", () => {
  const items = [app("a", true), app("b", true), AUTO, app("c", false)];
  expect(rankMove(items, "a", 1)).toBe(1);
  expect(rankMove(items, "b", 1)).toBeNull();
  expect(rankMove(items, "c", -1)).toBe(2);
  expect(rankMove(items, "c", 1)).toBeNull();
  expect(rankMove(items, "z", -1)).toBeNull();
});
