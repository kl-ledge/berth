import { useEffect, useEffectEvent, useRef, useState, type ReactNode } from "react";
import { intents, type PickedWidget } from "../../../lib/ipc";
import { plainName, plainVersion } from "../../../lib/plainName";
import type { ExternalWidget } from "../../../lib/snapshot";
import { Dialog } from "../controls/Dialog";
import { Consent, type ConsentProps } from "./widget/Consent";

/** What the group says under its list, and whether it is a failure. */
interface Said {
  text: string;
  failed: boolean;
}

/** An archive whose widget would replace an installed one. */
type Replacement = Extract<PickedWidget, { state: "ready" }> & { replaces: object };

/** The dialog that is open, and what it is about. */
type Asked =
  | { ask: "invalid"; reason: string }
  | { ask: "replace"; picked: Replacement }
  | { ask: "uninstall"; widget: ExternalWidget; tiles: number }
  | { ask: "allow"; widget: ConsentProps["widget"] }
  | { ask: "forbid"; widget: ExternalWidget };

/** The name of a widget in a sentence. */
const quoted = (name: string) => `« ${plainName(name)} »`;
/** « Mon jeu » 1.1.0, or the name alone without a version. */
const labelled = (name: string, version: string | null) => [quoted(name), plainVersion(version)].filter(Boolean).join(" ");

/** The name of a widget in a dialog's title, where one written from right to left stays in its place. */
const Quoted = ({ name }: { name: string }) => (
  <>
    « <bdi>{plainName(name)}</bdi> »
  </>
);

/** A version after a name in a dialog's title, if there is one. */
const After = ({ version }: { version: string | null }) => {
  const shown = plainVersion(version);
  return (
    shown !== null && (
      <>
        {" "}
        <bdi>{shown}</bdi>
      </>
    )
  );
};

/** The question before a replacement: it names both widgets when they are not the same. */
function replaceTitle({ name, version, replaces }: Replacement): ReactNode {
  const renamed = name !== replaces.name;
  const known = plainVersion(version) !== null && plainVersion(replaces.version) !== null;
  return (
    <>
      Remplacer <Quoted name={replaces.name} />
      {(renamed || known) && (
        <>
          <After version={replaces.version} /> par
          {renamed && (
            <>
              {" "}
              <Quoted name={name} />
            </>
          )}
          <After version={version} />
        </>
      )}{" "}
      ?
    </>
  );
}

/** What stays of an uninstalled widget with `count` tiles; none, no line. */
function tilesLine(count: number): string | null {
  if (count === 0) return null;
  const which = count > 1 ? `Ses ${count} tuiles restent posées et affichent` : "Sa tuile reste posée et affiche";
  return `${which} « Widget indisponible ».`;
}

/** What {@link useInstaller} gives the group. */
export interface Installer {
  /** Whether a command runs: the group's buttons are disabled. */
  busy: boolean;
  /** The line under the list. */
  said: Said;
  /** The open dialog, if any. */
  dialog: ReactNode;
  /** Asks for an archive in Windows' dialog, then installs it, after a question when it replaces a widget. */
  pick: () => void;
  /** Asks before uninstalling `widget`, which `tiles` tiles show. */
  uninstall: (widget: ExternalWidget, tiles: number) => void;
  /** Asks whether `widget` may do what it wants to, unless it needs no agreement or has it. */
  allow: (widget: ExternalWidget) => void;
  /** Withdraws the agreement given to `widget`. */
  forbid: (widget: ExternalWidget) => void;
  /** Opens the log of the program of `widget`. */
  openLog: (widget: ExternalWidget) => void;
  /** Opens the widgets folder. */
  openFolder: () => void;
}

/** Milliseconds before the first words, for the status line to be known to a screen reader. */
const FIRST_MS = 100;
/** Milliseconds the snapshot may take to show a widget just installed: past them, nothing is asked of itself. */
const INSTALLED_MS = 3000;

