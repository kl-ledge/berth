import type { WidgetManifest } from "../types";
import { Calendar } from "./Calendar";

/** The calendar widget: needs nothing from the snapshot. */
export const calendarManifest: WidgetManifest<null> = {
  kind: "calendar",
  name: "Calendrier",
  description: "Le jour seul, le mois, ou le mois en grand.",
  sizes: ["small", "wide", "large"],
  select: () => null,
  Component: Calendar,
};
