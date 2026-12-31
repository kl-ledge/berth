import type { ExternalWidget } from "../../../../lib/snapshot";
import type { Installer } from "../useInstaller";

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
 * was allowed, with its program's log.
 * @param props - The `widget`, and the page's `installer`, which asks and says.
 */
export function ProgramRows({ widget, installer }: { widget: ExternalWidget; installer: Installer }) {
  const { access, allowed } = widget;
  const { busy } = installer;
  if (access === null) {
    return (
      <div className="berth-row">
        <span className="berth-row-label">Aucun accès</span>
        <span className="berth-row-desc">Ni programme, ni Internet.</span>
      </div>
    );
  }
  const { program } = access;
  if (!allowed) {
    const text = program === null ? "Utiliser certains de vos réglages." : `Lancer ${program}`;
    return <Line label="Accès demandé" text={text} action="Autoriser…" main busy={busy} onAction={() => installer.allow(widget)} />;
  }
  return (
    <>
      <Line
        label="Accès autorisé"
        text={program === null ? "Utilise certains de vos réglages." : `Lance ${program}`}
        action="Retirer l’accord"
        busy={busy}
        onAction={() => installer.forbid(widget)}
      />
      {program !== null && (
        <Line
          label="Journal du programme"
          text="Pour comprendre une erreur."
          action="Ouvrir"
          busy={busy}
          onAction={() => installer.openLog(widget)}
        />
      )}
    </>
  );
}
