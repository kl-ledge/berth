// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext, type MediaCommand } from "../actions";
import type { MediaState, WidgetSize } from "../snapshot";
import { Music } from "./Music";

const now = new Date(2026, 11, 6, 14, 32);

const track = (over: Partial<MediaState> = {}): MediaState => ({
  title: "Teardrop",
  artist: "Massive Attack",
  playing: false,
  positionMs: 30_000,
  durationMs: 120_000,
  artId: "a1",
  ...over,
});

const ART = "data:image/png;base64,AAAA";

/** Renders the widget with stable actions; `mediaArt` answers {@link ART} by default. */
function show(
  data: MediaState | null,
  size: WidgetSize = "wide",
  mediaCommand = vi.fn<(a: MediaCommand) => void>(),
  mediaArt = vi.fn<(id: string) => Promise<string | null>>(() => Promise.resolve(ART)),
) {
  const actions = { openWidgetSettings: () => undefined, mediaCommand, mediaArt, send: () => Promise.resolve(null) };
  const ui = (d: MediaState | null) => (
    <WidgetActionsContext.Provider value={actions}>
      <Music size={size} data={d} now={now} />
    </WidgetActionsContext.Provider>
  );
  const view = render(ui(data));
  return { ...view, mediaCommand, mediaArt, update: (d: MediaState | null) => view.rerender(ui(d)) };
}

/** The width of the coral part of the progress bar, as written in its style. */
function progressWidth() {
  const fill = screen.getByRole("progressbar").firstElementChild as HTMLElement;
  return fill.style.width;
}

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("no session shows the empty message and disables controls", () => {
  for (const size of ["small", "wide", "large"] as const) {
    const { mediaCommand } = show(null, size);
    expect(screen.getByText("Aucune lecture en cours")).toBeTruthy();
    const buttons = screen.getAllByRole("button");
    expect(buttons.length).toBeGreaterThan(0);
    for (const button of buttons) {
      expect((button as HTMLButtonElement).disabled).toBe(true);
      fireEvent.click(button);
    }
    expect(mediaCommand).not.toHaveBeenCalled();
    cleanup();
  }
});

test("missing art shows the placeholder, no <img>", async () => {
  const { container, mediaArt } = show(track({ artId: null }), "large");
  expect(container.querySelector("img")).toBeNull();
  expect(screen.getByTestId("art-placeholder")).toBeTruthy();
  expect(mediaArt).not.toHaveBeenCalled();
  cleanup();
  const withArt = show(track(), "large");
  await act(async () => undefined);
  expect(withArt.container.querySelector("img")?.getAttribute("src")).toBe(ART);
  expect(screen.queryByTestId("art-placeholder")).toBeNull();
});

test("the art is fetched once per id, not on every snapshot", async () => {
  const { mediaArt, update } = show(track({ positionMs: 1_000 }));
  await act(async () => undefined);
  update(track({ positionMs: 2_000 }));
  update(track({ positionMs: 3_000, playing: true }));
  await act(async () => undefined);
  expect(mediaArt.mock.calls).toEqual([["a1"]]);
  update(track({ artId: "a2" }));
  await act(async () => undefined);
  expect(mediaArt.mock.calls).toEqual([["a1"], ["a2"]]);
});

test("a late reply for a superseded art id is dropped", async () => {
  const replies = new Map<string, (url: string | null) => void>();
  const mediaArt = vi.fn((id: string) => new Promise<string | null>((resolve) => replies.set(id, resolve)));
  const { container, update } = show(track({ artId: "old" }), "wide", undefined, mediaArt);
  update(track({ artId: "new" }));
  await act(async () => replies.get("new")?.("data:new"));
  await act(async () => replies.get("old")?.("data:old"));
  expect(container.querySelector("img")?.getAttribute("src")).toBe("data:new");
});

test("long title is truncated and keeps its full text in title", () => {
  const title = "Une piste au titre beaucoup trop long pour tenir sur une seule ligne de la tuile";
  for (const size of ["small", "wide", "large"] as const) {
    show(track({ title }), size);
    const line = screen.getByText(title);
    expect(line.classList.contains("berth-ellipsis")).toBe(true);
    expect(line.getAttribute("title")).toBe(title);
    cleanup();
  }
});

