import { afterEach, expect, test, vi } from "vitest";

type Handler = (event: { payload: unknown }) => void;
/** What each window listens to, as Tauri does: without a target, a listener hears the events sent to every window. */
const listeners: { handler: Handler; target: string | undefined }[] = [];
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: Handler, options?: { target?: string }) => {
    listeners.push({ handler, target: options?.target });
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webview", () => ({ getCurrentWebview: () => ({ label: "tile-7" }) }));

import { followProgram } from "./programData";

/** Rust's `emit_to(label, …)`. */
const emitTo = (label: string, payload: unknown) =>
  listeners.filter(({ target }) => target === undefined || target === label).forEach(({ handler }) => handler({ payload }));

afterEach(() => void listeners.splice(0));

test("with two widgets that each run a program, a tile hears its own window and its own widget alone", () => {
  const onData = vi.fn();
  const { stop } = followProgram("jeu", () => Promise.resolve(null), onData);
  emitTo("tile-8", { widget: "scores", data: 1 });
  emitTo("tile-8", { widget: "jeu", data: 2 });
  emitTo("tile-7", { widget: "scores", data: 3 });
  expect(onData).not.toHaveBeenCalled();
  emitTo("tile-7", { widget: "jeu", data: 4 });
  expect(onData.mock.calls).toEqual([[4]]);
  stop();
  emitTo("tile-7", { widget: "jeu", data: 5 });
  expect(onData).toHaveBeenCalledOnce();
});
