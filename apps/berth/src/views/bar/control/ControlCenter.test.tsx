// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Brightness, StatusView } from "../../../lib/snapshot";
import { ControlCenter } from "./ControlCenter";

const invoke = vi.fn(() => Promise.resolve(undefined));
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...(args as [])) }));

beforeEach(() => invoke.mockClear());
afterEach(cleanup);

const STATUS: StatusView = {
  volume: { percent: 65, muted: false },
  network: { kind: "wired" },
  battery: null,
  outputs: [{ id: "out-0", name: "Haut-parleurs", current: true }],
  bluetooth: "off",
  darkMode: true,
  dnd: false,
};

function open(status: StatusView = STATUS, brightness: Brightness = { kind: "level", percent: 50 }, focusFirst = false) {
  const onClose = vi.fn();
  render(
    <>
      <button type="button">Ailleurs</button>
      <button type="button" aria-haspopup="dialog">
        Centre
      </button>
      <ControlCenter status={status} brightness={brightness} focusFirst={focusFirst} onClose={onClose} />
    </>,
  );
  return { onClose, dialog: screen.getByRole("dialog", { name: "Centre de contrôle" }) };
}

const focusables = (root: HTMLElement) =>
  Array.from(root.querySelectorAll<HTMLElement>("button:not([disabled]), input:not([disabled])")).filter((e) => e.tabIndex >= 0);

test("reads the brightness once and focuses itself", () => {
  const { dialog } = open();
  expect(document.activeElement).toBe(dialog);
  expect(invoke.mock.calls.filter((call) => (call as unknown[])[0] === "read_brightness")).toHaveLength(1);
});

test("opened from the keyboard, the first control takes the focus", () => {
  const { dialog } = open(STATUS, { kind: "level", percent: 50 }, true);
  expect(document.activeElement).toBe(focusables(dialog)[0]);
});

test("Escape closes and asks for the focus back", () => {
  const { onClose, dialog } = open();
  fireEvent.keyDown(dialog, { key: "Escape" });
  expect(onClose).toHaveBeenCalledWith("escape");
});

test("a press outside closes, a press on a bar button with a popup does not", () => {
  const { onClose } = open();
  fireEvent.pointerDown(screen.getByRole("button", { name: "Centre" }));
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.pointerDown(screen.getByRole("dialog"));
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.pointerDown(screen.getByRole("button", { name: "Ailleurs" }));
  expect(onClose).toHaveBeenCalledWith("outside");
});

test("Tab and Shift+Tab cycle inside the panel", () => {
  const { dialog } = open();
  const stops = focusables(dialog);
  stops.at(-1)?.focus();
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Tab" });
  expect(document.activeElement).toBe(stops[0]);
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Tab", shiftKey: true });
  expect(document.activeElement).toBe(stops.at(-1));
});

test("Bluetooth off switches on; absent is disabled and sends nothing", () => {
  open();
  const bt = screen.getByRole("button", { name: /^Bluetooth/ });
  expect(bt.getAttribute("aria-pressed")).toBe("false");
  fireEvent.click(bt);
  expect(invoke).toHaveBeenCalledWith("set_bluetooth", { on: true });
  cleanup();
  invoke.mockClear();
  open({ ...STATUS, bluetooth: "absent" });
  const absent = screen.getByRole("button", { name: /^Bluetooth/ });
  expect(absent.getAttribute("aria-disabled")).toBe("true");
  expect(absent.textContent).toContain("Indisponible");
  fireEvent.click(absent);
  expect(invoke).not.toHaveBeenCalledWith("set_bluetooth", expect.anything());
});

