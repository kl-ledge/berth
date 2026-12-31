/**
 * Narrows what this page may frame to `source`. The page's own policy allows any `http:` frame,
 * since it is written before any widget is installed: without this, a view could take its frame to
 * a site and give it what it knows. A policy can only be added to, so a page that asked for two
 * sources would frame neither. Call it before the first frame exists.
 * @param source - A CSP source: a widget's address, or `'self'`.
 */
export function allowFrames(source: string): void {
  const content = `frame-src ${source}`;
  const policies = document.head.querySelectorAll<HTMLMetaElement>('meta[http-equiv="Content-Security-Policy"]');
  if ([...policies].some((meta) => meta.content === content)) return;
  const meta = document.createElement("meta");
  meta.httpEquiv = "Content-Security-Policy";
  meta.content = content;
  document.head.append(meta);
}
