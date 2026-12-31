/** Most characters of a widget's name on one of Berth's lines. */
const MAX_NAME = 40;

/** An emoji, with the few joined to it (« 👩‍💻 »): one character for who reads it. */
const EMOJI = String.raw`\p{Extended_Pictographic}[\uFE0F\p{Emoji_Modifier}]?(?:\u200D\p{Extended_Pictographic}[\uFE0F\p{Emoji_Modifier}]?){0,3}`;
/** A letter or a digit that has a shape, and two marks at most: a pile of them would cover the lines around. */
const LETTER = String.raw`(?!\p{Default_Ignorable_Code_Point})[\p{L}\p{N}](?:(?!\p{Default_Ignorable_Code_Point})\p{M}){0,2}`;
/** The signs kept. No « », nor quotes that look like them: they would end the name before its end. */
const SIGN = String.raw`[\/.\-_ ,;:?!'’()[\]{}&+=@#%$€~·・–—°…]`;
/** What nobody sees, or a mark without its letter: it goes and leaves nothing. */
const UNSEEN = String.raw`[\p{C}\p{Default_Ignorable_Code_Point}\p{M}]`;

const PIECES = new RegExp(`(?<kept>${EMOJI}|${LETTER}|${SIGN})|(?<unseen>${UNSEEN})|.`, "gsu");

/**
 * What the author of an installed widget wrote, as Berth shows it among its own words: it must
 * neither look like them, hide them nor push them away. What is invisible or changes the direction
 * goes, any other sign that is not kept leaves a space, and a long text is cut.
 * @param text - A text of widget.json.
 * @param max - The most characters to keep.
 * @returns The text to show, on one line; empty when nothing is left.
 */
export function plainText(text: string, max: number): string {
  const spaced = text.normalize("NFC").replace(/[^\S\uFEFF]+/g, " ");
  const pieces: string[] = [];
  for (const { groups } of spaced.matchAll(PIECES)) {
    if (groups?.["unseen"] !== undefined) continue;
    const piece = groups?.["kept"] ?? " ";
    // One space at a time, and none at the start.
    if (piece !== " " || (pieces.length > 0 && pieces.at(-1) !== " ")) pieces.push(piece);
  }
  if (pieces.at(-1) === " ") pieces.pop();
  return pieces.length > max ? `${pieces.slice(0, max).join("").trimEnd()}…` : pieces.join("");
}

/**
 * An installed widget's name as Berth shows it (see {@link plainText}).
 * @param name - The name in widget.json.
 * @returns The name to show, never empty.
 */
export function plainName(name: string): string {
  return plainText(name, MAX_NAME) || "sans nom";
}

/**
 * An installed widget's version as Berth shows it (see {@link plainText}).
 * @param version - The version in widget.json, if any.
 * @returns The version to show, or `null` when there is none.
 */
export function plainVersion(version: string | null): string | null {
  return (version !== null && plainText(version, 20)) || null;
}
