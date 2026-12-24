import { type ReactNode, useEffect, useId, useRef, useState } from "react";
import type { FileManager } from "@berth/widgets";
import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Switch } from "../controls/Switch";
import { send } from "./send";

type Choice = FileManager["kind"];

/** How to find the program of the managers Berth knows. */
const DETECT = { hold: () => intents.detectHold(), totalCommander: () => intents.detectTotalCommander() };

const DEFAULT_OPEN_ARGS = '"{chemin}"';

interface Drafts {
  name: string;
  exe: string;
  openArgs: string;
  revealArgs: string;
}

function draftsOf(manager: FileManager): Drafts {
  if (manager.kind === "custom") return manager;
  return { name: "", exe: manager.kind === "explorer" ? "" : manager.exe, openArgs: DEFAULT_OPEN_ARGS, revealArgs: "" };
}

function Field(props: {
  label: string;
  value: string;
  onChange: (text: string) => void;
  onCommit: () => void;
  describedBy?: string;
  invalid?: boolean;
  note?: ReactNode;
}) {
  const id = useId();
  return (
    <div className="berth-row">
      <label htmlFor={id}>{props.label}</label>
      <input
        id={id}
        className="berth-field berth-field-gap"
        type="text"
        autoComplete="off"
        spellCheck={false}
        value={props.value}
        aria-invalid={props.invalid ?? false}
        aria-describedby={props.describedBy}
        onChange={(event) => props.onChange(event.target.value)}
        onBlur={props.onCommit}
        onKeyDown={(event) => event.key === "Enter" && props.onCommit()}
      />
      {props.note}
    </div>
  );
}

/**
 * The file manager group of the Dock page: which program opens folders and
 * files, and whether its slot shows in the dock.
 * @param props - `settings` of the snapshot.
 */
export function FileManagerGroup({ settings }: { settings: SettingsView }) {
  const stored = settings.fileManager;
  const selectId = useId();
  const warningId = useId();
  const [choice, setChoice] = useState<Choice>(stored.kind);
  const [drafts, setDrafts] = useState<Drafts>(() => draftsOf(stored));
  const [missing, setMissing] = useState(false);
  const checks = useRef(0);
  const detections = useRef(0);
  const storedKey = JSON.stringify(stored);
  useEffect(() => {
    setChoice(stored.kind);
    setDrafts(draftsOf(stored));
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `storedKey` stands for `stored`.
  }, [storedKey]);

  const check = (exe: string, kind: Choice) => {
    const turn = ++checks.current;
    if (kind === "explorer" || !exe.trim()) return setMissing(false);
    intents
      .fileProgramExists(exe)
      .then((exists) => turn === checks.current && setMissing(!exists))
      .catch(() => undefined);
  };
  // The settings window is hidden and shown again, never unmounted: check the stored program
  // again each time it comes back, as it may have been moved or removed meanwhile.
  useEffect(() => {
    const recheck = () => check(stored.kind === "explorer" ? "" : stored.exe, stored.kind);
    const onVisible = () => document.visibilityState === "visible" && recheck();
    recheck();
    window.addEventListener("focus", recheck);
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      window.removeEventListener("focus", recheck);
      document.removeEventListener("visibilitychange", onVisible);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `storedKey` stands for `stored`.
  }, [storedKey]);

  const submit = (kind: Choice, next: Drafts) => {
    if (kind === "explorer") return send("set_file_manager", intents.setFileManager({ kind }));
    if (!next.exe.trim()) return;
    const manager: FileManager = kind === "custom" ? { kind, ...next } : { kind, exe: next.exe };
    send("set_file_manager", intents.setFileManager(manager));
    check(next.exe, kind);
  };
  const choose = (kind: Choice) => {
    const turn = ++detections.current;
    setChoice(kind);
    if (kind === "explorer") return submit(kind, drafts);
    if (kind === "custom") return;
    DETECT[kind]()
      .then((exe) => {
        if (turn !== detections.current) return;
        if (exe === null) {
          setDrafts((current) => ({ ...current, exe: "" }));
          return check("", kind);
        }
        setDrafts((current) => ({ ...current, exe }));
        submit(kind, { ...drafts, exe });
      })
      .catch((error: unknown) => console.error(`detecting ${kind} failed`, error));
  };
  const edit = (change: Partial<Drafts>) => setDrafts({ ...drafts, ...change });
  const commit = () => submit(choice, drafts);

  return (
    <Group>
      <div className="berth-row">
        <label htmlFor={selectId}>Gestionnaire de fichiers</label>
        <select id={selectId} className="berth-field berth-field-gap" value={choice} onChange={(event) => choose(event.target.value as Choice)}>
          <option value="explorer">Explorateur de fichiers</option>
          <option value="hold">Hold</option>
          <option value="totalCommander">Total Commander</option>
          <option value="custom">Personnalisé</option>
        </select>
      </div>
      <Switch label="Afficher dans le dock" checked={settings.filesInDock} onChange={(on) => send("set_files_in_dock", intents.setFilesInDock(on))} />
      {choice === "custom" && <Field label="Nom" value={drafts.name} onChange={(name) => edit({ name })} onCommit={commit} />}
      {choice !== "explorer" && (
        <Field
          label="Programme"
          value={drafts.exe}
          onChange={(exe) => edit({ exe })}
          onCommit={commit}
          invalid={missing}
          {...(missing ? { describedBy: warningId } : {})}
          note={
            missing && (
              <p id={warningId} className="berth-row-desc" role="status">
                Programme introuvable
              </p>
            )
          }
        />
      )}
      {choice === "custom" && (
        <>
          <Field label="Ouvrir un dossier" value={drafts.openArgs} onChange={(openArgs) => edit({ openArgs })} onCommit={commit} />
          <Field label="Montrer un fichier" value={drafts.revealArgs} onChange={(revealArgs) => edit({ revealArgs })} onCommit={commit} />
          <p className="berth-row-desc">{"{chemin} est remplacé par le dossier ou le fichier."}</p>
        </>
      )}
    </Group>
  );
}
