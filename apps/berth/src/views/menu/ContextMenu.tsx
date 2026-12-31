import { plainName } from "../../lib/plainName";
import { useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { intents, type Refusal } from "../../lib/ipc";
import { externalIn, manifestIn } from "../../lib/manifests";
import type { Snapshot, TileView } from "../../lib/snapshot";
import "./menu.css";
import { MenuHeader } from "./MenuHeader";
import { MenuSwitch } from "./MenuSwitch";
import { OwnSection } from "./OwnSection";
import { ownEntries, runMenuIntent } from "./ownEntries";
import { close, next, send } from "./rows";
import { SizeSegment } from "./SizeSegment";
import { NO_ROOM } from "./sizes";

/** The menu's focus stops, top to bottom: each segment's roving choice, each enabled item, each checkbox. */
function stops(menu: HTMLElement): HTMLElement[] {
  return Array.from(
    menu.querySelectorAll<HTMLElement>(
      '[role="menuitemradio"][tabindex="0"], [role="menuitem"]:not([aria-disabled="true"]), [role="menuitemcheckbox"]',
    ),
  );
}

/** The enabled choices of the segment that holds `radio`. */
function segmentOf(radio: Element): HTMLElement[] {
  const group = radio.closest('[role="group"]');
  return group ? Array.from(group.querySelectorAll<HTMLElement>('[role="menuitemradio"]:not([aria-disabled="true"])')) : [];
}

/** Sends `name`'s call and closes the menu once it has answered, so a window it opens comes forward. */
const openThenClose = (name: string, call: () => Promise<unknown>) => () => send(name, call().finally(close));

/**
 * The right-click menu of a tile, built around its widget: a header (icon, name, where the data
 * comes from), the sizes, the widget's own section, « Réglages de <Nom>… », « Dupliquer »,
 * « Ajouter un widget… », the layout lock and « Retirer ce widget ». ↑ ↓ walk the rows, ← → stay
 * in a segment, Escape closes. Focuses the size segment when it mounts; remount it (with a new
 * `key`) for each opening.
 * @param props - `tile` the menu acts on; `snapshot`, the state its rows read.
 * @returns The menu card.
 */
export function ContextMenu({ tile, snapshot }: { tile: TileView; snapshot: Snapshot }) {
  const menu = useRef<HTMLDivElement>(null);
  const [noRoom, setNoRoom] = useState(false);
  // A second click while the first copy is asked would make a second copy.
  const duplicating = useRef(false);
  const manifest = manifestIn(snapshot, tile.kind);
  const { locked } = snapshot.settings;
  // An installed widget's settings are on its page, under Widgets.
  const external = externalIn(snapshot, tile.kind);
  const page = manifest?.settingsPage;
  const openSettings = external?.settings.length
    ? () => intents.openSettings("widgets", { highlight: true, target: { external: external.id } })
    : page && (() => runMenuIntent({ intent: "openSettings", page }));

  useLayoutEffect(() => {
    if (menu.current) stops(menu.current)[0]?.focus();
  }, []);

  const duplicate = () => {
    if (duplicating.current) return;
    duplicating.current = true;
    intents.duplicate(tile.id).then(close, (refusal: Refusal) => {
      // Lack of room is said on the row and the menu stays, ready for another try; any other refusal is only logged.
      if (refusal === "noRoom") {
        duplicating.current = false;
        setNoRoom(true);
        return;
      }
      console.error("widget_duplicate refused", refusal);
      close();
    });
  };

  const remove = () => {
    if (locked) return;
    send("widget_remove", intents.remove(tile.id));
    close();
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const root = menu.current;
    const active = document.activeElement;
    if (!root) return;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        next(stops(root), active, event.key === "ArrowDown" ? 1 : -1)?.focus();
        break;
      case "ArrowLeft":
      case "ArrowRight":
        // The focused choice's own segment only; the choice that takes the focus becomes its stop.
        if (active?.getAttribute("role") !== "menuitemradio") return;
        next(segmentOf(active), active, event.key === "ArrowRight" ? 1 : -1)?.focus();
        break;
      case "Enter":
      case " ":
        // Handled here so that the native activation of a focused button does not fire twice.
        if (active instanceof HTMLElement && root.contains(active)) active.click();
        break;
      case "Escape":
        close();
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  return (
    <div ref={menu} className="berth-menu berth-tile-menu" role="menu" aria-label="Menu du widget" onKeyDown={onKeyDown}>
      <MenuHeader glyph={manifest?.glyph} name={manifest?.name ?? tile.kind} line={manifest?.source(snapshot) ?? "Widget indisponible"} />
      <SizeSegment tile={tile} />
      {manifest && <OwnSection entries={ownEntries(manifest, snapshot)} />}
      {manifest && openSettings && (
        <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={openThenClose("open_settings", openSettings)}>
          Réglages de {plainName(manifest.name)}…
        </button>
      )}
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={duplicate}>
        <span>Dupliquer</span>
        <span className="berth-mi-hint berth-mi-note" role="status">
          {noRoom ? NO_ROOM : ""}
        </span>
      </button>
      <button
        type="button"
        className="berth-mi"
        role="menuitem"
        tabIndex={-1}
        onClick={openThenClose("open_widget_gallery", () => intents.openWidgetGallery({ kind: "tile", id: tile.id }))}
      >
        Ajouter un widget…
      </button>
      <div className="berth-rule" role="separator" />
      <button
        type="button"
        className="berth-mi"
        role="menuitemcheckbox"
        aria-checked={locked}
        tabIndex={-1}
        onClick={() => send("set_locked", intents.setLocked(!locked))}
      >
        <span>Verrouiller la disposition</span>
        <MenuSwitch on={locked} />
      </button>
      <div className="berth-rule" role="separator" />
      <button type="button" className="berth-mi" role="menuitem" data-tone="danger" tabIndex={-1} aria-disabled={locked} onClick={remove}>
        Retirer ce widget
      </button>
    </div>
  );
}
