import { describe, expect, it } from "vitest";
import labels from "../../../../crates/berth-core/tests/fixtures/sky-labels.json";
import { SKY_LABEL } from "./icons";

describe("SKY_LABEL", () => {
  it("has the words of sky_label in Rust", () => {
    expect(SKY_LABEL).toEqual(labels);
  });
});
