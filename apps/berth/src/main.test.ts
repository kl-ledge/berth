import { expect, test } from "vitest";
import main from "./main.tsx?raw";

// The sheet is global and imported nowhere else: without this line no part is ever bare.
test("the entry point loads the « Sans fond » sheet", () => {
  expect(main).toContain('import "./styles/fade.css";');
  expect(main).toContain('import "./styles/bare.css";');
});