test("play button label follows the playing state", () => {
  show(track({ playing: false }));
  expect(screen.getByRole("button", { name: "Lecture" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Pause" })).toBeNull();
  cleanup();
  show(track({ playing: true }));
  expect(screen.getByRole("button", { name: "Pause" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Lecture" })).toBeNull();
});

test("buttons send playPause, next, previous", () => {
  const { mediaCommand } = show(track(), "large");
  fireEvent.click(screen.getByRole("button", { name: "Lecture" }));
  fireEvent.click(screen.getByRole("button", { name: "Piste suivante" }));
  fireEvent.click(screen.getByRole("button", { name: "Piste précédente" }));
  expect(mediaCommand.mock.calls).toEqual([["playPause"], ["next"], ["previous"]]);
});

test("progress width is position over duration, 0 when duration is 0", () => {
  show(track({ positionMs: 30_000, durationMs: 120_000 }));
  expect(progressWidth()).toBe("25%");
  cleanup();
  show(track({ positionMs: 30_000, durationMs: 0 }));
  expect(progressWidth()).toBe("0%");
});

test("small has one button, wide and large have three", () => {
  show(track(), "small");
  expect(screen.getAllByRole("button")).toHaveLength(1);
  expect(screen.queryByRole("progressbar")).toBeNull();
  cleanup();
  for (const size of ["wide", "large"] as const) {
    show(track(), size);
    expect(screen.getAllByRole("button")).toHaveLength(3);
    cleanup();
  }
});

test("progress moves on its own while playing and its timer stops on unmount", () => {
  vi.useFakeTimers();
  const { unmount } = show(track({ playing: true, positionMs: 30_000, durationMs: 100_000 }));
  expect(progressWidth()).toBe("30%");
  act(() => vi.advanceTimersByTime(2_000));
  expect(progressWidth()).toBe("32%");
  unmount();
  expect(vi.getTimerCount()).toBe(0);
});

test("progress stays still and runs no timer while paused", () => {
  vi.useFakeTimers();
  show(track({ playing: false, positionMs: 30_000, durationMs: 100_000 }));
  expect(vi.getTimerCount()).toBe(0);
  act(() => vi.advanceTimersByTime(5_000));
  expect(progressWidth()).toBe("30%");
});

test("a new snapshot position restarts the progress from it", () => {
  vi.useFakeTimers();
  const { update } = show(track({ playing: true, positionMs: 10_000, durationMs: 100_000 }));
  act(() => vi.advanceTimersByTime(3_000));
  expect(progressWidth()).toBe("13%");
  update(track({ playing: true, positionMs: 50_000, durationMs: 100_000 }));
  expect(progressWidth()).toBe("50%");
});

test("the progress is marked as a track and play as filled with the accent, the skips are not", () => {
  show(track());
  expect(screen.getByRole("progressbar").classList.contains("berth-track")).toBe(true);
  expect(screen.getByRole("button", { name: "Lecture" }).className).toBe("berth-round berth-filled");
  expect(screen.getByRole("button", { name: "Piste suivante" }).className).toBe("berth-round");
});

/** What Chrome tells Windows while Netflix plays. */
const netflix = (over: Partial<MediaState> = {}) => track({ title: "Netflix", artist: "", artId: null, ...over });

test("Netflix without a cover shows its icon in every size", () => {
  for (const size of ["small", "wide", "large"] as const) {
    show(netflix(), size);
    expect(screen.getByTestId("netflix-icon")).toBeTruthy();
    expect(screen.queryByTestId("art-placeholder")).toBeNull();
    cleanup();
  }
});

test("a track that is not Netflix keeps the placeholder", () => {
  for (const data of [null, netflix({ artist: "Quelqu'un" }), netflix({ title: "Netflix et moi" }), track({ artist: "Netflix", artId: null })]) {
    show(data);
    expect(screen.getByTestId("art-placeholder")).toBeTruthy();
    expect(screen.queryByTestId("netflix-icon")).toBeNull();
    cleanup();
  }
});

test("a cover wins over the Netflix icon, even while it is fetched", async () => {
  const { container } = show(netflix({ artId: "a1" }));
  expect(screen.queryByTestId("netflix-icon")).toBeNull();
  await act(async () => undefined);
  expect(container.querySelector("img")?.getAttribute("src")).toBe(ART);
  expect(screen.queryByTestId("netflix-icon")).toBeNull();
});
