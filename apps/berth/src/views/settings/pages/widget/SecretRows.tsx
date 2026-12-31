import { type FormEvent, type RefObject, useEffect, useId, useRef, useState } from "react";
import { intents } from "../../../../lib/ipc";
import type { AccountField, ExternalLive, ExternalSetting } from "../../../../lib/snapshot";

type Secret = Extract<ExternalSetting, { type: "secret" }>;
type Account = Extract<ExternalSetting, { type: "account" }>;

/** Most characters of what is typed here, as on the Rust side. */
const MAX_TYPED = 500;

const FIELDS: Readonly<Record<AccountField, { label: string; type: string }>> = {
  email: { label: "E-mail", type: "email" },
  username: { label: "Nom d’utilisateur", type: "text" },
  password: { label: "Mot de passe", type: "password" },
  code: { label: "Code", type: "text" },
};

/**
 * One request at a time, and the French line of the one that failed. What was typed goes through
 * without being kept or logged.
 */
function useRequest() {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const run = (request: () => Promise<void>) => {
    setBusy(true);
    setError("");
    void request()
      .catch((refusal: unknown) => setError(String(refusal)))
      .finally(() => setBusy(false));
  };
  return { busy, error, setError, run };
}

/** Gives the focus to `next` when the control used went away with the change of `kept`. */
function useFocusAfter(kept: boolean, next: RefObject<HTMLElement | null>) {
  const before = useRef(kept);
  useEffect(() => {
    if (before.current !== kept && document.activeElement === document.body) next.current?.focus();
    before.current = kept;
  }, [kept, next]);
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
 * @param props - The `widget`'s id, the `setting`, and whether a key is `kept`.
 */
export function SecretRow({ widget, setting, kept }: { widget: string; setting: Secret; kept: boolean }) {
  const id = useId();
  const field = useRef<HTMLInputElement>(null);
  const { busy, error, run } = useRequest();
  useFocusAfter(kept, field);
  const save = (event: FormEvent) => {
    event.preventDefault();
    const input = field.current;
    if (busy || input === null) return;
    const { value } = input;
    input.focus();
    if (value.trim() === "") return;
    input.value = "";
    run(() => intents.externalSecretSet(widget, setting.id, value));
  };
  return (
    <form className="berth-row berth-city" autoComplete="off" onSubmit={save}>
      <div className="berth-city-head">
        <span>
          <label htmlFor={id}>{setting.label}</label>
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
      <div className="berth-key">
        <input
          ref={field}
          id={id}
          className="berth-field"
          type="password"
          autoComplete="off"
          maxLength={MAX_TYPED}
          aria-describedby={setting.help ? `${id}-help ${id}-kept` : `${id}-kept`}
        />
        <button type="submit" className="berth-small" aria-disabled={busy}>
          Enregistrer
        </button>
      </div>
      <span id={`${id}-kept`} className="berth-row-desc" role="status">
        {kept ? "Clé enregistrée" : "Aucune clé"}
      </span>
      <Refusal error={error} />
    </form>
  );
}

/**
 * The account a widget's program signs in to: its fields, as {@link SecretRow}'s, then its name.
 * @param props - The `widget`'s id, the `setting`, whether it is `signed` in, and the page's `live` names.
 */
export function AccountRow(props: { widget: string; setting: Account; signed: boolean; live: ExternalLive | null }) {
  const { widget, setting, signed, live } = props;
  const id = useId();
  const form = useRef<HTMLFormElement>(null);
  const first = useRef<HTMLElement>(null);
  const { busy, error, setError, run } = useRequest();
  useFocusAfter(signed, first);
  const label = (
    <div>
      <span id={id} className="berth-row-label">
        {setting.label}
      </span>
      {setting.help && <span className="berth-row-desc">{setting.help}</span>}
      {signed && <span className="berth-row-desc">{live?.accounts[setting.id] ? <bdi>{live.accounts[setting.id]}</bdi> : "Connecté"}</span>}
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
            maxLength={MAX_TYPED}
          />
        </div>
      ))}
      <button type="submit" className="berth-accent-button" aria-disabled={busy}>
        {busy ? "Connexion…" : "Se connecter"}
      </button>
      <Refusal error={error} />
    </form>
  );
}
