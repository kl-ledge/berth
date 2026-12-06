// @vitest-environment jsdom
import { afterEach, expect, test } from "vitest";
import { suppressContextMenu } from "./contextMenu";

afterEach(() => {
  document.body.innerHTML = "";
});

/** Fires a context menu event on `target` and says whether the native menu was cancelled. */
function cancelled(target: Element): boolean {
  const event = new MouseEvent("contextmenu", { bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  return event.defaultPrevented;
}

test("text fields keep the native menu (cut, copy, paste); the rest loses it", () => {
  document.body.innerHTML = `
    <input id="text" type="text"><input id="search" type="search"><input id="bare">
    <textarea id="area"></textarea><div id="editable" contenteditable="true"><span id="inner">x</span></div>
    <input id="range" type="range"><button id="button">b</button><div id="plain">p</div>`;
  const stop = suppressContextMenu(document);
  const at = (id: string) => document.getElementById(id) as Element;
  for (const id of ["text", "search", "bare", "area", "editable", "inner"]) expect(cancelled(at(id)), id).toBe(false);
  for (const id of ["range", "button", "plain"]) expect(cancelled(at(id)), id).toBe(true);
  stop();
  expect(cancelled(at("plain"))).toBe(false);
});
