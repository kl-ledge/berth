import { useId } from "react";
import type { SettingsPage } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";
import { PARTS, searchExternal, searchParts, type Part } from "./parts";
import { partSummary } from "./summaries";
import "./PartList.css";

const MAIN = PARTS.filter((part) => !part.configuration);
/** The widgets' options: sections of the Widgets page, found by the search but not listed. */
const OPTIONS = PARTS.filter((part) => part.configuration);

/** Props shared by the rows. */
interface RowProps {
  part: Part;
  page: SettingsPage;
  onSelect: (page: SettingsPage) => void;
}

function Icon({ path, size }: { path: string; size: number }) {
  return (
    <svg aria-hidden="true" width={size} height={size} viewBox="0 0 24 24">
      <path d={path} />
    </svg>
  );
}

/** A main part: icon chip, label and its live summary (the row's description). */
function MainRow({ part, page, onSelect, summary }: RowProps & { summary: string }) {
  const id = useId();
  return (
    <button
      type="button"
      className="berth-part"
      aria-current={part.page === page ? "page" : undefined}
      aria-labelledby={`${id}-label`}
      aria-describedby={`${id}-sum`}
      onClick={() => onSelect(part.page)}
    >
      <span className="berth-part-chip">
        <Icon path={part.icon} size={16} />
      </span>
      <span id={`${id}-label`} className="berth-part-label">
        {part.label}
      </span>
      <span id={`${id}-sum`} className="berth-part-sum">
        {summary}
      </span>
    </button>
  );
}

/**
 * The parts of Berth: 52 px rows with an icon chip, label and live summary; while searching, only the hits
 * (a widget's options belong to Widgets, whose row shows).
 * @param props - The current `page`, the search `query`, the `snapshot` the summaries read (empty without one),
 * and `onSelect`, called with a chosen page.
 * @returns The part list.
 */
export function PartList({
  page,
  query,
  snapshot,
  onSelect,
}: {
  page: SettingsPage;
  query: string;
  snapshot: Snapshot | undefined;
  onSelect: (page: SettingsPage) => void;
}) {
  const searching = query.trim() !== "";
  const hits = searching ? searchParts(query) : [];
  // A widget's options are a section of Widgets: a hit on one shows the Widgets row.
  const widgetHit = hits.some((hit) => OPTIONS.some((part) => part.page === hit)) || searchExternal(query, snapshot?.external ?? []).length > 0;
  const shown = searching ? MAIN.filter((part) => hits.includes(part.page) || (part.page === "widgets" && widgetHit)) : MAIN;

  return (
    <nav className="berth-parts" aria-label="Parties de Berth">
      {shown.map((part) => (
        <MainRow key={part.page} part={part} page={page} onSelect={onSelect} summary={snapshot ? partSummary(part.page, snapshot) : ""} />
      ))}
      {/* Always rendered: a live region only announces what is added to one that already exists. */}
      <div role="status">{searching && shown.length === 0 && <p className="berth-part-none">Aucun réglage ne correspond.</p>}</div>
    </nav>
  );
}
