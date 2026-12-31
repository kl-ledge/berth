import { normalize } from "../settings/parts";

/**
 * Whether a widget answers a search of the gallery: its name or its description contains the
 * query, whatever the case and the accents.
 * @param manifest - The widget's name and description.
 * @param query - What the user typed; the spaces around it are ignored, and an empty one finds every widget.
 * @returns Whether to list the widget.
 */
export function matches(manifest: { name: string; description: string }, query: string): boolean {
  const wanted = normalize(query.trim());
  return [manifest.name, manifest.description].some((text) => normalize(text).includes(wanted));
}
