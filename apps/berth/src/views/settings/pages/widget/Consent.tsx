import { Fragment } from "react";
import { plainName } from "../../../../lib/plainName";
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

/** Berth's word for what a widget is given: the author's label alone could call a key « Couleur ». */
const KINDS: Readonly<Record<string, string>> = { place: "un lieu", secret: "une clé", account: "un compte" };

/**
 * The question before an installed widget may run (docs/mockups/berth-external-widgets.html): all
 * it may do, and that Berth did not check it. The button that allows answers only a click made on purpose. The focus starts on the button that refuses.
 * @param props - See {@link ConsentProps}.
 * @returns The dialog.
 */
export function Consent({ widget, onAllow, onRefuse, onClose }: ConsentProps) {
  const { program, settings } = widget.access;
  // A setting is named `kind:id`, or `kind:id:fields`.
  const given = settings.map((key) => {
    const [kind = "", id = ""] = key.split(":");
    const label = widget.settings.find((setting) => setting.id === id)?.label ?? id;
    return { key, word: KINDS[kind] ?? "un réglage", label: plainName(label) };
  });
  return (
    <Dialog
      title={
        <>
          Autoriser « <bdi>{plainName(widget.name)}</bdi> » ?
        </>
      }
      actions={[
        { label: "Pas maintenant", onClick: onRefuse },
        { label: "Autoriser", main: true, deliberate: true, onClick: onAllow },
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
            Il reçoit aussi :{" "}
            {given.map(({ key, word, label }, index) => (
              <Fragment key={key}>
                {index > 0 && ", "}
                {word} («{" "}
                <b>
                  <bdi>{label}</bdi>
                </b>{" "}
                »)
              </Fragment>
            ))}
            .
          </p>
        )}
      </div>
      <p className="soft">Berth n’a pas vérifié ce widget. N’acceptez que si vous faites confiance à son auteur.</p>
    </Dialog>
  );
}
