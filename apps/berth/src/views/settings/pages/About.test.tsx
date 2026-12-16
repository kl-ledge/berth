// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { UpdateView } from "../../../lib/snapshot";
import { callsTo, invoke } from "../testing";
import { About } from "./About";

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) as unknown }));

beforeEach(() => {
  invoke.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

const show = (update: UpdateView) => render(<About version="0.1.0" update={update} />);
const button = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });

test("shows the logo, the name and the version of the snapshot", () => {
  const { container } = show({ state: "idle" });
  expect(screen.getByText("Berth")).toBeTruthy();
  expect(screen.getByText("Version 0.1.0")).toBeTruthy();
  const logo = container.querySelector("svg");
  expect(logo?.getAttribute("width")).toBe("48");
});

test("the button asks for a check", () => {
  show({ state: "idle" });
  fireEvent.click(button("Rechercher"));
  expect(callsTo("check_for_update")).toHaveLength(1);
  expect(callsTo("install_update")).toHaveLength(0);
});

test("says when Berth is up to date or the last try failed, and can check again", () => {
  const { rerender } = show({ state: "upToDate" });
  expect(screen.getByRole("status").textContent).toBe("Berth est à jour.");
  expect(button("Rechercher").disabled).toBe(false);
  rerender(<About version="0.1.0" update={{ state: "failed" }} />);
  expect(screen.getByRole("status").textContent).toContain("n’a pas abouti");
  expect(button("Rechercher").disabled).toBe(false);
});

test("the button waits while a check or a download runs", () => {
  const { rerender } = show({ state: "checking" });
  expect(screen.getByRole("status").textContent).toBe("Recherche en cours…");
  expect(button("Rechercher").disabled).toBe(true);
  rerender(<About version="0.1.0" update={{ state: "downloading", version: "0.2.0" }} />);
  expect(screen.getByRole("status").textContent).toBe("Téléchargement de la version 0.2.0…");
  expect(button("Rechercher").disabled).toBe(true);
});

test("a ready update installs from here", () => {
  show({ state: "ready", version: "0.2.0" });
  expect(screen.getByRole("status").textContent).toContain("La version 0.2.0 est prête");
  expect(screen.queryByRole("button", { name: "Rechercher" })).toBeNull();
  fireEvent.click(button("Installer"));
  expect(callsTo("install_update")).toHaveLength(1);
  expect(callsTo("check_for_update")).toHaveLength(0);
});
