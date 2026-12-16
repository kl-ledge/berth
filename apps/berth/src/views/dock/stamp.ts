import type { ReportStamp } from "../../lib/ipc";

/** This document's session: a reloaded view draws another, which Rust always hears. */
const SESSION = crypto.randomUUID();
let counted = 0;

/**
 * Stamps this document's next message to Rust. Messages may reach Rust out of order, and
 * Rust keeps the one counted last. There is one count for the document, shared by the
 * shell's reports and the pointer's messages.
 * @returns The session and a count above every one given before.
 */
export function nextStamp(): ReportStamp {
  counted += 1;
  return { session: SESSION, seq: counted };
}
