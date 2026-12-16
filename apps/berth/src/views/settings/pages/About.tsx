import { intents } from "../../../lib/ipc";
import type { UpdateView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Logo } from "../Logo";
import { Page } from "../Page";
import { Credits, ProjectLinks } from "./AboutLinks";
import { send } from "./send";

function statusOf(update: UpdateView): string {
  switch (update.state) {
    case "idle":
      return "Berth cherche aussi tout seul, peu après son démarrage puis toutes les six heures.";
    case "checking":
      return "Recherche en cours…";
    case "upToDate":
      return "Berth est à jour.";
    case "downloading":
      return `Téléchargement de la version ${update.version}…`;
    case "ready":
      return `La version ${update.version} est prête. Berth se ferme, s’installe et redémarre.`;
    case "failed":
      return "La mise à jour n’a pas abouti. Berth réessaiera tout seul.";
  }
}

/**
 * The About page, for someone who discovers Berth: logo, name and version, what Berth is,
 * then its own update (where it stands, and a button that looks for a newer version now or,
 * once one is downloaded, installs it), the links out of Berth and the folded credits.
 * @param props - `version`, the snapshot's `appVersion`, and `update`, its update state.
 */
export function About({ version, update }: { version: string; update: UpdateView }) {
  const busy = update.state === "checking" || update.state === "downloading";
  return (
    <Page title="À propos" subtitle="">
      <div className="berth-about">
        <Logo size={48} />
        <div>
          <div className="berth-about-name">Berth</div>
          <div className="berth-about-version">Version {version} · licence MIT</div>
        </div>
      </div>
      <p className="berth-pitch">Un bureau pour Windows 11 : une barre en haut, un dock en bas et des widgets, à la place de la barre des tâches.</p>
      <Group>
        <div className="berth-row berth-seg-row">
          <span>
            <span className="berth-row-label">Mises à jour</span>
            <span className="berth-row-desc" role="status">
              {statusOf(update)}
            </span>
          </span>
          {update.state === "ready" ? (
            <button type="button" className="berth-small" onClick={() => send("install_update", intents.installUpdate())}>
              Installer
            </button>
          ) : (
            <button type="button" className="berth-small" disabled={busy} onClick={() => send("check_for_update", intents.checkForUpdate())}>
              Rechercher
            </button>
          )}
        </div>
      </Group>
      <ProjectLinks />
      <Credits />
    </Page>
  );
}
