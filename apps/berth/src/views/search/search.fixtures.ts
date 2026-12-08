import type { Hit, Kind, Results } from "../../lib/ipc";

/**
 * A search result for the tests.
 * @param kind - Its kind.
 * @param title - Its text, also the end of its key.
 * @returns The hit, without subtitle or icon.
 */
export const hit = (kind: Kind, title: string): Hit => ({ key: `${kind}:${title}`, kind, title, subtitle: null, iconId: null });

/** Chrome, the best result of « ch ». */
export const CHROME = hit("app", "Google Chrome");

/** The answer to « ch » without files: Chrome on top, two more applications, a setting. */
export const withoutFiles = (queryId: number): Results => ({
  queryId,
  top: CHROME,
  groups: [
    { kind: "app", hits: [hit("app", "Chrome Remote Desktop"), hit("app", "Character Map")] },
    { kind: "setting", hits: [hit("setting", "Choix des applications")] },
  ],
});

/** The same answer once the files came: a file group between the settings and the web row. */
export const withFiles = (queryId: number): Results => {
  const base = withoutFiles(queryId);
  return {
    ...base,
    groups: [...base.groups, { kind: "file", hits: [hit("file", "chiffres.xlsx")] }, { kind: "web", hits: [hit("web", "ch")] }],
  };
};

/**
 * A promise and the function that settles it, for an answer the test hands out late.
 * @returns The promise, with `resolve` and `reject`.
 */
export function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((ok, fail) => {
    resolve = ok;
    reject = fail;
  });
  return { promise, resolve, reject };
}
