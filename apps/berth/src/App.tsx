import { BarWindow } from "./views/bar/BarWindow";
import { MenuWindow } from "./views/menu/MenuWindow";
import { isSettingsPage, SettingsWindow } from "./views/settings/SettingsWindow";
import { WidgetWindow } from "./views/widget/WidgetWindow";

const params = new URLSearchParams(window.location.search);

/**
 * Root view of a Berth window, chosen by the `view` URL parameter.
 * @returns The view for this window.
 */
export function App() {
  if (params.get("view") === "widget") {
    return <WidgetWindow id={Number(params.get("id"))} />;
  }
  if (params.get("view") === "bar") {
    return <BarWindow />;
  }
  if (params.get("view") === "menu") {
    return <MenuWindow id={Number(params.get("id"))} />;
  }
  if (params.get("view") === "settings") {
    const page = params.get("page");
    return <SettingsWindow page={isSettingsPage(page) ? page : "appearance"} />;
  }
  return <div />;
}
