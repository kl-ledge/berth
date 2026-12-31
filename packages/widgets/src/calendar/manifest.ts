import type { WidgetManifest } from "../types";
import { Calendar } from "./Calendar";

/** The calendar widget: needs nothing from the snapshot. */
export const calendarManifest: WidgetManifest<null> = {
  kind: "calendar",
  name: "Calendrier",
  description: "Le jour seul, le mois, ou le mois en grand.",
  sizes: ["small", "wide", "large"],
  glyph: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
  source: () => "Date de ce PC",
  select: () => null,
  sample: () => null,
  Component: Calendar,
};
