import type { ExternalWidget } from "../../../../lib/snapshot";
import type { Installer } from "../useInstaller";
import { keptLine } from "./kept";

interface LineProps {
  label: string;
  text: string;
  action: string;
  /** Whether its button is the accented one. */
  main?: boolean;
  busy: boolean;
  onAction: () => void;
}

/** One line of the card, with what can be done about it. */
function Line({ label, text, action, main = false, busy, onAction }: LineProps) {
  return (
    <div className="berth-row berth-wp-line">
      <div>
        <span className="berth-row-label">{label}</span>
        <span className="berth-row-desc">{text}</span>
      </div>
      <button type="button" className={main ? "berth-small berth-xw-go" : "berth-small"} aria-disabled={busy} onClick={() => !busy && onAction()}>
        {action}
      </button>
    </div>
  );
}

/**
 * What an installed widget may do, on its page: nothing, what it waits to be allowed, or what it
 * was allowed, with the log of its program and of its lines in the top bar.
 * @param props - The `widget`, and the page's `installer`, which asks and says.
 */
export function ProgramRows({ widget, installer }: { widget: ExternalWidget; installer: Installer }) {
  const { access, allowed } = widget;
  const { busy } = installer;
  const program = access?.program ?? null;
  const log = allowed && (program !== null || widget.bar !== null) && (
    <Line
      label={program === null ? "Journal du widget" : "Journal du programme"}
      text="Pour comprendre une erreur."
      action="Ouvrir"
      busy={busy}
      onAction={() => installer.openLog(widget)}
    />
  );
  if (access === null) {
    return (
      <>
        <div className="berth-row">
          <span className="berth-row-label">Aucun accès</span>
          <span className="berth-row-desc">Ni programme, ni Internet.</span>
        </div>
        {log}
      </>
    );
  }
  const line = allowed
    ? {
        label: "Accès autorisé",
        text: program === null ? "Utilise certains de vos réglages." : `Lance ${program}`,
        action: "Retirer l’accord",
        onAction: () => installer.forbid(widget),
      }
    : {
        label: "Accès demandé",
        text: program === null ? "Utiliser certains de vos réglages." : `Lancer ${program}`,
        action: "Autoriser…",
        main: true,
        onAction: () => installer.allow(widget),
      };
  return (
    <>
      {/* One line for both, so that its button keeps the focus when the answer changes. */}
      <Line {...line} busy={busy} />
      {!allowed && widget.allowedBefore && (
        <Line label="Accord d’avant" text={keptLine(widget)} action="Retirer l’accord" busy={busy} onAction={() => installer.forbid(widget)} />
      )}
      {log}
    </>
  );
}
