import { expect, test } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { DockView } from "../../lib/snapshot";
import { dockItems } from "./dockItems";

const all = fixture.dock as DockView;
const own = all.items.slice(0, 1);
const dock: DockView = { ...all, screens: [{ monitor: "B", items: own }] };

test("a dock with its own list shows it", () => {
  expect(dockItems(dock, "B")).toBe(own);
});

test("any other dock shows every open app", () => {
  expect(dockItems(dock, "A")).toBe(dock.items);
  expect(dockItems(dock, null)).toBe(dock.items);
});