test("dark mode switches; do not disturb shows its state and opens its Settings page", () => {
  const { onClose } = open();
  const dark = screen.getByRole("button", { name: /^Mode sombre/ });
  expect(dark.getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(dark);
  expect(invoke).toHaveBeenCalledWith("set_dark_mode", { on: false });
  const dnd = screen.getByRole("button", { name: /^Ne pas déranger/, description: "Ouvre les Paramètres de notifications" });
  expect(dnd.hasAttribute("aria-pressed")).toBe(false);
  expect(dnd.textContent).toContain("Désactivé");
  fireEvent.click(dnd);
  expect(invoke).toHaveBeenCalledWith("open_system_page", { page: "notifications" });
  expect(onClose).toHaveBeenCalledWith("page");
});

test("do not disturb says on, off or unknown", () => {
  open({ ...STATUS, dnd: true });
  expect(screen.getByRole("button", { name: /^Ne pas déranger/ }).textContent).toContain("Activé");
  cleanup();
  open({ ...STATUS, dnd: null });
  expect(screen.getByRole("button", { name: /^Ne pas déranger/ }).textContent).toContain("Inconnu");
});

test("the network chip opens its Settings page, then closes", () => {
  const { onClose } = open();
  const network = screen.getByRole("button", { name: /^Réseau/ });
  expect(network.textContent).toContain("Par câble");
  expect(network.hasAttribute("aria-pressed")).toBe(false);
  fireEvent.click(network);
  expect(invoke).toHaveBeenCalledWith("open_system_page", { page: "network" });
  expect(onClose).toHaveBeenCalledWith("page");
});

test("brightness: a level drives the slider, reading and unsupported disable it", () => {
  open();
  const slider = () => screen.getByRole<HTMLInputElement>("slider", { name: "Luminosité" });
  expect(slider().value).toBe("50");
  expect(slider().disabled).toBe(false);
  cleanup();
  open(STATUS, { kind: "reading" });
  expect(slider().disabled).toBe(true);
  expect(slider().value).toBe("0");
  expect(screen.getByText("Lecture…")).toBeTruthy();
  cleanup();
  open(STATUS, { kind: "unsupported" });
  expect(slider().disabled).toBe(true);
  expect(screen.getByText("Indisponible sur cet écran")).toBeTruthy();
});

test("without a battery there is no Batterie module", () => {
  open();
  expect(screen.queryByRole("meter", { name: "Batterie" })).toBeNull();
  expect(screen.queryByRole("button", { name: "Options d'alimentation" })).toBeNull();
});

test("the Batterie module shows the charge, the gauge and the time left", () => {
  open({ ...STATUS, battery: { percent: 72, charging: false, filling: false, minutesLeft: 190 } });
  const meter = screen.getByRole("meter", { name: "Batterie" });
  expect(meter.getAttribute("aria-valuenow")).toBe("72");
  expect(meter.getAttribute("aria-valuetext")).toBe("72 %");
  const module = meter.closest(".berth-cc-battery") as HTMLElement;
  expect(module.textContent).toContain("72 %");
  expect(module.textContent).toContain("Sur batterie · environ 3 h 10");
});

test("a low battery note is marked, so it is drawn in coral", () => {
  open({ ...STATUS, battery: { percent: 12, charging: false, filling: false, minutesLeft: 25 } });
  expect(screen.getByText("Batterie faible · environ 25 min").getAttribute("data-low")).toBe("true");
});

test("Options d'alimentation opens the power Settings page, then closes", () => {
  const { onClose } = open({ ...STATUS, battery: { percent: 100, charging: true, filling: false, minutesLeft: null } });
  expect(screen.getByText("Branchée, chargée")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Options d'alimentation" }));
  expect(invoke).toHaveBeenCalledWith("open_system_page", { page: "power" });
  expect(onClose).toHaveBeenCalledWith("page");
});

test("the Batterie module leaves when the battery does", () => {
  const onClose = vi.fn();
  const brightness: Brightness = { kind: "level", percent: 50 };
  const battery = { percent: 72, charging: false, filling: false, minutesLeft: null };
  const { rerender } = render(<ControlCenter status={{ ...STATUS, battery }} brightness={brightness} focusFirst={false} onClose={onClose} />);
  expect(screen.getByRole("meter", { name: "Batterie" })).toBeTruthy();
  rerender(<ControlCenter status={STATUS} brightness={brightness} focusFirst={false} onClose={onClose} />);
  expect(screen.queryByRole("meter", { name: "Batterie" })).toBeNull();
});
