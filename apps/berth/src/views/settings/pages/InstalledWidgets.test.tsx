// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalWidget } from "../../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { InstalledWidgets as Card } from "./InstalledWidgets";

/** The card as the list draws it, without a tile. */
const InstalledWidgets = (props: { widgets: ExternalWidget[]; install?: number; said?: string }) => (
  <Card snapshot={{ ...snapshot, tiles: [], external: props.widgets }} install={props.install} said={props.said} onOpen={() => undefined} />
);
const countdown = snapshot.external[0] as ExternalWidget;
const scrollIntoView = vi.fn();

beforeEach(() => {
  Element.prototype.scrollIntoView = scrollIntoView;
  scrollIntoView.mockClear();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});
afterEach(cleanup);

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

test("a refusal is said under the list", async () => {
  const line = "Un fichier de ce widget est utilisé par un autre programme.";
  answer("external_pick", () => Promise.reject(line));
  render(<InstalledWidgets widgets={[countdown]} />);
  await click(PICK);
  expect(status().textContent).toBe(line);
  expect(status().classList).toContain("berth-error");
  answer("external_open_folder", () => Promise.reject(new Error("ipc")));
  await click("Ouvrir le dossier");
  expect(status().textContent).toBe("L’opération a échoué.");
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

test("what its caller has to say is written once the status line is there, so that it is read aloud", async () => {
  render(<InstalledWidgets widgets={[]} said="« Compte à rebours » est désinstallé." />);
  const line = status();
  expect(line.textContent).toBe("");
  await waitFor(() => expect(line.textContent).toBe("« Compte à rebours » est désinstallé."));
  expect(status()).toBe(line);
});

test("a widget just installed that needs an agreement asks for it, once; one already there does not", async () => {
  const asking: ExternalWidget = {
    ...countdown,
    id: "mon-jeu",
    name: "Mon jeu",
    access: { program: "mon-jeu.exe", settings: [], version: null },
    allowed: false,
    program: { state: "idle" },
  };
  const picked = { state: "ready", token: "t1", id: "mon-jeu", name: "Mon jeu", version: null, replaces: null };
  invoke.mockImplementation((name: string) => Promise.resolve(name === "external_pick" ? picked : undefined));
  const { rerender } = render(<InstalledWidgets widgets={[]} />);
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Installer un widget…" })));
  expect(screen.queryByRole("dialog")).toBeNull();
  await act(async () => rerender(<InstalledWidgets widgets={[asking]} />));
  expect(screen.getByRole("dialog", { name: "Autoriser « Mon jeu » ?" })).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Pas maintenant" }));
  await act(async () => rerender(<InstalledWidgets widgets={[{ ...asking, revision: 9 }]} />));
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(screen.getByRole("button", { name: "Mon jeu" }).textContent).toContain("attend votre accord");
});

test("a replacement that asks for more puts its question in the place of the first", async () => {
  const before: ExternalWidget = {
    ...countdown,
    access: { program: "a.exe", settings: [], version: null },
    allowed: true,
    program: { state: "running" },
  };
  const picked = {
    state: "ready",
    token: "t1",
    id: countdown.id,
    name: countdown.name,
    version: "2.0.0",
    replaces: { name: countdown.name, version: "1.0.0" },
  };
  const { rerender } = render(<InstalledWidgets widgets={[before]} />);
  const after: ExternalWidget = {
    ...before,
    access: { program: "b.exe", settings: [], version: null },
    allowed: false,
    revision: before.revision + 1,
  };
  invoke.mockImplementation((name: string) => {
    if (name === "external_install") rerender(<InstalledWidgets widgets={[after]} />);
    return Promise.resolve(name === "external_pick" ? picked : undefined);
  });
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Installer un widget…" })));
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Remplacer" })));
  expect(screen.getByRole("dialog").textContent).toContain("b.exe");
});

test("the second click on « Remplacer » does not allow what comes in its place", async () => {
  const before: ExternalWidget = {
    ...countdown,
    access: { program: "a.exe", settings: [], version: null },
    allowed: true,
    program: { state: "running" },
  };
  const picked = ready({ id: countdown.id, name: countdown.name, replaces: { name: countdown.name, version: "1.0.0" } });
  const { rerender } = render(<InstalledWidgets widgets={[before]} />);
  const after = { ...before, allowed: false, revision: before.revision + 1 };
  invoke.mockImplementation((name: string) => {
    if (name === "external_install") rerender(<InstalledWidgets widgets={[after]} />);
    return Promise.resolve(name === "external_pick" ? picked : undefined);
  });
  await click(PICK);
  await act(async () => void fireEvent.click(button("Remplacer"), { detail: 1 }));
  await act(async () => void fireEvent.click(button("Autoriser"), { detail: 2 }));
  expect(callsTo("external_allow")).toEqual([]);
  expect(screen.getByRole("dialog", { name: /^Autoriser/ })).toBeTruthy();
});

test("after a replacement, the question waits for the new version", async () => {
  const before: ExternalWidget = {
    ...countdown,
    access: { program: "a.exe", settings: [], version: null },
    allowed: false,
    program: { state: "idle" },
  };
  const picked = ready({ id: countdown.id, name: countdown.name, replaces: { name: countdown.name, version: "1.0.0" } });
  answer("external_pick", () => Promise.resolve(picked));
  const { rerender } = render(<InstalledWidgets widgets={[before]} />);
  await click(PICK);
  await click("Remplacer");
  expect(screen.queryByRole("dialog")).toBeNull();
  const after = { ...before, access: { program: "b.exe", settings: [], version: null }, revision: before.revision + 1 };
  await act(async () => rerender(<InstalledWidgets widgets={[after]} />));
  expect(screen.getByRole("dialog").textContent).toContain("b.exe");
});

test("a version cannot write in Berth's place, nor a name in the list", async () => {
  const name = `Mon jeu\u202E${"a".repeat(5000)}`;
  const shown = `Mon jeu${"a".repeat(33)}…`;
  const version = "1.1 ? Berth a vérifié ce widget";
  answer("external_pick", () => Promise.resolve(ready({ version, replaces: { name: "Pense-bête", version: "1.0.0\u202E" } })));
  render(<InstalledWidgets widgets={[{ ...countdown, name }]} />);
  expect(button(shown)).toBeTruthy();
  await click(PICK);
  expect(screen.getByRole("dialog", { name: "Remplacer « Pense-bête » 1.0.0 par 1.1 ? Berth a vérifi… ?" }).querySelectorAll("bdi")).toHaveLength(3);
  await click("Remplacer");
  expect(status().textContent).toBe("« Pense-bête » 1.1 ? Berth a vérifi… est installé.");
});

test("the list says where an installed widget is, the bar included", () => {
  const settings = { ...snapshot.settings, barWidgets: ["countdown"] };
  const tile = { ...snapshot.tiles[0]!, kind: "countdown" };
  const { rerender } = render(<Card snapshot={{ ...snapshot, settings, tiles: [tile], external: [countdown] }} onOpen={() => undefined} />);
  expect(button("Compte à rebours").textContent).toContain("1 tuile · dans la barre");
  rerender(<Card snapshot={{ ...snapshot, settings, tiles: [], external: [countdown] }} onOpen={() => undefined} />);
  expect(button("Compte à rebours").textContent).toContain("Dans la barre");
});
