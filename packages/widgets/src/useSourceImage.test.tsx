// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext } from "./actions";
import { useSourceImage } from "./useSourceImage";

const URL_A = "data:image/png;base64,AAAA";

function Probe({ id }: { id: string | null }) {
  return <span data-testid="url">{String(useSourceImage(id))}</span>;
}

function show(send: (name: string, payload?: unknown) => Promise<unknown>, id: string | null) {
  const actions = { openWidgetSettings: () => undefined, mediaCommand: () => undefined, mediaArt: () => Promise.resolve(null), send };
  const ui = (i: string | null) => (
    <WidgetActionsContext.Provider value={actions}>
      <Probe id={i} />
    </WidgetActionsContext.Provider>
  );
  const view = render(ui(id));
  return { text: () => view.getByTestId("url").textContent, update: (i: string | null) => view.rerender(ui(i)) };
}

afterEach(cleanup);

test("resolves the data URL the source answers for the id", async () => {
  const send = vi.fn(() => Promise.resolve(URL_A));
  const view = show(send, "champion:103");
  expect(view.text()).toBe("null");
  await act(async () => undefined);
  expect(view.text()).toBe(URL_A);
  expect(send).toHaveBeenCalledWith("image", { id: "champion:103" });
});

test("ignores the answer of an id that is no longer current", async () => {
  const pending: Record<string, (v: unknown) => void> = {};
  const send = (_: string, payload?: unknown) => new Promise<unknown>((resolve) => (pending[(payload as { id: string }).id] = resolve));
  const view = show(send, "champion:1");
  view.update("champion:2");
  await act(async () => pending["champion:2"]!("data:image/png;base64,BBBB"));
  await act(async () => pending["champion:1"]!(URL_A));
  expect(view.text()).toBe("data:image/png;base64,BBBB");
});

test("anything that is not a data URL reads as no image, and no id asks nothing", async () => {
  const send = vi.fn(() => Promise.resolve("https://example.test/a.png"));
  const view = show(send, "emblem:GOLD");
  await act(async () => undefined);
  expect(view.text()).toBe("null");
  cleanup();
  const none = vi.fn(() => Promise.resolve(URL_A));
  show(none, null);
  expect(none).not.toHaveBeenCalled();
});
