import type { ExternalWidget } from "../../../../lib/snapshot";

/**
 * What stays while a widget waits for a new agreement.
 * @param widget - An installed widget.
 * @returns The sentence.
 */
export const keptLine = ({ keepsSecrets }: ExternalWidget): string =>
  keepsSecrets ? "Ses réglages, ses clés et ses comptes sont gardés." : "Ses réglages sont gardés.";
