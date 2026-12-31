/** Most characters of a widget's name on one of Berth's lines. */
const MAX_NAME = 40;

/** An emoji, with the few joined to it (« 👩‍💻 »), or a flag: one character for who reads it. */
const EMOJI = String.raw`\p{RI}{2}|\p{Extended_Pictographic}[\uFE0F\p{Emoji_Modifier}]?(?:\u200D\p{Extended_Pictographic}[\uFE0F\p{Emoji_Modifier}]?){0,3}`;
/** What nobody sees or turns the direction, as `is_hidden` of the Rust side; the last one is the empty Braille pattern. */
const HIDDEN = String.raw`[\p{C}\p{Default_Ignorable_Code_Point}\u2800]`;
/** The quotes around a name in Berth's sentences, and those that look like them: they would end it before its end. */
const QUOTE = "[«»≪≫⟪⟫《》]";
/** Any other character, and four marks at most, as Burmese has: a higher pile would cover the lines around. */
const SEEN = String.raw`[^\p{M}](?:(?!${HIDDEN})\p{M}){0,4}`;

/** In this order; what none takes is a mark without its letter, and goes. */
const PIECES = new RegExp(`(?<emoji>${EMOJI})|(?<hidden>${HIDDEN})|(?<quote>${QUOTE})|(?<seen>${SEEN})`, "gu");

/**
 * What the author of an installed widget wrote, as Berth shows it among its own words: it must
 * neither look like them, hide them nor push them away. What is invisible or changes the direction
 * goes, a quote like Berth's or a new line leaves a space, and a long text is cut.
 * @param text - A text of widget.json.
 * @param max - The most characters to keep.
 * @returns The text to show, on one line; empty when nothing is left.
 */
export function plainText(text: string, max: number): string {
  const spaced = text.normalize("NFC").replace(/(?:[^\S\uFEFF]|\u0085)+/g, " ");
  const pieces: string[] = [];
  for (const { groups } of spaced.matchAll(PIECES)) {
    if (groups?.["hidden"] !== undefined) continue;
    const piece = groups?.["emoji"] ?? groups?.["seen"] ?? " ";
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
