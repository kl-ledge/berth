import { describe, expect, it } from "vitest";
import css from "./tokens.css?inline";
import tokens from "../../../../crates/berth-core/tests/fixtures/motion-tokens.json";

const MARKER = "/* Berth motion";

/** The motion block, whitespace collapsed. */
function motionBlock(): string {
  const at = css.indexOf(MARKER);
  expect(at).toBeGreaterThanOrEqual(0);
  return css.slice(at).replace(/\s+/g, " ");
}

describe("motion tokens in tokens.css", () => {
  it("sets every token of the Rust mirror to its value", () => {
    const block = motionBlock();
    for (const [name, value] of Object.entries(tokens)) {
      expect(block, name).toContain(`${name}: ${value};`);
    }
  });

  it("sets no token twice", () => {
    const block = motionBlock();
    for (const name of Object.keys(tokens)) {
      expect(block.split(`${name}:`).length - 1, name).toBe(1);
    }
  });
});
