import { useEffect, useState } from "react";
import { intents, type SessionAction } from "../../../lib/ipc";
import { send } from "../send";
import { MenuItem, MenuRule, Popup, type MenuFrame } from "./Popup";

/** Width of the Berth menu, from the mockup. */
const WIDTH = 250;

/**
 * The menu of Berth's logo: about, settings, the Recycle Bin, the session and quitting.
 * « Vider la Corbeille… » stays grey until Windows says the bin holds something. The two
 * entries of Réglages close the menu once Réglages is open; the others close it first.
 * @param props - Where the menu sits and how it closes; see {@link MenuFrame}.
 * @returns The Berth menu.
 */
export function BerthMenu(props: MenuFrame) {
  const { onClose } = props;
  const [binEmpty, setBinEmpty] = useState(true);

  useEffect(() => {
    let live = true;
    intents.recycleBinIsEmpty().then(
      (empty) => {
        if (live) setBinEmpty(empty);
      },
      (error: unknown) => console.error("recycle_bin_is_empty failed", error),
    );
    return () => {
      live = false;
    };
  }, []);

  const pick = (name: string, call: () => Promise<unknown>) => () => {
    onClose();
    send(name, call());
  };
  // Réglages opens while the bar still holds the foreground, which Windows lets it pass
  // on; closing first would hand the foreground back to the previous window, and Réglages
  // would then open behind it.
  // Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-setforegroundwindow#remarks>
  const openThenClose = (call: () => Promise<unknown>) => () => {
    send("open_settings", call().finally(onClose));
  };
  const session = (action: SessionAction) => pick("session_action", () => intents.sessionAction(action));

  return (
    <Popup {...props} label="Berth" width={WIDTH}>
      <MenuItem label="À propos de Berth" onSelect={openThenClose(() => intents.openSettings("about"))} />
      <MenuItem label="Réglages de Berth…" onSelect={openThenClose(() => intents.openSettings())} />
      <MenuRule />
      <MenuItem label="Ouvrir la Corbeille" onSelect={session("openRecycleBin")} />
      <MenuItem label="Vider la Corbeille…" disabled={binEmpty} onSelect={session("emptyRecycleBin")} />
      <MenuRule />
      <MenuItem label="Verrouiller" shortcut="Win L" keys="Meta+L" onSelect={session("lock")} />
      <MenuItem label="Mettre en veille" onSelect={session("sleep")} />
      <MenuItem label="Redémarrer…" onSelect={session("restart")} />
      <MenuItem label="Éteindre…" onSelect={session("shutDown")} />
      <MenuRule />
      <MenuItem label="Quitter Berth" onSelect={pick("quit", () => intents.quit())} />
    </Popup>
  );
}
