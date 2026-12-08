import { memo } from "react";
import type { Hit, Kind, Results } from "../../lib/ipc";
import { KindGlyph } from "./glyphs";
import { useSearchIcon } from "./useSearchIcon";

/** The header of each group, by kind. */
const GROUP_LABELS: Record<Kind, string> = {
  app: "Applications",
  setting: "Réglages",
  file: "Fichiers",
  calc: "Calcul",
  web: "Web",
};

/** The header of the best result. */
const TOP_LABEL = "Meilleur résultat";

/** One labelled part of the list, and the place of its first row in the whole list. */
interface Section {
  name: string;
  label: string;
  hits: Hit[];
  start: number;
}

/**
 * The sections of `results` in display order: the best result, then one per group.
 * @param results - The results, or `null` before the first answer.
 * @returns The sections, each with the place of its first row.
 */
function sectionsOf(results: Results | null): Section[] {
  const parts = [
    ...(results?.top ? [{ name: "top", label: TOP_LABEL, hits: [results.top] }] : []),
    ...(results?.groups ?? []).map((group) => ({ name: group.kind, label: GROUP_LABELS[group.kind], hits: group.hits })),
  ];
  let start = 0;
  return parts.map((part) => {
    const section = { ...part, start };
    start += part.hits.length;
    return section;
  });
}

/**
 * The id of row `index` of a list, for `aria-activedescendant`.
 * @param listId - The id of the listbox.
 * @param index - The row's place, top to bottom.
 * @returns The option's id.
 */
export const optionId = (listId: string, index: number) => `${listId}-o${index}`;

/** What a {@link ResultList} needs. */
export interface ResultListProps {
  /** The id of the listbox, which the field's `aria-controls` names. */
  id: string;
  /** The results to list. */
  results: Results | null;
  /** The key of the selected row. */
  selected: string | null;
  /** Selects a row, as the pointer goes over it. */
  onSelect: (key: string) => void;
  /** Opens a row, on a click. */
  onOpen: (key: string) => void;
}

/**
 * The results as a `role="listbox"`: the best result under « Meilleur résultat », then one
 * `role="group"` per kind, labelled by its header. The rows never take the focus, which
 * stays in the field; the field points at the selected one.
 * @param props - See {@link ResultListProps}.
 * @returns The listbox, hidden when there is no row.
 */
export function ResultList({ id, results, selected, onSelect, onOpen }: ResultListProps) {
  const sections = sectionsOf(results);
  return (
    <div id={id} className="berth-search-list" role="listbox" aria-label="Résultats" hidden={sections.length === 0}>
      {sections.map((section) => {
        const header = `${id}-${section.name}`;
        return (
          <div key={section.name} role="group" aria-labelledby={header}>
            {/* Presentation: the group's name, not an item of the listbox (APG grouped listbox). */}
            <div id={header} className="berth-search-header" role="presentation">
              {section.label}
            </div>
            {section.hits.map((hit, at) => (
              <Row
                key={hit.key}
                id={optionId(id, section.start + at)}
                hit={hit}
                selected={hit.key === selected}
                onSelect={onSelect}
                onOpen={onOpen}
              />
            ))}
          </div>
        );
      })}
    </div>
  );
}

/** What a {@link Row} needs. */
interface RowProps {
  id: string;
  hit: Hit;
  selected: boolean;
  onSelect: (key: string) => void;
  onOpen: (key: string) => void;
}

/** One 40 px row: icon, title, and the subtitle on the right in the second ink. */
const Row = memo(function Row({ id, hit, selected, onSelect, onOpen }: RowProps) {
  return (
    <div
      id={id}
      className="berth-search-row"
      role="option"
      aria-selected={selected}
      // Keeps the focus, and so the caret, in the field.
      onMouseDown={(event) => event.preventDefault()}
      onMouseMove={selected ? undefined : () => onSelect(hit.key)}
      onClick={() => onOpen(hit.key)}
    >
      <RowIcon hit={hit} />
      <span className="berth-search-title">{hit.title}</span>
      {hit.subtitle ? <span className="berth-search-subtitle">{hit.subtitle}</span> : null}
    </div>
  );
});

/** An application's own icon, or a glyph for the kinds that have none; an icon that fails leaves an empty box. */
function RowIcon({ hit }: { hit: Hit }) {
  const src = useSearchIcon(hit.iconId);
  if (hit.kind !== "app") return <KindGlyph kind={hit.kind} />;
  if (src === null) return <span className="berth-search-icon" aria-hidden="true" />;
  return <img className="berth-search-icon" src={src} alt="" />;
}
