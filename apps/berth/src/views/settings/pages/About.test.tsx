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
  expect(screen.getByText("Version 0.1.0 · licence MIT")).toBeTruthy();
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

test("says what Berth is", () => {
  show({ state: "idle" });
  expect(
    screen.getByText("Un bureau pour Windows 11 : une barre en haut, un dock en bas et des widgets, à la place de la barre des tâches."),
  ).toBeTruthy();
});

test("each link sends its name", () => {
  const { container } = show({ state: "idle" });
  container.querySelector("details")?.setAttribute("open", "");
  for (const label of ["Code source", "Notes de version", "Signaler un problème", "Open-Meteo", "adsb.lol", "adsbdb"]) {
    fireEvent.click(screen.getByRole("button", { name: new RegExp(`^${label}`) }));
  }
  expect(callsTo("open_web_link")).toEqual([
    { link: "source" },
    { link: "releases" },
    { link: "issues" },
    { link: "openMeteo" },
    { link: "adsbLol" },
    { link: "adsbdb" },
  ]);
});

test("the credits start folded", () => {
  const { container } = show({ state: "idle" });
  const details = container.querySelector("details");
  expect(details?.open).toBe(false);
  expect(details?.querySelector("summary")?.textContent).toBe("Crédits et mentions légales");
  expect(details?.textContent).toContain(
    "Berth n’est pas approuvé par Riot Games et ne reflète pas l’avis de Riot Games ni des personnes qui produisent ou gèrent ses jeux. League of Legends et Riot Games sont des marques ou des marques déposées de Riot Games, Inc.",
  );
});

test("the title has no breadcrumb outside widget pages", () => {
  const { container } = show({ state: "idle" });
  expect(container.querySelector(".berth-crumb")).toBeNull();
});
