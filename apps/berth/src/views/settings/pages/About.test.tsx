// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { About } from "./About";

afterEach(cleanup);

test("shows the logo, the name and the version of the snapshot", () => {
  const { container } = render(<About version="0.1.0" />);
  expect(screen.getByText("Berth")).toBeTruthy();
  expect(screen.getByText("Version 0.1.0")).toBeTruthy();
  const logo = container.querySelector("svg");
  expect(logo?.getAttribute("width")).toBe("48");
});
