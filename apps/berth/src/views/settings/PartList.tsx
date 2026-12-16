import { Fragment, useEffect, useId, useState } from "react";
import type { SettingsPage } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";
import { isConfiguration, PARTS, searchParts, type Part } from "./parts";
import { partSummary } from "./summaries";
import "./PartList.css";

const MAIN = PARTS.filter((part) => !part.configuration);
const CONFIGURATION = PARTS.filter((part) => part.configuration);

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

/** A widget's configuration, indented under Widgets: icon and label, no chip, no summary. */
function SubRow({ part, page, onSelect }: RowProps) {
  return (
    <button type="button" className="berth-part-sub" aria-current={part.page === page ? "page" : undefined} onClick={() => onSelect(part.page)}>
      <Icon path={part.icon} size={14} />
      <span>{part.label}</span>
    </button>
  );
}

/**
 * The parts of Berth: 52 px rows with an icon chip, label and live summary; « Configuration » folded under Widgets;
 * while searching, only the hits.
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
  const configId = useId();
  const onConfiguration = isConfiguration(page);
  const [open, setOpen] = useState(onConfiguration);
  // Rust can switch the open window to a widget page; show where it landed.
  useEffect(() => {
    if (onConfiguration) setOpen(true);
  }, [onConfiguration, page]);

  const searching = query.trim() !== "";
  const hits = searching ? searchParts(query) : [];
  const configHits = CONFIGURATION.filter((part) => hits.includes(part.page));
  const shownMain = searching ? MAIN.filter((part) => hits.includes(part.page) || (part.page === "widgets" && configHits.length > 0)) : MAIN;
  const subRows = (parts: readonly Part[]) => parts.map((sub) => <SubRow key={sub.page} part={sub} page={page} onSelect={onSelect} />);
  const row = (part: Part) => (
    <MainRow key={part.page} part={part} page={page} onSelect={onSelect} summary={snapshot ? partSummary(part.page, snapshot) : ""} />
  );

  return (
    <nav className="berth-parts" aria-label="Parties de Berth">
      {shownMain.map((part) =>
        part.page !== "widgets" ? (
          row(part)
        ) : (
          <Fragment key={part.page}>
            {row(part)}
            {searching ? (
              subRows(configHits)
            ) : (
              <>
                <button type="button" className="berth-part-group" aria-expanded={open} aria-controls={configId} onClick={() => setOpen(!open)}>
                  <svg className="berth-part-chevron" aria-hidden="true" width="12" height="12" viewBox="0 0 24 24">
                    <path d="M9 6l6 6-6 6" />
                  </svg>
                  <span>Configuration</span>
                </button>
                <div id={configId} className="berth-part-config" hidden={!open}>
                  {subRows(CONFIGURATION)}
                </div>
              </>
            )}
          </Fragment>
        ),
      )}
      {/* Always rendered: a live region only announces what is added to one that already exists. */}
      <div role="status">{searching && hits.length === 0 && <p className="berth-part-none">Aucun réglage ne correspond.</p>}</div>
    </nav>
  );
}
