import { registry, type WidgetManifest } from "@berth/widgets";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { intents, type Refusal } from "../../lib/ipc";
import "./gallery.css";

/** Said under a widget's description when its screen has no free cell for it. */
export const NO_ROOM = "Pas de place sur cet écran";

/** One widget of the gallery: its name, its description and « Ajouter ». */
function GalleryCard({ manifest, first }: { manifest: WidgetManifest; first: boolean }) {
  const nameId = useId();
  const card = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const [noRoom, setNoRoom] = useState(false);

  useEffect(() => {
    if (first) button.current?.focus();
  }, [first]);

  const add = () => {
    // The new tile flies from this card: Rust reads its rectangle in the window.
    const box = card.current?.getBoundingClientRect();
    const rect = { x: box?.x ?? 0, y: box?.y ?? 0, width: box?.width ?? 0, height: box?.height ?? 0 };
    intents.galleryAdd(manifest.kind, rect).then(
      () => setNoRoom(false),
      (refusal: Refusal) => {
        if (refusal === "noRoom") setNoRoom(true);
        else console.error("gallery_add refused", refusal);
      },
    );
  };

  return (
    <div ref={card} className="berth-gallery-card" role="group" aria-labelledby={nameId}>
      <h3 id={nameId} className="berth-gallery-name">
        {manifest.name}
      </h3>
      <div className="berth-gallery-text">
        <p className="berth-gallery-desc">{manifest.description}</p>
        <span className="berth-gallery-no-room" role="status">
          {noRoom ? NO_ROOM : ""}
        </span>
      </div>
      <button ref={button} type="button" className="berth-gallery-add" onClick={add}>
        Ajouter
      </button>
    </div>
  );
}

/**
 * The widget gallery's card: a header, then one card per widget of the registry; « Ajouter »
 * places it at 1×1 on the first free cell of the gallery's screen. A refusal for lack of
 * room is said on that card and the gallery stays. The first « Ajouter » takes the focus
 * when the card mounts (key it by the opening); Escape calls `onClose`.
 * @param props - `onClose`, called on Escape.
 * @returns The gallery card.
 */
export function Gallery({ onClose }: { onClose: () => void }) {
  const titleId = useId();
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "Escape") return;
    event.preventDefault();
    onClose();
  };
  return (
    <section className="berth-panel berth-gallery" aria-labelledby={titleId} onKeyDown={onKeyDown}>
      <header className="berth-gallery-head">
        <h2 id={titleId}>Ajouter un widget</h2>
        <span>Il se place sur la première case libre</span>
      </header>
      <div className="berth-gallery-grid">
        {registry.map((manifest, i) => (
          <GalleryCard key={manifest.kind} manifest={manifest} first={i === 0} />
        ))}
      </div>
    </section>
  );
}
