/** One novelty of a release: a bold title and a line of text. */
export type Feature = { title: string; text: string };

/**
 * The notes of one release, as `apps/berth/public/whats-new/<version>.json` holds them.
 * `video` names a file of the same folder; `poster` is the second of it shown still when the video does not play by itself.
 */
export type Notes = { version: string; video?: string; poster: number; features: Feature[] };

/** What the `whats-new` window's URL says: the installed version, the versions to show (newest first) and the one whose video plays. */
export type WhatsNewParams = { installed: string; versions: string[]; video: string | null };

/**
 * Reads the `whats-new` window's URL (`installed`, `versions`, `video`), as Rust writes it.
 * @param params - The window's query.
 * @returns The parameters, or `null` when the installed version or every version is missing.
 */
export function parseWhatsNewParams(params: URLSearchParams): WhatsNewParams | null {
  const installed = params.get("installed");
  const versions = (params.get("versions") ?? "").split(",").filter((v) => v !== "");
  if (!installed || versions.length === 0) return null;
  return { installed, versions, video: params.get("video") || null };
}

const text = (value: unknown): value is string => typeof value === "string" && value !== "";

/**
 * Checks a notes file.
 * @param json - The parsed file.
 * @returns The notes, `poster` at 0 when absent; `null` when a field is missing, empty or of the wrong type, or there is no feature.
 */
export function parseNotes(json: unknown): Notes | null {
  if (typeof json !== "object" || json === null) return null;
  const { version, video, poster = 0, features } = json as Record<string, unknown>;
  if (!text(version) || (video !== undefined && !text(video))) return null;
  if (typeof poster !== "number" || !Number.isFinite(poster) || poster < 0) return null;
  if (!Array.isArray(features) || features.length === 0) return null;
  const list: Feature[] = [];
  for (const feature of features as unknown[]) {
    if (typeof feature !== "object" || feature === null) return null;
    const { title, text: body } = feature as Record<string, unknown>;
    if (!text(title) || !text(body)) return null;
    list.push({ title, text: body });
  }
  return video === undefined ? { version, poster, features: list } : { version, video, poster, features: list };
}

/**
 * Loads the notes of `version` from the app's own files (`/whats-new/<version>.json`).
 * @param version - A release, `x.y.z`.
 * @returns The notes, or `null` when the file is missing, unreadable or invalid (the cause is logged).
 */
export async function loadNotes(version: string): Promise<Notes | null> {
  try {
    const response = await fetch("/whats-new/" + version + ".json");
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const notes = parseNotes(await response.json());
    if (!notes) console.error(`whats-new: invalid notes for ${version}`);
    return notes;
  } catch (error) {
    console.error(`whats-new: no notes for ${version}`, error);
    return null;
  }
}
