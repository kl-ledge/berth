import { intents, type WebLink } from "../../../lib/ipc";
import { Group } from "../controls/Group";
import { send } from "./send";

/** One row: what the link is, what to expect behind it, and an arrow out of Berth. */
function LinkRow({ link, label, detail }: { link: WebLink; label: string; detail: string }) {
  return (
    <button type="button" className="berth-row berth-link" onClick={() => send("open_web_link", intents.openWebLink(link))}>
      <span>{label}</span>
      <span className="berth-row-desc">{detail}</span>
      <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24">
        <path d="M8 7h9v9M17 7L7 17" />
      </svg>
    </button>
  );
}

/** Where to go from the About page: Berth's code, its release notes and the form that reports a problem. */
export function ProjectLinks() {
  return (
    <Group>
      <LinkRow link="source" label="Code source" detail="GitHub" />
      <LinkRow link="releases" label="Notes de version" detail="en anglais" />
      <LinkRow link="issues" label="Signaler un problème" detail="GitHub" />
    </Group>
  );
}

/**
 * The credits, folded: the sources of the widgets' data with their licences, which ask
 * to be named, and the notice Riot Games asks of a project that uses its game.
 */
export function Credits() {
  return (
    <details className="berth-fold">
      <summary>
        <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24">
          <path d="M9 6l6 6-6 6" />
        </svg>
        Crédits et mentions légales
      </summary>
      <div>
        <Group>
          <LinkRow link="openMeteo" label="Open-Meteo" detail="météo · CC BY 4.0" />
          <LinkRow link="adsbLol" label="adsb.lol" detail="avions · ODbL" />
          <LinkRow link="adsbdb" label="adsbdb" detail="indicatifs des vols" />
        </Group>
        <p className="berth-caption">
          Berth n’est pas approuvé par Riot Games et ne reflète pas l’avis de Riot Games ni des personnes qui produisent ou gèrent ses jeux. League of
          Legends et Riot Games sont des marques ou des marques déposées de Riot Games, Inc.
        </p>
      </div>
    </details>
  );
}
