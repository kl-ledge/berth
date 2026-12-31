import { listen } from "@tauri-apps/api/event";
import { type FormEvent, Fragment, type ReactNode, type RefObject, useEffect, useId, useRef, useState } from "react";
import { intents } from "../../../../lib/ipc";
import type { AccountField, ExternalLive, ExternalSetting } from "../../../../lib/snapshot";

type Secret = Extract<ExternalSetting, { type: "secret" }>;
type Account = Extract<ExternalSetting, { type: "account" }>;

/** Most characters of a field of a sign-in, as on the Rust side; a longer one is told, never cut. */
const MAX_TYPED = 500;

const FIELDS: Readonly<Record<AccountField, { label: string; type: string }>> = {
  email: { label: "E-mail", type: "email" },
  username: { label: "Nom d’utilisateur", type: "text" },
  password: { label: "Mot de passe", type: "password" },
  code: { label: "Code", type: "text" },
};

/** Event by which Rust says that the settings window was closed. It is only hidden: its page lives on. */
const SETTINGS_CLOSED_EVENT = "berth://settings-closed";

/**
 * Makes its rows anew each time the settings window is closed, not when it is minimized (to copy a code, say): what was typed
 * and not sent goes, and so does the wait for a sign-in, which Rust gives up then.
 * @param props - The rows.
 */
export function UntilClosed({ children }: { children: ReactNode }) {
  const [closings, setClosings] = useState(0);
  useEffect(() => {
    const unlisten = listen(SETTINGS_CLOSED_EVENT, () => setClosings((count) => count + 1));
    return () => void unlisten.then((stop) => stop());
  }, []);
  return <Fragment key={closings}>{children}</Fragment>;
}

/** What a row says in place of its fields while its widget may not run. */
const NOT_ALLOWED = "Autorisez d’abord ce widget.";

/**
 * One request at a time, and the French line of the one that failed. What was typed goes through
 * without being kept or logged.
 * @param kept - What the requests change. The control used may go away with it: the focus then goes to `next`, unless it changed by itself.
 * @param next - The control that takes its place.
 * @param row - The row, which takes the focus when nothing takes that place.
 */
function useRequest(kept: boolean, next: RefObject<HTMLElement | null>, row: RefObject<HTMLElement | null>) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const before = useRef(kept);
  const asked = useRef(false);
  useEffect(() => {
    if (before.current === kept) return;
    before.current = kept;
    if (asked.current && document.activeElement === document.body) (next.current ?? row.current)?.focus();
    asked.current = false;
  }, [kept, next, row]);
  /** `stays`: the control used does not go away. */
  const run = (request: () => Promise<void>, { stays = false, done }: { stays?: boolean; done?: () => void } = {}) => {
    asked.current = !stays;
    setBusy(true);
    setError("");
    void request()
      .then(done, (refusal: unknown) => {
        asked.current = false;
        setError(String(refusal));
      })
      .finally(() => setBusy(false));
  };
  return { busy, error, setError, run };
}

/** Why the last request failed, as text: it can come from the widget's program. */
function Refusal({ error }: { error: string }) {
  return error === "" ? null : (
    <p className="berth-warn" role="alert">
      <bdi>{error}</bdi>
    </p>
  );
}

/**
 * A key for an installed widget. The field is not controlled: what is typed is never in React's
 * state, and goes from the field as it is sent. A key that is kept is never read back.
 * @param props - The `widget`'s id, the `setting`, whether a key is `kept`, and whether the widget is `allowed`.
 */
export function SecretRow(props: { widget: string; setting: Secret; kept: boolean; allowed: boolean }) {
  const { widget, setting, kept, allowed } = props;
  const id = useId();
  const field = useRef<HTMLInputElement>(null);
  const row = useRef<HTMLFormElement>(null);
  const { busy, error, run } = useRequest(kept, field, row);
  const [renewed, setRenewed] = useState(false);
  const save = (event: FormEvent) => {
    event.preventDefault();
    const input = field.current;
    if (busy || input === null) return;
    // Copied with a blank or a line end, a key would be refused by its service.
    const value = input.value.trim();
    input.focus();
    if (value === "") return;
    input.value = "";
    setRenewed(false);
    run(() => intents.externalSecretSet(widget, setting.id, value), { stays: true, done: () => setRenewed(kept) });
  };
  return (
    <form
      ref={row}
      className="berth-row berth-city"
      autoComplete="off"
      onSubmit={save}
      {...(!allowed && { role: "group", "aria-label": setting.label, tabIndex: -1 })}
    >
      <div className="berth-city-head">
        <span>
          {allowed ? <label htmlFor={id}>{setting.label}</label> : setting.label}
          {setting.optional && <span className="berth-caption"> · facultative</span>}
        </span>
        {kept && (
          <button
            type="button"
            className="berth-small"
            aria-disabled={busy}
            onClick={() => !busy && run(() => intents.externalSecretClear(widget, setting.id))}
          >
            Retirer
          </button>
        )}
      </div>
      {setting.help && (
        <span id={`${id}-help`} className="berth-row-desc">
          {setting.help}
        </span>
      )}
      {allowed && (
        <div className="berth-key">
          <input
            ref={field}
            id={id}
            className="berth-field"
            type="password"
            autoComplete="off"
            aria-describedby={setting.help ? `${id}-help ${id}-kept` : `${id}-kept`}
          />
          <button type="submit" className="berth-small" aria-disabled={busy}>
            Enregistrer
          </button>
        </div>
      )}
      <span id={`${id}-kept`} className="berth-row-desc" role="status">
        {!kept ? "Aucune clé" : renewed ? "Nouvelle clé enregistrée" : "Clé enregistrée"}
      </span>
      {!allowed && <span className="berth-row-desc">{NOT_ALLOWED}</span>}
      <Refusal error={error} />
    </form>
  );
}

