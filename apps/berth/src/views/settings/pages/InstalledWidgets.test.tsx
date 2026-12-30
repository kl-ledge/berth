// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalWidget, TileView } from "../../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { InstalledWidgets } from "./InstalledWidgets";

const countdown = snapshot.external[0] as ExternalWidget;
const broken = snapshot.external[1] as ExternalWidget;
const bare = (changes: Partial<ExternalWidget>): ExternalWidget => ({ ...countdown, settings: [], ...changes });
const lines = () => [...document.querySelectorAll(".berth-xw .berth-row-desc")].map((el) => el.textContent);
const scrollIntoView = vi.fn();

beforeEach(() => {
  Element.prototype.scrollIntoView = scrollIntoView;
  scrollIntoView.mockClear();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});
afterEach(cleanup);

test("each widget shows its name, its version and author, or its error", () => {
  render(<InstalledWidgets widgets={[countdown, broken]} />);
  expect(screen.getByText("Widgets installés")).toBeTruthy();
  expect(screen.getByText("Faits par d’autres que Berth. Un dossier par widget.")).toBeTruthy();
  expect(screen.getByText("Compte à rebours")).toBeTruthy();
  expect(lines()).toEqual(["1.0.0 · Camille", "widget.json n'est pas lisible."]);
  expect(screen.getByText("widget.json n'est pas lisible.").classList).toContain("berth-error");
});

test("only the parts that exist are shown", () => {
  render(
    <InstalledWidgets
      widgets={[bare({ id: "a", author: null }), bare({ id: "b", version: null }), bare({ id: "c", version: null, author: null })]}
    />,
  );
  expect(lines()).toEqual(["1.0.0", "Camille"]);
});

test("the icon is the widget's, a box when it brings none", () => {
  render(<InstalledWidgets widgets={[countdown, broken]} />);
  const paths = [...document.querySelectorAll(".berth-xw-chip path")].map((el) => el.getAttribute("d"));
  expect(paths).toEqual([countdown.icon, "M4 8l8-4 8 4v8l-8 4-8-4zM4 8l8 4 8-4M12 12v8"]);
});

test("« Réglages » only for a widget with settings, and it goes to its section", () => {
  render(
    <div className="berth-set-body">
      <InstalledWidgets widgets={[countdown, broken]} />
      <section data-section="external:countdown">
        <input aria-label="Titre" />
      </section>
    </div>,
  );
  const buttons = screen.getAllByRole("button", { name: /^Réglages/ });
  expect(buttons).toHaveLength(1);
  fireEvent.click(buttons[0] as HTMLElement);
  expect(scrollIntoView.mock.instances[0]).toBe(document.querySelector("[data-section]"));
  expect(document.activeElement).toBe(screen.getByRole("textbox", { name: "Titre" }));
});

test("an empty group says so and keeps its two buttons", () => {
  render(<InstalledWidgets widgets={[]} />);
  expect(screen.getByText("Aucun widget installé.")).toBeTruthy();
  expect(screen.getAllByRole("button").map((b) => b.textContent)).toEqual(["Installer un widget…", "Ouvrir le dossier"]);
});

const button = (name: string) => screen.getByRole("button", { name });
const click = (name: string) => act(async () => void fireEvent.click(button(name)));
const status = () => screen.getByRole("status");
const isDisabled = (name: string) => button(name).getAttribute("aria-disabled") === "true";
/** Answers the command `name` with `answer`, the others with nothing. */
const answer = (name: string, answer: () => Promise<unknown>) =>
  invoke.mockImplementation((asked: string) => (asked === name ? answer() : Promise.resolve(undefined)));
const ready = (changes: object = {}) => ({ state: "ready", token: "t1", name: "Pense-bête", version: "1.1.0", replaces: null, ...changes });
const PICK = "Installer un widget…";

