import { useId, useRef, useState, type FormEvent } from "react";
import { ageText, parseMercedes, seenAt } from "@berth/widgets";
import { intents } from "../../../lib/ipc";
import type { MercedesSettingsView, SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { send } from "./send";
import { WidgetSection } from "./WidgetSection";

/** The message of a rejected sign-in: the French text Rust sent, or a generic one. */
function messageOf(error: unknown): string {
  return typeof error === "string" && error.trim() ? error : "La connexion a échoué.";
}

/**
 * The sign-in form. The password lives only in the field while typing and is emptied as soon as the
 * call settles, whatever the outcome; it is never kept in state, logged or sent anywhere else.
 */
function SignIn({ mercedes, notice }: { mercedes: MercedesSettingsView; notice: string | null }) {
  const emailId = useId();
  const passwordId = useId();
  const password = useRef<HTMLInputElement>(null);
  const [email, setEmail] = useState(mercedes.email ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (busy) return;
    const secret = password.current?.value ?? "";
    setBusy(true);
    setError(null);
    intents
      .mercedesSignIn(email.trim(), secret)
      .catch((reason: unknown) => setError(messageOf(reason)))
      .finally(() => {
        if (password.current) password.current.value = "";
        setBusy(false);
      });
  };

  return (
    <form className="berth-row berth-form" onSubmit={submit}>
      {mercedes.session === "refused" && (
        <p className="berth-row-desc berth-warn" role="status">
          Mercedes a refusé la connexion enregistrée. Reconnecte-toi.
        </p>
      )}
      <div>
        <span className="berth-row-label">Compte Mercedes me</span>
        <span className="berth-row-desc">Le même que dans l'app Mercedes.</span>
      </div>
      <input
        id={emailId}
        className="berth-field"
        type="email"
        autoComplete="username"
        spellCheck={false}
        placeholder="E-mail"
        aria-label="E-mail"
        value={email}
        onChange={(event) => setEmail(event.target.value)}
      />
      <input
        id={passwordId}
        ref={password}
        className="berth-field"
        type="password"
        autoComplete="current-password"
        placeholder="Mot de passe"
        aria-label="Mot de passe"
      />
      {(error ?? notice) && (
        <p className="berth-row-desc berth-error" role="alert">
          {error ?? notice}
        </p>
      )}
      <button type="submit" className="berth-accent-button berth-form-go" disabled={busy}>
        {busy ? "Connexion…" : "Se connecter"}
      </button>
    </form>
  );
}

/**
 * The signed-in rows: the account, the reading's age, and the car when the account has several.
 * `onSignOutError` gets the French message of a sign-out that left the key in the Credential Manager.
 */
function Account({
  mercedes,
  widget,
  onSignOutError,
}: {
  mercedes: MercedesSettingsView;
  widget: unknown;
  onSignOutError: (message: string) => void;
}) {
  const data = parseMercedes(widget);
  const carName = mercedes.cars.find((car) => car.fin === mercedes.car)?.name;
  const account = [mercedes.email, carName].filter(Boolean).join(" · ");
  const lastSeen = data ? seenAt(data) : null;
  return (
    <>
      <div className="berth-row berth-seg-row">
        <span>
          <span className="berth-row-label">Compte Mercedes me</span>
          <span className="berth-row-desc">{account}</span>
        </span>
        <button
          type="button"
          className="berth-small"
          onClick={() => {
            intents.mercedesSignOut().catch((reason: unknown) => {
              console.error("mercedes_sign_out failed", reason);
              if (typeof reason === "string" && reason.trim()) onSignOutError(reason);
            });
          }}
        >
          Se déconnecter
        </button>
      </div>
      <div className="berth-row berth-seg-row">
        <span>
          <span className="berth-row-label">Relevé</span>
          <span className="berth-row-desc">Toutes les 5 minutes, tant qu'une tuile est affichée. Pause de 0 h à 6 h 05.</span>
        </span>
        {data?.state === "waiting" ? (
          <span className="berth-row-desc" style={data.unreachable ? { color: "var(--warning)" } : undefined}>
            {data.unreachable ? "Mercedes ne répond pas" : "En attente du premier relevé"}
          </span>
        ) : (
          lastSeen !== null && <span className="berth-row-desc">{ageText(lastSeen, new Date())}</span>
        )}
      </div>
      {mercedes.cars.length >= 2 && (
        <div className="berth-row berth-seg-row">
          <span className="berth-row-label">Voiture</span>
          <div className="berth-seg" role="group" aria-label="Voiture">
            {mercedes.cars.map((car) => (
              <button
                key={car.fin}
                type="button"
                aria-pressed={mercedes.car === car.fin}
                onClick={() => send("set_mercedes_car", intents.setMercedesCar(car.fin))}
              >
                {car.name}
              </button>
            ))}
          </div>
        </div>
      )}
    </>
  );
}

/**
 * The Mercedes section of the Widgets page: sign in to Mercedes me, or the account, the age of the last
 * reading and the choice of car once signed in.
 * @param props - `settings` of the snapshot, `widget` (the raw `mercedes` widget data, for the reading's age) and
 * `target` when a widget menu asked for this section (its card is the one lit).
 */
export function Mercedes({ settings, widget, target = false }: { settings: SettingsView; widget: unknown; target?: boolean }) {
  const mercedes = settings.mercedes;
  // A failed sign-out still signs out, so its message is shown above the sign-in form that replaces the account.
  const [signOutError, setSignOutError] = useState<string | null>(null);
  return (
    <WidgetSection kind="mercedes" title="Mercedes" subtitle="La batterie et la charge de ta voiture, lues sur le service Mercedes me.">
      <Group target={target}>
        {mercedes.session === "active" ? (
          <Account mercedes={mercedes} widget={widget} onSignOutError={setSignOutError} />
        ) : (
          <SignIn mercedes={mercedes} notice={signOutError} />
        )}
      </Group>
      <p className="berth-caption">
        Le mot de passe n'est pas gardé. Seule une clé de connexion reste, dans le Gestionnaire d'identifiants de Windows. Seul le préchauffage est
        envoyé à la voiture, quand tu cliques dessus.
      </p>
    </WidgetSection>
  );
}
