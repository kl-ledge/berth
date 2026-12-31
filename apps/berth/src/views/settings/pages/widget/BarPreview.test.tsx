// @vitest-environment jsdom
import { manifestFor, type WidgetManifest } from "@berth/widgets";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { ExternalWidget } from "../../../../lib/snapshot";
import { snapshot } from "../../testing";
import { BarPreview } from "./BarPreview";
import { readLine } from "./readLine";

const countdown = snapshot.external[0] as ExternalWidget;
const now = new Date(2026, 11, 31, 10, 0);
const strip = () => screen.getByRole("group", { name: /^Aperçu de .* dans la barre$/ });
/** The strip of the installed widget, once Rust has read `line`. */
const read = (line: Parameters<typeof readLine>[1]) => {
  const shown = readLine(countdown, line);
  render(<BarPreview manifest={shown.manifest} snapshot={shown.snapshot(snapshot)} now={now} />);
};

afterEach(cleanup);

test("one of Berth's widgets is drawn by its own bar view, out of reach", () => {
  render(<BarPreview manifest={manifestFor("network") as WidgetManifest} snapshot={snapshot} now={now} />);
  expect(strip().querySelector('[inert] [role="group"]')?.getAttribute("aria-label")).toBe("Réseau");
});

test("a widget with nothing to show says so", () => {
  render(<BarPreview manifest={manifestFor("music") as WidgetManifest} snapshot={{ ...snapshot, media: null }} now={now} />);
  expect(strip().textContent).toBe("Rien à montrer pour le moment.");
});

test("a view that fails leaves the widget's name", () => {
  const broken = {
    ...manifestFor("network"),
    select: () => {
      throw new Error("select");
    },
  } as unknown as WidgetManifest;
  render(<BarPreview manifest={broken} snapshot={snapshot} now={now} />);
  expect(strip().textContent).toBe("Réseau");
});

test("an installed widget: its icon and name before its first line, then the line, or nothing", () => {
  read(undefined);
  expect(strip().textContent).toBe("Compte à rebours");
  expect(strip().querySelector("path")).not.toBeNull();
  cleanup();
  read({ parts: [{ text: "44 j", tone: "normal", strong: true, shrink: false }], title: null, menu: [] });
  expect(strip().textContent).toBe("44 j");
  cleanup();
  read(null);
  expect(strip().textContent).toBe("Rien à montrer pour le moment.");
});
