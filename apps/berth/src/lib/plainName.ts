/** Most characters of a widget's name in one of Berth's sentences. */
const MAX_NAME = 40;
/** The marks a name keeps. No « », nor quotes that look like them: they would end the name before its end. */
const MARKS = "/.-_ ,;:?!'’()[]{}&+=@#%$~·–°";
/** Letters for Unicode that have no shape, as `is_seen` lists them (crates/berth-core/src/external/program.rs). */
const BLANK = "\u115F\u1160\u3164\uFFA0\u17B4\u17B5";

const isSeen = (c: string) => MARKS.includes(c) || (/[\p{Alphabetic}\p{N}]/u.test(c) && !BLANK.includes(c));

/**
 * An installed widget's name as Berth writes it in its own sentences: its author chose it, and it
 * must neither look like Berth's words, hide them nor push them away. The invisible characters, those
 * that change the direction, the line breaks and the « » go; a long name is cut.
 * @param name - The name in widget.json.
 * @returns The name to show.
 */
export function plainName(name: string): string {
  const seen = [...name.normalize("NFC").replace(/\s+/g, " ")].filter(isSeen).join("");
  const chars = [...seen.replace(/ +/g, " ").trim()];
  if (chars.length === 0) return "sans nom";
  return chars.length > MAX_NAME ? `${chars.slice(0, MAX_NAME).join("").trimEnd()}…` : chars.join("");
}
