import type { ExternalWidget } from "@berth/widgets";
import { plainVersion } from "../../lib/plainName";

/**
 * Why a widget that was allowed asks again: each new version does.
 * @param props - `version`, the one that waits, as its author wrote it.
 * @returns The sentence.
 */
export function NewVersion({ version }: Pick<ExternalWidget, "version">) {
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
