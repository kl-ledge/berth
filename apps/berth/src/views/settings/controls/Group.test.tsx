// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { Page } from "../Page";
import { Group } from "./Group";

afterEach(cleanup);

test("a target card is marked", () => {
  const { container, rerender } = render(<Group target>row</Group>);
  expect(container.querySelector(".berth-group")?.getAttribute("data-target")).toBe("");
  rerender(<Group>row</Group>);
  expect(container.querySelector(".berth-group")?.hasAttribute("data-target")).toBe(false);
});

test("a page shows its breadcrumb above the title, in the header that drags the window", () => {
  const { container } = render(
    <Page title="Météo" subtitle="" crumb="Réglages › Widgets › Météo">
      <Group>row</Group>
    </Page>,
  );
  const head = container.querySelector(".berth-set-head");
  expect(head?.hasAttribute("data-tauri-drag-region")).toBe(true);
  expect(head?.firstElementChild?.className).toBe("berth-crumb");
  expect(head?.firstElementChild?.textContent).toBe("Réglages › Widgets › Météo");
});
