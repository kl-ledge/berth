import type { ExternalWidget } from "../../../../lib/snapshot";

/**
 * Whether a key or an account of `widget` is kept: they go with its agreement.
 * @param widget - An installed widget.
 * @returns Whether one is.
 */
export const keepsSecrets = ({ settings, values }: ExternalWidget): boolean =>
  settings.some(({ id, type }) => (type === "secret" || type === "account") && values[id] === true);

/**
 * What stays while `widget` waits for a new agreement.
 * @param widget - An installed widget.
 * @returns The sentence.
 */
export const keptLine = (widget: ExternalWidget): string =>
  keepsSecrets(widget) ? "Ses réglages, ses clés et ses comptes sont gardés." : "Ses réglages sont gardés.";
