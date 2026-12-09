// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { OutputView, StatusView } from "../../../lib/snapshot";
import { SoundModule } from "./SoundModule";

const invoke = vi.fn(() => Promise.resolve(undefined));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...(args as [])) }));

beforeEach(() => invoke.mockClear());
afterEach(cleanup);

const outputs = (count: number, current = 0): OutputView[] =>
  Array.from({ length: count }, (_, i) => ({ id: `out-${i}`, name: `Sortie ${i}`, current: i === current }));
const status = (list: OutputView[]): StatusView => ({
  volume: list.length ? { percent: 65, muted: false } : null,
  network: { kind: "wired" },
  battery: null,
  outputs: list,
  bluetooth: "on",
  darkMode: false,
  dnd: false,
});

test("without any output: « Aucune sortie », a disabled slider, the links still there", () => {
  const onClose = vi.fn();
  render(<SoundModule status={status([])} onClose={onClose} />);
  expect(screen.getByRole("button", { name: "Sortie audio : Aucune sortie" })).toBeTruthy();
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Son" }).disabled).toBe(true);
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(screen.getByRole("button", { name: "Mélangeur de volume" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "Paramètres du son" })).toBeTruthy();
});

test("a long list shows five rows, then scrolls", () => {
  render(<SoundModule status={status(outputs(7))} onClose={() => undefined} />);
  fireEvent.click(screen.getByRole("button", { name: "Sortie audio : Sortie 0" }));
  const list = screen.getByRole("listbox", { name: "Sorties audio" });
  expect(within(list).getAllByRole("option")).toHaveLength(7);
  expect(list.classList.contains("berth-cc-outputs-scroll")).toBe(true);
  expect(list.style.maxHeight).toBe(`${5 * 28}px`);
});

test("choosing an output sends it and folds the list", () => {
  render(<SoundModule status={status(outputs(3))} onClose={() => undefined} />);
  const toggle = screen.getByRole("button", { name: "Sortie audio : Sortie 0" });
  fireEvent.click(toggle);
  expect(toggle.getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(screen.getByRole("option", { name: "Sortie 2" }));
  expect(invoke).toHaveBeenCalledWith("set_audio_output", { id: "out-2" });
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
});

test("the list follows the snapshot: a vanished default output leaves no option selected", () => {
  const { rerender } = render(<SoundModule status={status(outputs(3))} onClose={() => undefined} />);
  fireEvent.click(screen.getByRole("button", { name: /^Sortie audio/ }));
  expect(screen.getByRole("option", { name: "Sortie 0" }).getAttribute("aria-selected")).toBe("true");
  rerender(
    <SoundModule
      status={status(
        outputs(3)
          .slice(1)
          .map((o) => ({ ...o, current: false })),
      )}
      onClose={() => undefined}
    />,
  );
  expect(screen.getAllByRole("option")).toHaveLength(2);
  expect(screen.queryAllByRole("option", { selected: true })).toHaveLength(0);
});

test("the links open their Settings page and close the panel", () => {
  const onClose = vi.fn();
  render(<SoundModule status={status(outputs(2))} onClose={onClose} />);
  fireEvent.click(screen.getByRole("button", { name: "Mélangeur de volume" }));
  expect(invoke).toHaveBeenCalledWith("open_system_page", { page: "volumeMixer" });
  expect(onClose.mock.calls).toEqual([["page"]]);
  fireEvent.click(screen.getByRole("button", { name: "Paramètres du son" }));
  expect(invoke).toHaveBeenCalledWith("open_system_page", { page: "sound" });
});

test("an open list folds when the last output goes, and stays folded when one comes back", () => {
  const { rerender } = render(<SoundModule status={status(outputs(2))} onClose={() => undefined} />);
  fireEvent.click(screen.getByRole("button", { name: /^Sortie audio/ }));
  rerender(<SoundModule status={status([])} onClose={() => undefined} />);
  rerender(<SoundModule status={status(outputs(2))} onClose={() => undefined} />);
  expect(screen.queryByRole("listbox")).toBeNull();
});
