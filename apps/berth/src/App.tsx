import { BarHost } from "./views/barHost/BarHost";
import { BarWindow } from "./views/bar/BarWindow";
import { DockWindow } from "./views/dock/DockWindow";
import { GalleryWindow } from "./views/gallery/GalleryWindow";
import { GripWindow } from "./views/grip/GripWindow";
import { MenuWindow } from "./views/menu/MenuWindow";
import { openingFromParams } from "./views/panel/opening";
import { PanelWindow } from "./views/panel/PanelWindow";
import { targetFromParams } from "./views/menu/target";
import { SizePillWindow } from "./views/pill/SizePillWindow";
import { PreviewWindow } from "./views/preview/PreviewWindow";
import { SearchWindow } from "./views/search/SearchWindow";
import { PreviewHost } from "./views/host/PreviewHost";
import { isSettingsPage } from "./views/settings/jump";
import { SettingsWindow } from "./views/settings/SettingsWindow";
import { StatusTipWindow } from "./views/statusTip/StatusTipWindow";
import { bornFromParams, WidgetWindow } from "./views/widget/WidgetWindow";
import { parseWhatsNewParams } from "./views/whatsNew/notes";
import { WhatsNewWindow } from "./views/whatsNew/WhatsNewWindow";

const params = new URLSearchParams(window.location.search);

/**
 * Root view of a Berth window, chosen by the `view` URL parameter.
 * @returns The view for this window.
 */
export function App() {
  if (params.get("view") === "widget") {
    return <WidgetWindow id={Number(params.get("id"))} born={bornFromParams(params)} />;
  }
  if (params.get("view") === "bar") {
    return <BarWindow />;
  }
  if (params.get("view") === "bar-host") {
    return <BarHost />;
  }
  if (params.get("view") === "dock") {
    return <DockWindow />;
  }
  if (params.get("view") === "menu") {
    const target = targetFromParams(params);
    return target ? <MenuWindow target={target} /> : <div />;
  }
  if (params.get("view") === "panel") {
    const opening = openingFromParams(params);
    return opening ? <PanelWindow opening={opening} /> : <div />;
  }
  if (params.get("view") === "gallery") {
    return <GalleryWindow count={Number(params.get("count")) || 0} />;
  }
  if (params.get("view") === "pill") {
    return <SizePillWindow id={Number(params.get("id"))} count={Number(params.get("count")) || 0} />;
  }
  if (params.get("view") === "grip") {
    return <GripWindow id={Number(params.get("id"))} count={Number(params.get("count")) || 0} />;
  }
  if (params.get("view") === "preview") {
    return <PreviewWindow />;
  }
  if (params.get("view") === "status-tip") {
    return <StatusTipWindow />;
  }
  if (params.get("view") === "settings") {
    const page = params.get("page");
    return <SettingsWindow page={isSettingsPage(page) ? page : "appearance"} />;
  }
  // Not a window: the page that frames an installed widget's view, for a preview or for the bar.
  if (params.get("view") === "preview-host") {
    return <PreviewHost />;
  }
  if (params.get("view") === "search") {
    return <SearchWindow />;
  }
  if (params.get("view") === "whats-new") {
    const whatsNew = parseWhatsNewParams(params);
    return whatsNew ? <WhatsNewWindow {...whatsNew} /> : <div />;
  }
  return <div />;
}