test("a new widget is installed at once, and said", async () => {
  answer("external_pick", () => Promise.resolve(ready()));
  render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  expect(callsTo("external_install")).toEqual([{ token: "t1" }]);
  expect(status().textContent).toBe("« Pense-bête » est installé.");
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("the button is disabled while its command runs, and keeps the focus", async () => {
  let close: (value: unknown) => void = () => undefined;
  answer("external_pick", () => new Promise((resolve) => (close = resolve)));
  render(<InstalledWidgets widgets={[]} />);
  button(PICK).focus();
  await click(PICK);
  expect(isDisabled(PICK)).toBe(true);
  expect(document.activeElement).toBe(button(PICK));
  await click(PICK);
  expect(callsTo("external_pick")).toHaveLength(1);
  await act(async () => close({ state: "cancelled" }));
  expect(isDisabled(PICK)).toBe(false);
  expect(status().textContent).toBe("");
});

test("a file that is no widget says why in a dialog", async () => {
  const reason = "« photos.zip » ne contient pas de widget.json.";
  answer("external_pick", () => Promise.resolve({ state: "invalid", file: "photos.zip", reason }));
  render(<InstalledWidgets widgets={[]} />);
  button(PICK).focus();
  await click(PICK);
  expect(screen.getByRole("dialog", { name: "Ce fichier n’est pas un widget" }).textContent).toContain(reason);
  await click("Fermer");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(button(PICK));
});

test("another version is installed once the person agrees", async () => {
  answer("external_pick", () => Promise.resolve(ready({ replaces: { name: "Pense-bête", version: "1.0.0" } })));
  render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  const dialog = screen.getByRole("dialog", { name: "Remplacer « Pense-bête » 1.0.0 par 1.1.0 ?" });
  expect(dialog.textContent).toContain("Ses réglages et ses tuiles sont gardés.");
  expect(callsTo("external_install")).toEqual([]);
  await click("Remplacer");
  expect(callsTo("external_install")).toEqual([{ token: "t1" }]);
  expect(callsTo("external_discard")).toEqual([]);
  expect(status().textContent).toBe("« Pense-bête » 1.1.0 est installé.");
});

test("a widget that has no version is replaced only if asked too", async () => {
  answer("external_pick", () => Promise.resolve(ready({ version: null, replaces: { name: "Pense-bête", version: null } })));
  render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  expect(screen.getByRole("dialog", { name: "Remplacer « Pense-bête » ?" })).toBeTruthy();
  await click("Remplacer");
  expect(status().textContent).toBe("« Pense-bête » est installé.");
});

test("a replacement refused, by the button or by Escape, drops the archive", async () => {
  answer("external_pick", () => Promise.resolve(ready({ replaces: { name: "Pense-bête", version: "1.0.0" } })));
  render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  await click("Annuler");
  expect(callsTo("external_discard")).toEqual([{ token: "t1" }]);
  await click(PICK);
  await act(async () => void fireEvent.keyDown(document.activeElement as Element, { key: "Escape" }));
  expect(callsTo("external_discard")).toHaveLength(2);
  expect(callsTo("external_install")).toEqual([]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("the version already there is not installed again", async () => {
  answer("external_pick", () => Promise.resolve(ready({ version: "1.0.0", replaces: { name: "Pense-bête", version: "1.0.0" } })));
  render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  expect(status().textContent).toBe("« Pense-bête » 1.0.0 est déjà installé.");
  expect(callsTo("external_discard")).toEqual([{ token: "t1" }]);
  expect(callsTo("external_install")).toEqual([]);
});

test("a widget is uninstalled after a dialog that says what stays", async () => {
  const tile = (id: number, kind: string) => ({ ...snapshot.tiles[0], id, kind }) as TileView;
  const { rerender } = render(<InstalledWidgets widgets={[countdown]} tiles={[tile(1, "countdown")]} />);
  await click("Désinstaller Compte à rebours");
  const dialog = () => screen.getByRole("dialog", { name: "Désinstaller « Compte à rebours » ?" });
  expect(dialog().textContent).toContain("Son dossier, ses réglages et ses données sont supprimés.");
  expect(dialog().textContent).toContain("Sa tuile reste posée et affiche « Widget indisponible ».");
  await click("Annuler");
  expect(callsTo("external_uninstall")).toEqual([]);

  rerender(<InstalledWidgets widgets={[countdown]} tiles={[tile(1, "countdown"), tile(2, "countdown"), tile(3, "clock")]} />);
  let end: (value: unknown) => void = () => undefined;
  answer("external_uninstall", () => new Promise((resolve) => (end = resolve)));
  await click("Désinstaller Compte à rebours");
  expect(dialog().textContent).toContain("Ses 2 tuiles restent posées et affichent « Widget indisponible ».");
  button("Désinstaller").focus();
  await click("Désinstaller");
  expect(callsTo("external_uninstall")).toEqual([{ id: "countdown" }]);
  expect(isDisabled("Désinstaller")).toBe(true);
  expect(dialog().contains(document.activeElement)).toBe(true);
  await act(async () => end(undefined));
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(status().textContent).toBe("« Compte à rebours » est désinstallé.");
  // Its row is about to go.
  expect(document.activeElement).toBe(button(PICK));
});

test("a refusal is said under the list", async () => {
  const line = "Un fichier de ce widget est utilisé par un autre programme.";
  answer("external_uninstall", () => Promise.reject(line));
  render(<InstalledWidgets widgets={[countdown]} />);
  await click("Désinstaller Compte à rebours");
  await click("Désinstaller");
  expect(status().textContent).toBe(line);
  expect(status().classList).toContain("berth-error");
  answer("external_open_folder", () => Promise.reject(new Error("ipc")));
  await click("Ouvrir le dossier");
  expect(status().textContent).toBe("L’opération a échoué.");
});

test("a widget in error can be uninstalled, unless its folder has no widget's name", async () => {
  render(<InstalledWidgets widgets={[{ ...broken, id: "mon-essai", name: "mon-essai" }, broken]} />);
  expect(screen.getAllByRole("button", { name: /^Désinstaller/ }).map((b) => b.getAttribute("aria-label"))).toEqual(["Désinstaller mon-essai"]);
});

test("the tiles of Berth's own widget are not those of a folder with its name", async () => {
  const clock = { ...broken, id: "clock", name: "clock" };
  render(<InstalledWidgets widgets={[clock]} tiles={[{ ...snapshot.tiles[0], kind: "clock" } as TileView]} />);
  await click("Désinstaller clock");
  expect(screen.getByRole("dialog").textContent).not.toContain("Widget indisponible");
});

test("« Ouvrir le dossier » asks for it", async () => {
  render(<InstalledWidgets widgets={[]} />);
  await click("Ouvrir le dossier");
  expect(callsTo("external_open_folder")).toHaveLength(1);
});

test("asked to install, it comes into view and asks for a file, once per request", async () => {
  answer("external_pick", () => Promise.resolve({ state: "cancelled" }));
  const { rerender } = render(<InstalledWidgets widgets={[]} />);
  expect(callsTo("external_pick")).toHaveLength(0);
  await act(async () => rerender(<InstalledWidgets widgets={[]} install={1} />));
  expect((scrollIntoView.mock.instances[0] as unknown as Element).textContent).toContain("Widgets installés");
  expect(callsTo("external_pick")).toHaveLength(1);
  await act(async () => rerender(<InstalledWidgets widgets={[countdown]} install={1} />));
  expect(callsTo("external_pick")).toHaveLength(1);
  await act(async () => rerender(<InstalledWidgets widgets={[]} install={2} />));
  expect(callsTo("external_pick")).toHaveLength(2);
});

test("the question names the widget that goes when the new one has another name", async () => {
  let replaces: object = { name: "Compte à rebours", version: "1.0.0" };
  let version: string | null = "2.0.0";
  answer("external_pick", () => Promise.resolve(ready({ name: "Minuteur", version, replaces })));
  render(<InstalledWidgets widgets={[]} />);
  const title = async () => {
    await click(PICK);
    const text = screen.getByRole("dialog").querySelector("h2")?.textContent;
    await click("Annuler");
    return text;
  };
  expect(await title()).toBe("Remplacer « Compte à rebours » 1.0.0 par « Minuteur » 2.0.0 ?");
  version = null;
  expect(await title()).toBe("Remplacer « Compte à rebours » 1.0.0 par « Minuteur » ?");
  replaces = { name: "timer", version: null };
  version = "1.0.0";
  expect(await title()).toBe("Remplacer « timer » par « Minuteur » 1.0.0 ?");
  // The same version of another widget is not « déjà installé ».
  replaces = { name: "Compte à rebours", version: "1.0.0" };
  expect(await title()).toBe("Remplacer « Compte à rebours » 1.0.0 par « Minuteur » 1.0.0 ?");
});

test("leaving the page drops the archive that waits", async () => {
  answer("external_pick", () => Promise.resolve(ready({ replaces: { name: "Pense-bête", version: "1.0.0" } })));
  const { unmount } = render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  unmount();
  expect(callsTo("external_discard")).toEqual([{ token: "t1" }]);
});

test("an archive unpacked after the page was left is dropped, not installed", async () => {
  let unpacked: (value: unknown) => void = () => undefined;
  answer("external_pick", () => new Promise((resolve) => (unpacked = resolve)));
  const { unmount } = render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  unmount();
  await act(async () => unpacked(ready()));
  expect(callsTo("external_discard")).toEqual([{ token: "t1" }]);
  expect(callsTo("external_install")).toEqual([]);
});

test("a replacement under way is not dropped by leaving the page", async () => {
  invoke.mockImplementation((name: string) =>
    name === "external_pick" ? Promise.resolve(ready({ replaces: { name: "Pense-bête", version: "1.0.0" } })) : new Promise(() => undefined),
  );
  const { unmount } = render(<InstalledWidgets widgets={[]} />);
  await click(PICK);
  await click("Remplacer");
  unmount();
  expect(callsTo("external_discard")).toEqual([]);
});

test("a dialog that takes the place of another takes the focus too", async () => {
  const reason = "« photos.zip » ne contient pas de widget.json.";
  const { rerender } = render(<InstalledWidgets widgets={[countdown]} />);
  await click("Désinstaller Compte à rebours");
  expect(document.activeElement).toBe(button("Annuler"));
  answer("external_pick", () => Promise.resolve({ state: "invalid", file: "photos.zip", reason }));
  await act(async () => rerender(<InstalledWidgets widgets={[countdown]} install={1} />));
  expect(document.activeElement).toBe(button("Fermer"));
});
