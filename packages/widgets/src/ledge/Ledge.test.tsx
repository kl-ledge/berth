// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "../actions";
import type { WidgetSize } from "../snapshot";
import { Ledge } from "./Ledge";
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

test("small without a wait counts the sessions", () => {
  show(ok([otto, max, lu]), "small");
  expect(screen.getByText("3")).toBeTruthy();
  expect(screen.getByText("au travail, personne n'attend")).toBeTruthy();
});

test("wide lists the waits first, at most 3 rows, the last with the rest", () => {
  show(ok([otto, nova, max, iris, lu]), "wide");
  const rows = screen.getAllByRole("button");
  expect(rows).toHaveLength(3);
  expect(rows[0]?.textContent).toContain("Nova");
  expect(rows[0]?.textContent).toContain("4 min");
  expect(rows[2]?.textContent?.endsWith("+2")).toBe(true);
});

test("large shows a card per wait with one Ouvrir and no answer buttons", () => {
  show(ok([nova, iris, otto, max, lu]), "large");
  expect(screen.getByText("À toi · 2")).toBeTruthy();
  expect(screen.getByText("Fusionner feat/lot-4 ?")).toBeTruthy();
  expect(screen.getByText("Option A ou B ?")).toBeTruthy();
  expect(screen.getAllByRole("button", { name: "Ouvrir" })).toHaveLength(2);
  expect(screen.queryByText("Oui")).toBeNull();
  expect(screen.queryByText("Non")).toBeNull();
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
