import type { ExternalAccess, ExternalWidget } from "../../../../lib/snapshot";
import { Dialog } from "../../controls/Dialog";

/** Props of {@link Consent}. */
export interface ConsentProps {
  /** The widget as it was when the question opened: what is shown is what is agreed to. */
  widget: ExternalWidget & { access: ExternalAccess };
  /** Agrees to the access shown. */
  onAllow: () => Promise<void>;
  /** « Pas maintenant ». */
  onRefuse: () => void;
  /** Closes the question. */
  onClose: () => void;
}

/**
 * The question before an installed widget may run (docs/mockups/berth-external-widgets.html): all
 * it may do, and that Berth did not check it. The focus starts on the button that refuses.
 * @param props - See {@link ConsentProps}.
 * @returns The dialog.
 */
export function Consent({ widget, onAllow, onRefuse, onClose }: ConsentProps) {
  const { program, settings } = widget.access;
  // A setting is named `kind:id`, or `kind:id:fields`.
  const given = settings.map((key) => widget.settings.find(({ id }) => id === key.split(":")[1])?.label ?? key);
  return (
    <Dialog
      title={`Autoriser « ${widget.name} » ?`}
      actions={[
        { label: "Pas maintenant", onClick: onRefuse },
        { label: "Autoriser", main: true, onClick: onAllow },
      ]}
      onClose={onClose}
    >
      <div className="berth-dlg-what">
        {program !== null && (
          <p>
            Il lance un programme sur ce PC : <b>{program}</b>. Ce programme peut faire tout ce que vous pouvez faire, comme lire vos fichiers ou
            aller sur Internet.
          </p>
        )}
        {given.length > 0 && (
          <p>
            Il reçoit aussi : <b>{given.join(", ")}</b>.
          </p>
        )}
      </div>
      <p className="soft">Berth n’a pas vérifié ce widget. N’acceptez que si vous faites confiance à son auteur.</p>
    </Dialog>
  );
}
