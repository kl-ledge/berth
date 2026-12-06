import { Logo } from "../Logo";
import { Page } from "../Page";

/**
 * The About page: logo, name and version.
 * @param props - `version`, the snapshot's `appVersion`.
 */
export function About({ version }: { version: string }) {
  return (
    <Page title="À propos" subtitle="">
      <div className="berth-about">
        <Logo size={48} />
        <div>
          <div className="berth-about-name">Berth</div>
          <div className="berth-about-version">Version {version}</div>
        </div>
      </div>
    </Page>
  );
}
