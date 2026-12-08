import { expect, test } from "vitest";
import { magnifiedSize, pointerRank, type SlotBox } from "./magnify";

test("magnifiedSize is the base size without a pointer or with magnify off", () => {
  expect(magnifiedSize(2, null, 32, true)).toBe(32);
  expect(magnifiedSize(2, 2.5, 32, false)).toBe(32);
  expect(magnifiedSize(0, null, 27.2, true)).toBe(27.2);
});

test("the item under the pointer reaches 52 px at 100 %", () => {
  expect(magnifiedSize(2, 2.5, 32, true)).toBe(52);
  expect(magnifiedSize(2, 2.5, 48, true)).toBe(78);
});

test("neighbours fall off over 2.6 ranks", () => {
  expect(magnifiedSize(5, 2.5, 32, true)).toBe(32);
  expect(magnifiedSize(3, 2.5, 32, true)).toBe(48);
  expect(magnifiedSize(4, 2.5, 32, true)).toBe(39);
  // Out of reach, a fractional base stays as it is, so far icons do not jump by a rounding.
  expect(magnifiedSize(9, 2.5, 27.2, true)).toBe(27.2);
});

/** The bench's dock at rest: 16 px padding, 12 px gaps, six apps, the separator, two apps. */
function benchSlots(): SlotBox[] {
  const widths = [32, 32, 32, 32, 32, 32, 9, 32, 32];
  let left = 116;
  return widths.map((width) => {
    const slot = { left, right: left + width };
    left += width + 12;
    return slot;
  });
}

/** Slot `index` of `slots`, which the test knows is there. */
function slotAt(slots: SlotBox[], index: number): SlotBox {
  const slot = slots[index];
  if (!slot) throw new Error(`no slot ${index}`);
  return slot;
}

const centre = (slot: SlotBox) => (slot.left + slot.right) / 2;

test("the pointer on an end icon's centre is on that icon's centre rank", () => {
  const slots = benchSlots();
  // Split evenly over the shell, the padding and the narrow separator put these at 0.85 and 8.13.
  expect(pointerRank(centre(slotAt(slots, 0)), slots)).toBe(0.5);
  expect(pointerRank(centre(slotAt(slots, 8)), slots)).toBe(8.5);
});

test("the icon under the pointer is the biggest, at the ends too", () => {
  const slots = benchSlots();
  for (const [index, slot] of slots.entries()) {
    if (index === 6) continue;
    for (let x = slot.left; x < slot.right; x += 1) {
      const sizes = slots.map((_, other) => magnifiedSize(other, pointerRank(x, slots), 32, true));
      for (const [other, size] of sizes.entries()) {
        if (other !== index) expect(sizes[index]).toBeGreaterThanOrEqual(size);
      }
    }
  }
});

test("between two slots the pointer is on their boundary; off the slots, at an end", () => {
  const slots = benchSlots();
  expect(pointerRank(slotAt(slots, 0).right + 6, slots)).toBe(1);
  expect(pointerRank(slotAt(slots, 0).left - 10, slots)).toBe(0);
  expect(pointerRank(slotAt(slots, 8).right + 10, slots)).toBe(9);
  expect(pointerRank(0, [])).toBeNull();
});
