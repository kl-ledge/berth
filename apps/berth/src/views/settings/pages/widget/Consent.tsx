import { Fragment } from "react";
import { plainName } from "../../../../lib/plainName";
import type { ExternalAccess, ExternalWidget } from "../../../../lib/snapshot";
import { NewVersion } from "../../../widget/NewVersion";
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
const KINDS: Readonly<Record<string, string>> = { secret: "une clé", account: "un compte" };

/** The author's names for settings, each kept apart from Berth's words. */
function Names({ of }: { of: { key: string; label: string }[] }) {
  return of.map(({ key, label }, index) => (
    <Fragment key={key}>
      {index > 0 && ", "}«{" "}
      <b>
        <bdi>{label}</bdi>
      </b>{" "}
      »
    </Fragment>
  ));
}

/**
 * The question before an installed widget may run (docs/mockups/berth-external-widgets.html): all
 * it may do, and that Berth did not check it. The button that allows answers only a click made on purpose. The focus starts on the button that refuses.
 * @param props - See {@link ConsentProps}.
 * @returns The dialog.
 */
export function Consent({ widget, onAllow, onRefuse, onClose }: ConsentProps) {
  const { program, settings } = widget.access;
  // A setting is named `kind:id`, or `kind:id:fields`.
  const asked = settings.map((key) => {
    const [kind = "", id = ""] = key.split(":");
    const label = widget.settings.find((setting) => setting.id === id)?.label ?? id;
    return { key, kind, word: KINDS[kind] ?? "un réglage", label: plainName(label) };
  });
  const places = asked.filter(({ kind }) => kind === "place");
  const given = asked.filter(({ kind }) => kind !== "place");
  const password = widget.settings.some((setting) => setting.type === "account" && setting.fields.includes("password"));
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
      {widget.allowedBefore && (
        <p>
          <NewVersion version={widget.version} /> Ses réglages, ses clés et ses comptes sont gardés.
        </p>
      )}
      <div className="berth-dlg-what">
        {program !== null && (
          <p>
            Il lance un programme sur ce PC : <b>{program}</b>. Ce programme peut faire tout ce que vous pouvez faire, comme lire vos fichiers ou
            aller sur Internet.
          </p>
        )}
        {places.length > 0 && (
          <p>
            Il connaît le lieu choisi (<Names of={places} />
            ). Ce lieu peut sortir de ce PC, même sans programme. « Comme la météo » suit la ville de la météo quand elle change.
          </p>
        )}
        {given.length > 0 && (
          <p>
            Il reçoit{program !== null || places.length > 0 ? " aussi" : ""} :{" "}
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
            .{password && " Il reçoit le mot de passe que vous tapez."}
          </p>
        )}
      </div>
      <p className="soft">Berth n’a pas vérifié ce widget. N’acceptez que si vous faites confiance à son auteur.</p>
    </Dialog>
  );
}
