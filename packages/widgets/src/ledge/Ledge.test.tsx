// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "../actions";
import type { WidgetSize } from "../snapshot";
import { Ledge, largeRows } from "./Ledge";
import type { LedgeData, LedgeSession } from "./parse";

const now = new Date("2026-12-19T15:00:00Z");
const session = (over: Partial<LedgeSession> & Pick<LedgeSession, "name" | "status">): LedgeSession => ({
  id: `local:${over.name.toLowerCase()}`,
  tool: "claude",
  project: "Berth",
  question: null,
  since: "2026-12-19T14:56:00Z",
  ...over,
});
const nova = session({ name: "Nova", status: "waiting", question: "Fusionner feat/lot-4 ?" });
const iris = session({ name: "Iris", status: "waiting", question: "Option A ou B ?", since: "2026-12-19T14:48:00Z" });
const otto = session({ name: "Otto", status: "working" });
const max = session({ name: "Max", status: "working" });
const lu = session({ name: "Lu", status: "idle" });
const ok = (sessions: LedgeSession[]): LedgeData => ({ state: "ok", sessions });

function show(data: LedgeData | null, size: WidgetSize, send = vi.fn(() => Promise.resolve(null))) {
  const actions = { send } as unknown as WidgetActions;
  render(
    <WidgetActionsContext.Provider value={actions}>
      <Ledge size={size} data={data} now={now} />
    </WidgetActionsContext.Provider>,
  );
  return send;
}

afterEach(cleanup);

test("small counts the waits", () => {
  show(ok([nova, iris, otto, max, lu]), "small");
  expect(screen.getByText("2")).toBeTruthy();
  expect(screen.getByText("t'attendent")).toBeTruthy();
});

test("small without a wait counts the sessions at work", () => {
  show(ok([otto, max, lu]), "small");
  expect(screen.getByText("2")).toBeTruthy();
  expect(screen.getByText("au travail, personne n'attend")).toBeTruthy();
});

test("small with nobody at work counts the resting ones", () => {
  show(ok([lu, session({ name: "Bix", status: "idle" })]), "small");
  expect(screen.getByText("2")).toBeTruthy();
  expect(screen.getByText("au repos, personne n'attend")).toBeTruthy();
});

test("small with no session says so, with no count", () => {
  show(ok([]), "small");
  expect(screen.getByText("Aucune session")).toBeTruthy();
  expect(screen.queryByText("0")).toBeNull();
});

test("wide lists the waits first, at most 3 rows, the last with the rest", () => {
  show(ok([otto, nova, max, iris, lu]), "wide");
  const rows = screen.getAllByRole("button");
  expect(rows).toHaveLength(3);
  expect(rows[0]?.textContent).toContain("Nova");
  expect(rows[0]?.textContent).toContain("4 min");
  expect(rows[2]?.textContent?.endsWith("+2")).toBe(true);
});

test("large shows a card per wait, Ouvrir on the oldest only, and no answer buttons", () => {
  show(ok([nova, iris, otto, max, lu]), "large");
  expect(screen.getByText("À toi · 2")).toBeTruthy();
  expect(screen.getByText("Fusionner feat/lot-4 ?")).toBeTruthy();
  expect(screen.getByText("Option A ou B ?")).toBeTruthy();
  expect(screen.getAllByRole("button", { name: "Ouvrir" })).toHaveLength(1);
  expect(screen.queryByText("Oui")).toBeNull();
  expect(screen.queryByText("Non")).toBeNull();
});

const crowd = (n: number) => Array.from({ length: n }, (_, i) => session({ name: `S${i}`, status: i % 2 ? "idle" : "working" }));
const lines = () => screen.getAllByRole("button").filter((b) => b.textContent !== "Ouvrir" && !("card" in b.dataset));

test("the large tile fits its lines under its cards", () => {
  expect([largeRows(0), largeRows(1), largeRows(2)]).toEqual([12, 6, 2]);
});

test("large without a wait shows 12 lines, the last with the rest", () => {
  show(ok(crowd(15)), "large");
  expect(lines()).toHaveLength(12);
  expect(lines()[11]?.textContent?.endsWith("+3")).toBe(true);
});

test("large with one wait shows 6 lines, the last with the rest", () => {
  show(ok([nova, ...crowd(10)]), "large");
  expect(lines()).toHaveLength(6);
  expect(lines()[5]?.textContent?.endsWith("+4")).toBe(true);
});

test("large with two waits shows 2 lines, the last with the rest", () => {
  show(ok([nova, iris, otto, max, lu]), "large");
  expect(lines()).toHaveLength(2);
  expect(lines()[0]?.textContent).toContain("Otto");
  expect(lines()[0]?.textContent?.endsWith("Claude")).toBe(true);
  expect(lines()[1]?.textContent?.endsWith("+1")).toBe(true);
});

test("the second wait's card opens its session when clicked", () => {
  const send = show(ok([nova, iris, otto]), "large");
  fireEvent.click(screen.getByRole("button", { name: /Iris/ }));
  expect(send).toHaveBeenCalledWith("open", { id: "local:iris" });
});

test("large keeps every line when they fit, with no +N", () => {
  show(ok([nova, otto, max, lu]), "large");
  expect(lines().map((b) => b.textContent?.endsWith("Claude"))).toEqual([true, true, true]);
});

test("a card's question is clamped to 2 lines; a wait without one shows its project", () => {
  const long = "Une question beaucoup trop longue ".repeat(4);
  show(
    ok([
      { ...nova, question: long },
      { ...iris, question: null, project: "Ledge" },
    ]),
    "large",
  );
  const question = screen.getByText(long.trim(), { normalizer: (t) => t.trim() });
  expect(question.style.overflow).toBe("hidden");
  expect(question.style.getPropertyValue("-webkit-line-clamp")).toBe("2");
  expect(screen.getAllByText("Ledge").length).toBeGreaterThan(1);
});

test("a row and Ouvrir open the session", () => {
  const send = show(ok([nova, otto]), "large");
  fireEvent.click(screen.getByRole("button", { name: "Ouvrir" }));
  expect(send).toHaveBeenCalledWith("open", { id: "local:nova" });
  fireEvent.click(screen.getByRole("button", { name: /Otto/ }));
  expect(send).toHaveBeenCalledWith("open", { id: "local:otto" });
});

test("a wide row opens its session", () => {
  const send = show(ok([nova]), "wide");
  fireEvent.click(screen.getByRole("button", { name: /Nova/ }));
  expect(send).toHaveBeenCalledWith("open", { id: "local:nova" });
});

test("offline offers to start Ledge", () => {
  const send = show({ state: "offline", sessions: [] }, "wide");
  expect(screen.getByText("Ledge ne répond pas")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Démarrer Ledge" }));
  expect(send).toHaveBeenCalledWith("open-app");
});

test("absent says so without a button", () => {
  show({ state: "absent", sessions: [] }, "wide");
  expect(screen.getByText("Ledge n'est pas installé")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
});

test("null renders a placeholder", () => {
  show(null, "small");
  expect(screen.getByText("…")).toBeTruthy();
});

test("both kinds of card are marked as cards inside a widget, Ouvrir as filled with the accent", () => {
  show(ok([nova, iris, otto]), "large");
  expect(document.querySelectorAll(".berth-inset")).toHaveLength(2);
  expect(screen.getByRole("button", { name: "Ouvrir" }).className).toBe("berth-filled");
});
