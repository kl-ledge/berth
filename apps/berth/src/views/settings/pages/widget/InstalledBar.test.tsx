// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalWidget } from "../../../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../../testing";

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) as unknown }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));

import { manifestIn } from "../../../../lib/manifests";
import { Previews } from "../../preview/InstalledPreview";
import { Preview } from "./Preview";

const bar = { hint: "Le temps restant.", state: { kind: "waiting" as const }, flashes: 0, attempt: 0 };
const widget: ExternalWidget = { ...(snapshot.external[0] as ExternalWidget), error: null, allowed: true, bar };
const LINE = { parts: [{ text: "44 j", tone: "normal", strong: true, shrink: false }], title: null, menu: [] };
const page = (shown: ExternalWidget | null) => {
  const manifest = shown && manifestIn({ external: [shown] }, shown.id);
  return (
    <Previews>
      {shown && manifest && <Preview manifest={manifest} external={shown} snapshot={{ ...snapshot, external: [shown] }} onAllow={() => undefined} />}
    </Previews>
  );
};
const frames = () => [...document.querySelectorAll("iframe")];
const say = (frame: HTMLIFrameElement | undefined, data: unknown) =>
  act(
    async () =>
      void window.dispatchEvent(new MessageEvent("message", { data, source: frame?.contentWindow ?? null, origin: window.location.origin })),
  );
const strip = () => screen.getByRole("group", { name: "Aperçu de Compte à rebours dans la barre" }).textContent;
/** Opens the page of `shown` on « Barre », the tile's view answered and gone. */
async function open(shown = widget) {
  const view = render(page(shown));
  await say(frames()[0], { type: "hello" });
  fireEvent.click(screen.getByRole("button", { name: "Barre" }));
  await say(frames()[0], { type: "life", event: "answered" });
  const posted = frames()[0] && vi.spyOn(frames()[0]?.contentWindow as Window, "postMessage").mockImplementation(() => undefined);
  await say(frames()[0], { type: "hello" });
  return { posted, go: (next: ExternalWidget | null) => view.rerender(page(next)) };
}

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(null));
});
afterEach(() => {
  cleanup();
  Reflect.deleteProperty(document, "activeElement");
});

test("« Barre » asks the view for its line, and shows it as Rust read it, in the strip alone", async () => {
  const { posted } = await open();
  expect(posted?.mock.calls[0]?.[0]).toMatchObject({ type: "show", size: "bar", phase: "live" });
  expect(strip()).toBe("Compte à rebours");
  expect(frames()[0]?.style.visibility).toBe("hidden");
  invoke.mockImplementation(() => Promise.resolve(LINE));
  await say(frames()[0], { type: "line", line: { parts: [{ text: "44 j", strong: true }] } });
  expect(strip()).toBe("44 j");
  expect(callsTo("external_bar_read")).toEqual([{ widget: widget.id, line: { parts: [{ text: "44 j", strong: true }] } }]);
  invoke.mockImplementation(() => Promise.resolve(null));
  await say(frames()[0], { type: "line", line: null });
  expect(strip()).toBe("Rien à montrer pour le moment.");
  expect(callsTo("external_bar_line")).toEqual([]);
  expect(callsTo("set_bar_widgets")).toEqual([]);
});

test("a line that is refused, or a bar that failed, leaves what was shown", async () => {
  await open();
  invoke.mockImplementation(() => Promise.reject({ field: "bar" }));
  await say(frames()[0], { type: "line", line: false });
  expect(strip()).toBe("Compte à rebours");
  invoke.mockImplementation(() => Promise.resolve(LINE));
  await say(frames()[0], { type: "line", line: {} });
  invoke.mockImplementation(() => Promise.reject({ field: "text" }));
  await say(frames()[0], { type: "line", line: { parts: [{ text: "" }] } });
  await say(frames()[0], { type: "bad", why: "threw" });
  expect(strip()).toBe("44 j");
});

test("the last line given is the one shown, whatever the order Rust answers in", async () => {
  await open();
  const answers: ((line: unknown) => void)[] = [];
  invoke.mockImplementation(() => new Promise((resolve) => answers.push(resolve)));
  await say(frames()[0], { type: "line", line: { a: 1 } });
  await say(frames()[0], { type: "line", line: null });
  await act(async () => answers[1]?.(null));
  await act(async () => answers[0]?.(LINE));
  expect(strip()).toBe("Rien à montrer pour le moment.");
});

test("new files forget the line of the old ones", async () => {
  const { go } = await open();
  invoke.mockImplementation(() => Promise.resolve(LINE));
  await say(frames()[0], { type: "line", line: {} });
  go({ ...widget, revision: widget.revision + 1 });
  expect(strip()).toBe("Compte à rebours");
});

test("leaving the page ends a view that does not answer, then its frame goes", async () => {
  const { go } = await open();
  go(null);
  expect(frames()).toHaveLength(1);
  await say(frames()[0], { type: "life", event: "stuck" });
  expect(callsTo("external_stop_preview")).toEqual([{ widget: widget.id }]);
  expect(frames()).toEqual([]);
});

