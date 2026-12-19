// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { loadNotes, type Notes } from "../../whatsNew/notes";
import type { UpdateView } from "../../../lib/snapshot";
import { callsTo, invoke } from "../testing";
import { About } from "./About";

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) as unknown }));

vi.mock("../../whatsNew/notes", () => ({ loadNotes: vi.fn() }));

const notes = (version: string, title: string): Notes => ({ version, poster: 0, features: [{ title, text: "…" }] });

beforeEach(() => {
  vi.mocked(loadNotes).mockReset().mockResolvedValue(null);
  invoke.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

const show = (update: UpdateView, whatsNew: string | null = null) => render(<About version="0.1.0" update={update} whatsNew={whatsNew} />);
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
  rerender(<About version="0.1.0" update={{ state: "failed" }} whatsNew={null} />);
  expect(screen.getByRole("status").textContent).toContain("n’a pas abouti");
  expect(button("Rechercher").disabled).toBe(false);
});

test("the button waits while a check or a download runs", () => {
  const { rerender } = show({ state: "checking" });
  expect(screen.getByRole("status").textContent).toBe("Recherche en cours…");
  expect(button("Rechercher").disabled).toBe(true);
  rerender(<About version="0.1.0" update={{ state: "downloading", version: "0.2.0" }} whatsNew={null} />);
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

test("a what's new row names the first novelty and reopens the window", async () => {
  vi.mocked(loadNotes).mockResolvedValue(notes("0.17.0", "Le widget Mercedes"));
  show({ state: "idle" }, "0.17.0");
  expect(screen.getByText("Quoi de neuf")).toBeTruthy();
  expect(await screen.findByText("Le widget Mercedes, arrivé avec la 0.17.0.")).toBeTruthy();
  expect(loadNotes).toHaveBeenCalledWith("0.17.0");
  fireEvent.click(button("Voir"));
  expect(callsTo("open_whats_new")).toHaveLength(1);
});

test("the row stays, without description, while the notes load or when they fail", async () => {
  show({ state: "idle" }, "0.17.0");
  expect(screen.getByText("Quoi de neuf")).toBeTruthy();
  expect(button("Voir")).toBeTruthy();
  await Promise.resolve();
  expect(screen.queryByText(/arrivé avec la/)).toBeNull();
});

test("no what's new row without a version", () => {
  show({ state: "idle" }, null);
  expect(screen.queryByText("Quoi de neuf")).toBeNull();
  expect(screen.queryByRole("button", { name: "Voir" })).toBeNull();
  expect(loadNotes).not.toHaveBeenCalled();
});

test("the description follows the version", async () => {
  vi.mocked(loadNotes).mockImplementation((v) => Promise.resolve(notes(v, v === "0.17.0" ? "Le widget Mercedes" : "Autre chose")));
  const { rerender } = show({ state: "idle" }, "0.17.0");
  await screen.findByText("Le widget Mercedes, arrivé avec la 0.17.0.");
  rerender(<About version="0.1.0" update={{ state: "idle" }} whatsNew="0.18.0" />);
  expect(await screen.findByText("Autre chose, arrivé avec la 0.18.0.")).toBeTruthy();
});
