import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { intents, type MenuTarget } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useRootMotion } from "../../lib/motion";
import { usePopupMotion, type PopupFrom } from "../../lib/popupMotion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { dockItems } from "../dock/dockItems";
import { ContextMenu } from "./ContextMenu";
import { DockBackgroundMenu, DockMenu } from "./DockMenu";
import { pinnedAppFollows } from "./separator";
import { isMenuTarget } from "./target";

/** Event by which Rust reopens the menu window on another target; its payload is the {@link MenuTarget}. */
export const MENU_EVENT = "berth://menu";

/** One opening of the menu: the target, and a counter that tells two openings of the same target apart. */
interface Opening {
  target: MenuTarget;
  count: number;
}

/** How each menu enters: the tile's from the pointer, the dock's up from the dock. */
const FROM: Record<MenuTarget["kind"], PopupFrom> = { tile: "pop", dockApp: "rise", dockBackground: "rise" };

/** The menu of `opening`'s target, and whether it is final as soon as drawn; `null` while it cannot be drawn. */
function menuOf(snapshot: Snapshot, { target, count }: Opening, onReady: () => void): { menu: ReactNode; instant: boolean } | null {
  switch (target.kind) {
    case "tile": {
      const tile = snapshot.tiles.find((candidate) => candidate.id === target.id);
      if (!tile) return null;
      return { menu: <ContextMenu key={count} tile={tile} snapshot={snapshot} />, instant: true };
    }
    case "dockApp": {
      const items = dockItems(snapshot.dock, target.monitor);
      const app = items.find((item) => item.kind === "app" && item.key === target.key);
      if (app?.kind !== "app") return null;
      const open = snapshot.dock.items.some((item) => item.kind === "app" && item.key === target.key && item.running);
      const pinnedFollows = pinnedAppFollows(items, app.key);
      return {
        menu: <DockMenu key={count} app={app} monitor={target.monitor} open={open} pinnedFollows={pinnedFollows} onReady={onReady} />,
        instant: false,
      };
    }
    case "dockBackground":
      return { menu: <DockBackgroundMenu key={count} onReady={onReady} />, instant: false };
  }
}

/**
 * The view of the one reusable menu window: the tile menu, a dock app's menu or the
 * dock's background menu. Rust opens it hidden on a target (the URL's first, then
 * {@link MENU_EVENT}); once it listens for openings and has drawn that target (a dock
 * app's menu once its windows are listed), the view asks to be shown for it with its
 * card's size, so the previous menu never flashes and the window fits the card. Rust
 * shows only the latest opening and answers an older target with {@link MENU_EVENT}
 * again (an event can be sent before the view listens). The card wears the snapshot's
 * surface; under glass it is see-through only while Rust reports the window's glass on
 * ({@link POPUP_GLASS_EVENT}), so it never shows the raw desktop behind it. The card is
 * measured untransformed (phase `before`) and enters once Rust shows the window: the tile
 * menu pops from the pointer, a dock menu rises from the dock ({@link usePopupMotion}).
 * @param props - `target` of the first opening.
 * @returns The menu of the latest opening.
 */
export function MenuWindow({ target }: { target: MenuTarget }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [opening, setOpening] = useState<Opening>({ target, count: 0 });
  // Rust may answer `show_menu` with an opening event: it must find the listener in place.
  const [listening, setListening] = useState(false);
  // The opening (its count) whose menu said it is final.
  const [ready, setReady] = useState(-1);
  const frame = useRef<HTMLDivElement>(null);
  // The card, the frame's one child, read when Rust shows the window.
  const card = useMemo(
    () => ({
      get current() {
        return (frame.current?.firstElementChild as HTMLElement | null | undefined) ?? null;
      },
    }),
    [],
  );
  const motion = usePopupMotion(FROM[opening.target.kind], card);
  const { reset } = motion;
  // The phase, read by the show below without re-running it when the card enters or leaves.
  const phase = useRef(motion.phase);
  useLayoutEffect(() => {
    phase.current = motion.phase;
  }, [motion.phase]);

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(MENU_EVENT, (event) => {
      const next = event.payload;
      if (!isMenuTarget(next)) return;
      // The new card is measured untransformed before it enters.
      reset();
      setOpening((current) => ({ target: next, count: current.count + 1 }));
    });
    void unlisten.then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [reset]);

  const onReady = useCallback(() => setReady(opening.count), [opening.count]);
  const drawn = snapshot ? menuOf(snapshot, opening, onReady) : null;
  const final = drawn !== null && (drawn.instant || ready === opening.count);

  useEffect(() => {
    // Only an untransformed card is measured: one already in keeps the size it was shown at.
    if (!final || !listening || !motion.listening || phase.current !== "before") return;
    const card = frame.current?.firstElementChild?.getBoundingClientRect();
    const size = { width: Math.ceil(card?.width ?? 0), height: Math.ceil(card?.height ?? 0) };
    void intents.showMenu(opening.target, size).catch((error: unknown) => console.error("show_menu failed", error));
  }, [opening, final, listening, motion.listening]);

  const { style, ...frameProps } = motion.frameProps;
  return (
    <div ref={frame} data-glass={glass ? "on" : undefined} {...frameProps} style={{ ...style, "--glass-radius": glassRadius(100) } as CSSProperties}>
      {drawn?.menu}
    </div>
  );
}
