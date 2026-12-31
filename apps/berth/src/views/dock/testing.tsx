import { render, screen } from "@testing-library/react";
import type { Mock } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { DockView, Surface, ThemeChoice, WornTransparency } from "../../lib/snapshot";
import { DockWindow } from "./DockWindow";

/** The icon the mocked `dock_icon` answers. */
export const ICON = "data:image/png;base64,DOCK";

/** What the mocked bridge answers; {@link resetFake} restores the defaults. */
export const fake = {
  /** The fixture's dock: Explorer, a user separator, Notepad, the automatic separator, Terminal (active). */
  dock: fixture.dock as DockView,
  /** The surface the snapshot carries. */
  surface: "opaque" as Surface,
  /** The theme the snapshot carries. */
  theme: "auto" as ThemeChoice,
  /** The transparency each part wears in the snapshot. */
  worn: fixture.settings.worn as WornTransparency,
  /** What `dock_glass` answers: whether Rust put the acrylic on the plate. */
  glass: false,
};

/**
 * The fixture's snapshot as {@link fake} says it is now.
 * @returns The snapshot, as Rust would send it.
 */
export function snapshotNow() {
  return { ...fixture, dock: fake.dock, settings: { ...fixture.settings, surface: fake.surface, theme: fake.theme, worn: fake.worn } };
}

/**
 * Restores the defaults of {@link fake} and makes `invoke` answer from it.
 * @param invoke - The mocked `invoke` of `@tauri-apps/api/core`.
 */
export function resetFake(invoke: Mock): void {
  fake.dock = fixture.dock as DockView;
  fake.surface = "opaque";
  fake.theme = "auto";
  fake.worn = fixture.settings.worn;
  fake.glass = false;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => {
    switch (name) {
      case "get_snapshot":
        return Promise.resolve(snapshotNow());
      case "dock_icon":
        return Promise.resolve(ICON);
      case "dock_glass":
        return Promise.resolve(fake.glass);
      default:
        return Promise.resolve(undefined);
    }
  });
}

/**
 * The commands sent so far, with their arguments, without the snapshot request, the icon
 * reads, the glass plate's traffic and the preview's (`dock_hover`, `dock_dismiss_preview`).
 * @param invoke - The mocked `invoke`.
 * @returns The calls, oldest first.
 */
export const sentBy = (invoke: Mock) =>
  invoke.mock.calls.filter(
    (call) => !["get_snapshot", "dock_icon", "dock_glass", "dock_shell", "dock_hover", "dock_dismiss_preview"].includes(call[0] as string),
  );

/**
 * Renders the dock and waits for its first snapshot.
 * @returns The render result.
 */
export async function renderDock() {
  const view = render(<DockWindow />);
  await screen.findByRole("toolbar", { name: "Dock" });
  return view;
}
