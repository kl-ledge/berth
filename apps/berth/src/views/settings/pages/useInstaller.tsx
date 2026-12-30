import { useEffect, useRef, useState, type ReactNode } from "react";
import { intents, type PickedWidget } from "../../../lib/ipc";
import type { ExternalWidget } from "../../../lib/snapshot";
import { Dialog } from "../controls/Dialog";

/** What the group says under its list, and whether it is a failure. */
interface Said {
  text: string;
  failed: boolean;
}

/** An archive whose widget would replace an installed one. */
type Replacement = Extract<PickedWidget, { state: "ready" }> & { replaces: object };

/** The dialog that is open, and what it is about. */
type Asked =
  { ask: "invalid"; reason: string } | { ask: "replace"; picked: Replacement } | { ask: "uninstall"; widget: ExternalWidget; tiles: number };

/** « Mon jeu » 1.1.0, or the name alone without a version. */
const labelled = (name: string, version: string | null) => (version === null ? `« ${name} »` : `« ${name} » ${version}`);

/** The question before a replacement: it names both widgets when they are not the same. */
function replaceTitle({ name, version, replaces }: Replacement): string {
  if (name !== replaces.name) return `Remplacer ${labelled(replaces.name, replaces.version)} par ${labelled(name, version)} ?`;
  const versions = version === null || replaces.version === null ? "" : ` ${replaces.version} par ${version}`;
  return `Remplacer « ${name} »${versions} ?`;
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
  /** Opens the widgets folder. */
  openFolder: () => void;
  /** Counts the widgets uninstalled, once their dialog is closed: the row that had the focus goes. */
  removals: number;
}

/**
 * Installs and removes widgets: the commands, the dialogs they need and what they say.
 * @returns The state and the actions of the group « Widgets installés ».
 */
export function useInstaller(): Installer {
  const [busy, setBusy] = useState(false);
  const running = useRef(false);
  const [said, setSaid] = useState<Said>({ text: "", failed: false });
  const [asked, setAsked] = useState<Asked | null>(null);
  /** Counts the dialogs: one that takes the place of another is a new one, which takes the focus. */
  const [dialogs, setDialogs] = useState(0);
  /** The archive that waits for the answer to the open dialog. */
  const waiting = useRef<string | null>(null);
  const removed = useRef(false);
  const [removals, setRemovals] = useState(0);
  const left = useRef(false);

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
    const { token, name, version, replaces } = picked;
    // The page was left while the archive was unpacked.
    if (left.current) return intents.externalDiscard(token);
    if (replaces === null) {
      await intents.externalInstall(token);
      say(`« ${name} » est installé.`);
    } else if (version !== null && version === replaces.version && name === replaces.name) {
      await intents.externalDiscard(token);
      say(`${labelled(name, version)} est déjà installé.`);
    } else {
      waiting.current = token;
      ask({ ask: "replace", picked: { ...picked, replaces } });
    }
  };

  const close = () => {
    setAsked(null);
    dropWaiting();
    if (removed.current) setRemovals((count) => count + 1);
    removed.current = false;
  };

  const dialogOf = (open: Asked) => {
    switch (open.ask) {
      case "invalid":
        return (
          <Dialog key={dialogs} title="Ce fichier n’est pas un widget" actions={[{ label: "Fermer", main: true }]} onClose={close}>
            <p>{open.reason}</p>
          </Dialog>
        );
      case "replace": {
        const { token, name, version } = open.picked;
        const install = () => {
          waiting.current = null;
          return run(async () => {
            await intents.externalInstall(token);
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
      case "uninstall": {
        const { widget, tiles } = open;
        const uninstall = () =>
          run(async () => {
            await intents.externalUninstall(widget.id);
            removed.current = true;
            say(`« ${widget.name} » est désinstallé.`);
          });
        const stays = tilesLine(tiles);
        return (
          <Dialog
            key={dialogs}
            title={`Désinstaller « ${widget.name} » ?`}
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
    openFolder: () => void run(intents.externalOpenFolder),
    removals,
  };
}
