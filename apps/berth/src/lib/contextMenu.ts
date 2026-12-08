/** Input types whose native menu holds Cut, Copy and Paste. */
const TEXT_INPUTS = new Set(["", "text", "search", "email", "url", "tel", "password", "number"]);

/** Whether `target` is a text field, or inside an editable element. */
function isEditable(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (target instanceof HTMLInputElement) return TEXT_INPUTS.has(target.getAttribute("type")?.toLowerCase() ?? "");
  return target.closest('textarea, [contenteditable]:not([contenteditable="false"])') !== null;
}

/**
 * Suppresses the webview's own context menu (Reload, Inspect…), except on text
 * fields, which keep Cut, Copy and Paste.
 * @param root - Where to listen, usually `document`.
 * @returns A function that lets the native menu through again.
 */
export function suppressContextMenu(root: Document): () => void {
  const onContextMenu = (event: Event) => {
    if (!isEditable(event.target)) event.preventDefault();
  };
  root.addEventListener("contextmenu", onContextMenu);
  return () => root.removeEventListener("contextmenu", onContextMenu);
}