test("without the agreement nothing runs, and the strip keeps the icon and the name", async () => {
  await open({ ...widget, allowed: false });
  expect(frames()).toEqual([]);
  expect(strip()).toBe("Compte à rebours");
  expect(screen.queryByRole("button", { name: "Autoriser…" })).toBeNull();
});

test("the agreement withdrawn takes the line away, and a new one does not bring it back", async () => {
  const { go } = await open();
  invoke.mockImplementation(() => Promise.resolve(LINE));
  await say(frames()[0], { type: "line", line: {} });
  expect(strip()).toBe("44 j");
  go({ ...widget, allowed: false });
  expect(strip()).toBe("Compte à rebours");
  go(widget);
  expect(strip()).toBe("Compte à rebours");
});

test("a line read once the agreement was withdrawn is not shown, then nor after a new one", async () => {
  const { go } = await open();
  let answer: (line: unknown) => void = () => undefined;
  invoke.mockImplementation(() => new Promise((resolve) => (answer = resolve)));
  await say(frames()[0], { type: "line", line: {} });
  go({ ...widget, allowed: false });
  await act(async () => answer(LINE));
  expect(strip()).toBe("Compte à rebours");
  go(widget);
  expect(strip()).toBe("Compte à rebours");
});

test("a frozen view has a tile's card under the strip, and « Recharger » loads another", async () => {
  await open();
  expect(screen.queryByText("Ce widget a rencontré une erreur.")).toBeNull();
  await say(frames()[0], { type: "life", event: "stuck" });
  expect(frames()).toEqual([]);
  expect(screen.getByText("Ce widget a rencontré une erreur.")).toBeTruthy();
  expect(strip()).toBe("Compte à rebours");
  fireEvent.click(screen.getByRole("button", { name: "Recharger" }));
  expect(frames()).toHaveLength(1);
  expect(screen.queryByText("Ce widget a rencontré une erreur.")).toBeNull();
});

test("why there is no line is said, never with what the view gave, until a good one", async () => {
  await open();
  const why = () => screen.getByRole("status").textContent;
  expect(why()).toBe("");
  for (const [refusal, said] of [
    [{ field: "text" }, "Ligne refusée : « text » n’est pas valide."],
    ["s3cret", "Ligne refusée."],
  ] as const) {
    invoke.mockImplementation(() => Promise.reject(refusal));
    await say(frames()[0], { type: "line", line: { parts: [{ text: "s3cret\u202E" }] } });
    expect(why()).toBe(said);
  }
  for (const [reason, said] of [
    ["threw", "La fonction « bar » a échoué."],
    ["noBar", "« view.js » n’exporte pas « bar »."],
    ["tooLarge", "Ligne refusée : elle dépasse 16 Kio."],
  ] as const) {
    await say(frames()[0], { type: "bad", why: reason });
    expect(why()).toBe(said);
  }
  expect(document.body.textContent).not.toContain("s3cret");
  invoke.mockImplementation(() => Promise.resolve(LINE));
  await say(frames()[0], { type: "line", line: {} });
  expect(why()).toBe("");
});

test("a view that takes the focus from the strip's page is let go, and says no more", async () => {
  const field = document.body.appendChild(document.createElement("input"));
  await open();
  const [frame] = frames();
  expect(frame?.getAttribute("allow")).toBe("focus-without-user-activation 'none'");
  field.focus();
  // A view in a process of its own takes it: the page sees its frame become the active element.
  Object.defineProperty(document, "activeElement", { configurable: true, get: () => frame });
  const given = vi.spyOn(field, "focus").mockImplementation(() => void Reflect.deleteProperty(document, "activeElement"));
  act(() => void document.dispatchEvent(new Event("focusin")));
  expect(given).toHaveBeenCalledTimes(1);
  expect(screen.getByText("Cet aperçu a voulu prendre le clavier.")).toBeTruthy();
  await say(frame, { type: "line", line: {} });
  expect(callsTo("external_bar_read")).toEqual([]);
  field.remove();
});

test("the view gets the data of its program, and its entries ask the program for nothing", async () => {
  const live = { widget: widget.id, data: { free: 12 } };
  render(<Previews live={live}>{page(widget).props.children}</Previews>);
  await say(frames()[0], { type: "hello" });
  fireEvent.click(screen.getByRole("button", { name: "Barre" }));
  await say(frames()[0], { type: "life", event: "answered" });
  const posted = vi.spyOn(frames()[0]?.contentWindow as Window, "postMessage").mockImplementation(() => undefined);
  await say(frames()[0], { type: "hello" });
  expect(posted.mock.calls.at(-1)?.[0]).toMatchObject({ size: "bar", data: { free: 12 } });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(callsTo("external_bar_action")).toEqual([]);
});