/**
 * The account a widget's program signs in to: its fields, as {@link SecretRow}'s, then its name.
 * @param props - The `widget`'s id, the `setting`, whether it is `signed` in and the widget `allowed`, and the page's `live` names.
 */
export function AccountRow(props: { widget: string; setting: Account; signed: boolean; allowed: boolean; live: ExternalLive | null }) {
  const { widget, setting, signed, allowed, live } = props;
  const id = useId();
  const form = useRef<HTMLFormElement>(null);
  const first = useRef<HTMLElement>(null);
  const row = useRef<HTMLDivElement>(null);
  const { busy, error, setError, run } = useRequest(signed, first, row);
  const name = live?.accounts[setting.id];
  const label = (
    <div>
      <span id={id} className="berth-row-label">
        {setting.label}
      </span>
      {setting.help && <span className="berth-row-desc">{setting.help}</span>}
      {signed && (
        <span className="berth-row-desc">
          Connecté
          {name !== undefined && (
            <>
              {" "}
              : <bdi>{name}</bdi>
            </>
          )}
        </span>
      )}
      {!allowed && <span className="berth-row-desc">{NOT_ALLOWED}</span>}
    </div>
  );
  if (signed) {
    return (
      <div className="berth-row berth-city" role="group" aria-labelledby={id}>
        <div className="berth-city-head">
          {label}
          <button
            ref={first as RefObject<HTMLButtonElement | null>}
            type="button"
            className="berth-small"
            aria-disabled={busy}
            onClick={() => !busy && run(() => intents.externalSignOut(widget, setting.id))}
          >
            Se déconnecter
          </button>
        </div>
        <Refusal error={error} />
      </div>
    );
  }
  if (!allowed) {
    return (
      <div ref={row} tabIndex={-1} className="berth-row berth-city" role="group" aria-labelledby={id}>
        {label}
      </div>
    );
  }
  const signIn = (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    const inputs = [...(form.current?.querySelectorAll("input") ?? [])];
    const empty = inputs.find(({ value }) => value.trim() === "");
    if (empty) {
      setError("Remplissez tous les champs.");
      empty.focus();
      return;
    }
    const long = inputs.find(({ value }) => [...value].length > MAX_TYPED);
    if (long) {
      setError(`${FIELDS[long.name as AccountField].label} : ${MAX_TYPED} caractères au plus.`);
      long.focus();
      return;
    }
    const typed = Object.fromEntries(inputs.map(({ name, value }) => [name, value]));
    for (const input of inputs) input.value = "";
    run(() => intents.externalSignIn(widget, setting.id, typed));
  };
  return (
    <form ref={form} className="berth-row berth-city" aria-labelledby={id} autoComplete="off" noValidate onSubmit={signIn}>
      {label}
      {setting.fields.map((name, index) => (
        <div key={name} className="berth-account-field">
          <label htmlFor={`${id}-${name}`}>{FIELDS[name].label}</label>
          <input
            ref={index === 0 ? (first as RefObject<HTMLInputElement | null>) : undefined}
            id={`${id}-${name}`}
            name={name}
            className="berth-field"
            type={FIELDS[name].type}
            autoComplete="off"
            spellCheck={false}
          />
        </div>
      ))}
      <button type="submit" className="berth-accent-button" aria-disabled={busy}>
        {busy ? "Connexion…" : "Se connecter"}
      </button>
      <span className="berth-row-desc" role="status">
        {busy && "Connexion en cours, une minute au plus."}
      </span>
      <Refusal error={error} />
    </form>
  );
}
