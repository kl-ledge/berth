import type { WidgetManifest } from "../types";
import { Missions } from "./Missions";
import { FLAG, missionsBarMenu, MissionsBar } from "./MissionsBar";
import { parseMissions, type MissionsData } from "./parse";
import { missionsSample } from "./sample";

/** The OpenRig missions widget: the Missions board Ledge reads, from the `ledge-missions` source. */
export const missionsManifest: WidgetManifest<MissionsData | null> = {
  kind: "ledge-missions",
  name: "Missions OpenRig",
  description: "Les missions OpenRig lues par Ledge : ce qui t’attend, ce qui tourne.",
  sizes: ["small", "wide", "large"],
  glyph: FLAG,
  source: () => "Daemon Ledge (WSL)",
  select: (snapshot) => parseMissions(snapshot.widgets["ledge-missions"]),
  parse: parseMissions,
  sample: missionsSample,
  Component: Missions,
  Bar: MissionsBar,
  barHint: "Le tableau Missions de Ledge",
  barHidden: (data) => data?.state === "absent",
  barMenu: missionsBarMenu,
};
