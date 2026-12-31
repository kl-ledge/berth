import type { ExternalWidget } from "@berth/widgets";
import { plainVersion } from "../../lib/plainName";

/**
 * Why a widget that was allowed asks again: it has another version, or an archive of the same one replaced it.
 * @param props - The `widget` that waits.
 * @returns The sentence.
 */
export function AskedAgain({ widget: { version, replaced } }: { widget: ExternalWidget }) {
  if (replaced) return "Ce widget a été remplacé. Autoriser à nouveau ?";
  const shown = plainVersion(version);
  return (
    <>
      Nouvelle version
      {shown !== null && (
        <>
          {" "}
          : <bdi>{shown}</bdi>
        </>
      )}
      . Autoriser à nouveau ?
    </>
  );
}