/** Whether a key or an account of `widget` is kept: they go with its agreement. */
const keepsSecrets = ({ settings, values }: ExternalWidget) =>
  settings.some(({ id, type }) => (type === "secret" || type === "account") && values[id] === true);

/** Whether the person has something to answer for `widget`. */
const asksFor = (widget: ExternalWidget): widget is ConsentProps["widget"] => widget.access !== null && !widget.allowed;

/**
 * Installs and removes widgets: the commands, the dialogs they need and what they say.
 * @param widgets - The installed widgets: one just installed that needs an agreement asks for it once it is there.
 * @param first - What to say at first, if anything: written a moment later, since a live region only announces what is added to one already there.
 * @returns The state and the actions, for the list and for a widget's page.
 */
export function useInstaller(widgets: readonly ExternalWidget[], first = ""): Installer {
  const [busy, setBusy] = useState(false);
  const running = useRef(false);
  const [said, setSaid] = useState<Said>({ text: "", failed: false });
  const [asked, setAsked] = useState<Asked | null>(null);
  /** Counts the dialogs: one that takes the place of another is a new one, which takes the focus. */
  const [dialogs, setDialogs] = useState(0);
  /** The archive that waits for the answer to the open dialog. */
  const waiting = useRef<string | null>(null);
  const left = useRef(false);
  /** The widget just installed, until the snapshot shows what it asks for, and the revision it replaced. */
  const [installed, setInstalled] = useState<{ id: string; before: number | undefined } | null>(null);

  const say = (text: string) => setSaid({ text, failed: false });
  const fail = (error: unknown) => {
    console.error("external widgets", error);
    setSaid({ text: typeof error === "string" ? error : "L’opération a échoué.", failed: true });
  };

  const ask = (next: Asked) => {
    setAsked(next);
    setDialogs((count) => count + 1);
  };

  /** Drops the archive that waits, if any: nobody will answer for it. */
  const dropWaiting = () => {
    if (waiting.current !== null) intents.externalDiscard(waiting.current).catch(fail);
    waiting.current = null;
  };

  useEffect(() => {
    left.current = false;
    return () => {
      left.current = true;
      dropWaiting();
    };
  }, []); // eslint-disable-line react-hooks/exhaustive-deps -- `dropWaiting` reads refs only

  useEffect(() => {
    if (first === "") return;
    const timer = setTimeout(() => !running.current && setSaid({ text: first, failed: false }), FIRST_MS);
    return () => clearTimeout(timer);
  }, [first]);

  const arrived =
    installed === null ? undefined : widgets.find((widget) => widget.id === installed.id && widget.revision !== installed.before && asksFor(widget));
  useEffect(() => {
    if (installed === null) return;
    const timer = setTimeout(() => setInstalled(null), INSTALLED_MS);
    return () => clearTimeout(timer);
  }, [installed]);
  const asksNow = useEffectEvent((widget: ExternalWidget) => {
    setInstalled(null);
    if (asksFor(widget)) ask({ ask: "allow", widget });
  });
  useEffect(() => {
    if (arrived) asksNow(arrived);
  }, [arrived]);

  /** Runs one command at a time; its failure is said, never thrown. */
  const run = async (work: () => Promise<void>) => {
    if (running.current) return;
    running.current = true;
    setBusy(true);
    say("");
    await work().catch(fail);
    running.current = false;
    setBusy(false);
  };

  const pick = async () => {
    const picked = await intents.externalPick();
    if (picked.state === "cancelled") return;
    if (picked.state === "invalid") return ask({ ask: "invalid", reason: picked.reason });
    const { token, id, name, version, replaces } = picked;
    // The page was left while the archive was unpacked.
    if (left.current) return intents.externalDiscard(token);
    if (replaces === null) {
      await intents.externalInstall(token);
      setInstalled({ id, before: undefined });
      say(`${quoted(name)} est installé.`);
    } else if (version !== null && version === replaces.version && name === replaces.name) {
      await intents.externalDiscard(token);
      say(`${labelled(name, version)} est déjà installé.`);
    } else {
      waiting.current = token;
      ask({ ask: "replace", picked: { ...picked, replaces } });
    }
  };

  const forbid = async (widget: ExternalWidget) => {
    await intents.externalForbid(widget.id).catch((refusal: unknown) => Promise.reject(new Error(String(refusal))));
    say(`${quoted(widget.name)} n’est plus autorisé.`);
  };

  const dialogOf = (open: Asked) => {
    const close = () => {
      // Another question may have taken its place while its button's command ran.
      setAsked((now) => (now === open ? null : now));
      dropWaiting();
    };
    switch (open.ask) {
      case "invalid":
        return (
          <Dialog key={dialogs} title="Ce fichier n’est pas un widget" actions={[{ label: "Fermer", main: true }]} onClose={close}>
            <p>{open.reason}</p>
          </Dialog>
        );
      case "replace": {
        const { token, id, name, version } = open.picked;
        const install = () => {
          waiting.current = null;
          return run(async () => {
            const before = widgets.find((widget) => widget.id === id)?.revision;
            await intents.externalInstall(token);
            setInstalled({ id, before });
            say(`${labelled(name, version)} est installé.`);
          });
        };
        return (
          <Dialog
            key={dialogs}
            title={replaceTitle(open.picked)}
            actions={[{ label: "Annuler" }, { label: "Remplacer", main: true, onClick: install }]}
            onClose={close}
          >
            <p className="soft">Ses réglages et ses tuiles sont gardés.</p>
          </Dialog>
        );
      }
      case "allow": {
        const { widget } = open;
        const allow = () =>
          run(async () => {
            try {
              await intents.externalAllow(widget.id, widget.access);
              say(`${quoted(widget.name)} est autorisé.`);
            } catch (refusal) {
              // A refusal is a code, not a line to show.
              if (refusal !== "badValue") throw new Error(String(refusal));
              setSaid({ text: "Ce widget a changé. Relisez ce qu’il demande.", failed: true });
            }
          });
        return (
          <Consent key={dialogs} widget={widget} onAllow={allow} onRefuse={() => say(`${quoted(widget.name)} reste inactif.`)} onClose={close} />
        );
      }
      case "forbid": {
        const { widget } = open;
        return (
          <Dialog
            key={dialogs}
            title={
              <>
                Retirer l’accord de <Quoted name={widget.name} /> ?
              </>
            }
            actions={[{ label: "Annuler" }, { label: "Retirer l’accord", main: true, onClick: () => run(() => forbid(widget)) }]}
            onClose={close}
          >
            <p>Ses clés et ses comptes seront effacés.</p>
          </Dialog>
        );
      }
      case "uninstall": {
        const { widget, tiles } = open;
        const uninstall = () =>
          run(async () => {
            await intents.externalUninstall(widget.id);
            say(`${quoted(widget.name)} est désinstallé.`);
          });
        const stays = tilesLine(tiles);
        return (
          <Dialog
            key={dialogs}
            title={
              <>
                Désinstaller <Quoted name={widget.name} /> ?
              </>
            }
            actions={[{ label: "Annuler" }, { label: "Désinstaller", main: true, onClick: uninstall }]}
            onClose={close}
          >
            <p>Son dossier, ses réglages et ses données sont supprimés.</p>
            {stays && <p className="soft">{stays}</p>}
          </Dialog>
        );
      }
    }
  };

  return {
    busy,
    said,
    dialog: asked && dialogOf(asked),
    pick: () => void run(pick),
    uninstall: (widget, tiles) => {
      if (!running.current) ask({ ask: "uninstall", widget, tiles });
    },
    allow: (widget) => {
      if (!running.current && asksFor(widget)) ask({ ask: "allow", widget });
    },
    forbid: (widget) => {
      if (!keepsSecrets(widget)) void run(() => forbid(widget));
      else if (!running.current) ask({ ask: "forbid", widget });
    },
    openLog: (widget) => void run(() => intents.externalOpenLog(widget.id)),
    openFolder: () => void run(intents.externalOpenFolder),
  };
}
