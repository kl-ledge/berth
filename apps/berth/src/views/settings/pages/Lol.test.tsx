// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { LolSettings } from "../../../lib/snapshot";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Lol } from "./Lol";

const show = (lol: LolSettings, target = false) => render(<Lol settings={settingsWith({ lol })} target={target} />);

beforeEach(() => invoke.mockResolvedValue(undefined));
afterEach(() => {
  cleanup();
  invoke.mockReset();
});

test("the page is titled League of Legends", () => {
  show({ queue: "solo" });
  expect(screen.getByRole("heading", { name: "League of Legends" })).toBeTruthy();
  expect(screen.getByText("Le rang et les dernières parties, lus sur le client du jeu.")).toBeTruthy();
});

test("the segment of the saved queue is pressed", () => {
  const { unmount } = show({ queue: "solo" });
  const group = screen.getByRole("group", { name: "File classée" });
  expect(screen.getByRole("button", { name: "Solo" }).getAttribute("aria-pressed")).toBe("true");
  expect(screen.getByRole("button", { name: "Flex" }).getAttribute("aria-pressed")).toBe("false");
  expect(group.className).toBe("berth-seg");
  unmount();
  show({ queue: "flex" });
  expect(screen.getByRole("button", { name: "Flex" }).getAttribute("aria-pressed")).toBe("true");
});

test("clicking Flex sets the queue", () => {
  show({ queue: "solo" });
  fireEvent.click(screen.getByRole("button", { name: "Flex" }));
  expect(callsTo("set_lol_queue")).toEqual([{ queue: "flex" }]);
});

test("the page says where the profile comes from", () => {
  show({ queue: "solo" });
  expect(screen.getByText("Le rang, le taux de victoire et les parties suivent cette file.")).toBeTruthy();
  expect(screen.getByText("Le profil vient du client League of Legends ouvert sur ce PC. Rien n’est envoyé sur Internet.")).toBeTruthy();
});

test("it is a titled section of the Widgets page, lit only when targeted", () => {
  const { container } = show({ queue: "solo" }, true);
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("League of Legends");
  expect(container.querySelector('[data-section="lol"]')).not.toBeNull();
  expect(container.querySelector(".berth-crumb")).toBeNull();
  const targets = container.querySelectorAll("[data-target]");
  expect(targets).toHaveLength(1);
  expect(targets[0]?.contains(screen.getByRole("group", { name: "File classée" }))).toBe(true);
});
