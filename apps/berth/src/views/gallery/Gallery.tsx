import { plainName } from "../../lib/plainName";
import { sizeLabel, type TileSize } from "@berth/widgets";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { intents, type Refusal } from "../../lib/ipc";
import { externalIn, manifestsOf, sizesOf } from "../../lib/manifests";
import type { Snapshot } from "../../lib/snapshot";
import { NO_ROOM } from "../menu/sizes";
import { matches } from "./search";
import { rowId, WidgetList } from "./WidgetList";
import { WidgetPreview } from "./WidgetPreview";
import "./gallery.css";

/** The widget shown and its size; `size` is `null` for its smallest. */
interface Choice {
  kind: string;
  size: TileSize | null;
}

/** Opens the settings where a widget made by others is installed, then closes the gallery. */
function install() {
  const log = (name: string) => (error: unknown) => console.error(`${name} failed`, error);
  void intents
    .openSettings("widgets", { target: "install" })
    .catch(log("open_settings"))
    .then(() => intents.closeGallery())
    .catch(log("close_gallery"));
}

/** The wallpaper of the opening's screen, as a data URL; `null` until Rust answers, or when it has none. */
function useWallpaper(): string | null {
  const [wallpaper, setWallpaper] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    intents.galleryWallpaper().then(
      (url) => {
        if (live) setWallpaper(url ?? null);
      },
      (error: unknown) => console.error("gallery_wallpaper failed", error),
    );
    return () => {
      live = false;
    };
  }, []);
  return wallpaper;
}

/**
 * The widget gallery's card. On the left, the search and the list: Berth's widgets, then the
 * installed ones without error. On the right, the chosen widget as it would look on the desktop,
 * its sizes, and « Ajouter », which places it on the first free cell of the gallery's screen,
 * flying from the preview. The field has the focus when the card mounts (key it by the opening):
 * up and down move in the list, Enter adds. A refusal for lack of room is said beside the button
 * and the gallery stays. One add is asked per opening, until a refusal.
 * @param props - The `snapshot`.
 * @returns The gallery card.
 */
export function Gallery({ snapshot }: { snapshot: Snapshot }) {
  const titleId = useId();
  const listId = useId();
  const field = useRef<HTMLInputElement>(null);
  const tile = useRef<HTMLDivElement>(null);
  const adding = useRef(false);
  const wallpaper = useWallpaper();
  const [query, setQuery] = useState("");
  const [choice, setChoice] = useState<Choice | null>(null);
  // The widget and size last refused for lack of room.
  const [refused, setRefused] = useState<string | null>(null);

  useEffect(() => {
    field.current?.focus();
  }, []);

  const all = manifestsOf(snapshot);
  const listed = all.filter((manifest) => matches(manifest, query));
  // A search that finds nothing leaves the last widget in view; a widget just uninstalled gives way to the first.
  const find = (list: typeof all) => list.find((manifest) => manifest.kind === choice?.kind) ?? list[0];
  const shown = find(listed) ?? find(all);
  if (!shown) return null;
  const sizes = sizesOf(snapshot, shown);
  const wanted = choice?.kind === shown.kind ? choice.size : null;
  const size = sizes.find((offered) => offered === wanted) ?? sizes[0] ?? "1x1";
  const asked = `${shown.kind} ${size}`;
  const author = externalIn(snapshot, shown.kind)?.author;

  const choose = (next: Choice) => {
    setChoice(next);
    setRefused(null);
  };

  const search = (text: string) => {
    setQuery(text);
    // What the search brought up stays chosen once the search is emptied.
    const found = all.filter((manifest) => matches(manifest, text));
    const first = found[0];
    if (first && !found.some((manifest) => manifest.kind === shown.kind)) choose({ kind: first.kind, size: null });
  };

  const add = () => {
    // One add per opening: a second one before Rust closes the gallery would add a second tile.
    if (adding.current) return;
    adding.current = true;
    // The new tile flies from the preview: Rust reads its rectangle in the window.
    const box = tile.current?.getBoundingClientRect();
    const rect = { x: box?.x ?? 0, y: box?.y ?? 0, width: box?.width ?? 0, height: box?.height ?? 0 };
    intents.galleryAdd(shown.kind, size, rect).then(
      () => {
        setRefused(null);
        // Its tile waits for the person's agreement: the question is the settings' to ask.
        const added = externalIn(snapshot, shown.kind);
        if (added && !added.allowed)
          void intents
            .openSettings("widgets", { target: { allow: added.id } })
            .catch((error: unknown) => console.error("open_settings failed", error));
      },
      (refusal: Refusal) => {
        // The gallery stays after a refusal: another size or widget, or the same, may be tried.
        adding.current = false;
        if (refusal === "noRoom") setRefused(asked);
        else console.error("gallery_add refused", refusal);
      },
    );
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    // An input method still composing owns the keys (as in the search window).
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.key === "Enter") {
      event.preventDefault();
      if (!event.repeat && listed.length > 0) add();
      return;
    }
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    event.preventDefault();
    const next = listed[listed.indexOf(shown) + (event.key === "ArrowDown" ? 1 : -1)];
    if (next) choose({ kind: next.kind, size: null });
  };

  const active = listed.length > 0 ? shown.kind : null;
  return (
    <section className="berth-panel berth-gallery" aria-labelledby={titleId}>
      <div className="berth-gallery-side">
        <h2 id={titleId}>Ajouter un widget</h2>
        <input
          ref={field}
          className="berth-gallery-search"
          type="text"
          role="combobox"
          aria-label="Chercher un widget"
          aria-autocomplete="list"
          aria-expanded={listed.length > 0}
          aria-controls={listId}
          aria-activedescendant={active === null ? undefined : rowId(listId, active)}
          placeholder="Chercher"
          spellCheck={false}
          autoComplete="off"
          value={query}
          onChange={(event) => search(event.target.value)}
          onKeyDown={onKeyDown}
        />
        <WidgetList
          id={listId}
          manifests={listed}
          chosen={active}
          placed={new Set(snapshot.tiles.map((placed) => placed.kind))}
          onChoose={(kind) => choose({ kind, size: null })}
        />
        <div className="berth-gallery-foot">
          <button type="button" className="berth-gallery-row" onClick={install}>
            <svg aria-hidden="true" viewBox="0 0 24 24">
              <path d="M12 5v14M5 12h14" />
            </svg>
            Installer un fichier .zip…
          </button>
        </div>
      </div>
      <div className="berth-gallery-main">
        <WidgetPreview manifest={shown} size={size} transparency={snapshot.settings.worn.widgets} wallpaper={wallpaper} tile={tile} />
        <div className="berth-gallery-info">
          <div>
            <h3>{shown.name}</h3>
            <div className="berth-gallery-about">
              <p className="berth-gallery-desc">{shown.description}</p>
              {author && <p className="berth-gallery-author">Par {plainName(author)}</p>}
            </div>
          </div>
          <div className="berth-gallery-acts">
            <div className="berth-gallery-sizes" role="group" aria-label="Taille">
              {sizes.map((offered) => (
                <button key={offered} type="button" aria-pressed={offered === size} onClick={() => choose({ kind: shown.kind, size: offered })}>
                  {sizeLabel(offered)}
                </button>
              ))}
            </div>
            <span className="berth-gallery-no-room" role="status">
              {refused === asked ? NO_ROOM : ""}
            </span>
            <button type="button" className="berth-gallery-add" onClick={add}>
              Ajouter
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
