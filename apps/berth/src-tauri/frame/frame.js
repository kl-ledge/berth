/* global document, parent, addEventListener, console */
// Berth's side of the frame: draws the view when the tile asks, and hands the tile the
// presses, right clicks and pointer moves that stop at the frame's edge. The view shares this
// page and can forge these messages: the tile must not trust them.

const root = document.documentElement;
const tile = document.getElementById("tile");
const post = (message) => parent.postMessage(message, "*");

/** What the view asked its program for and waits to know, by number. */
const asked = new Map();
let count = 0;

/** The view's `send`: asks the program for `name`, through the tile. A payload that cannot be copied rejects. */
const send = (name, payload) =>
  new Promise((resolve, reject) => {
    count += 1;
    post({ type: "send", n: count, name, payload });
    asked.set(count, { resolve, reject });
  });

/** Settles what was asked under `n`. */
function settle({ n, result, error }) {
  const one = asked.get(n);
  asked.delete(n);
  if (error === undefined) one?.resolve(result);
  else one?.reject(new Error(error));
}

/**
 * Fades the page as `useRootFade` (lib/surface.ts) does the tile's, for the same sheets, in the
 * tile's theme. A message without `transparency` or `theme` is « Sans fond » as it was, always dark.
 */
function fade({ transparency, bare, theme = "dark" }) {
  root.dataset.theme = theme;
  root.toggleAttribute("data-bare", bare);
  if (transparency === undefined) root.style.removeProperty("--t");
  else root.style.setProperty("--t", String(transparency / 100));
  if (transparency > 0 && transparency < 100) root.dataset.fade = transparency > 50 ? "far" : "near";
  else delete root.dataset.fade;
}

/** Draws the view with the tile's last state; a view that throws or rejects has failed. */
async function draw({ size, cols, rows, width, height, now, settings, data, tokens, ...look }) {
  for (const [name, value] of Object.entries(tokens)) root.style.setProperty(name, value);
  fade(look);
  try {
    const { render } = await view;
    await render(tile, { size, cols, rows, width, height, now, settings, data, send });
  } catch (error) {
    console.error(error);
    post({ type: "failed" });
  }
}

/**
 * Asks the view for its line in the top bar, and hands it over as text: what cannot be written as
 * JSON could not be posted either. Nothing at all becomes `false`, which Berth refuses, since
 * `null` means « nothing to show ».
 */
async function line({ n, now, settings, data }) {
  try {
    const { bar } = await view;
    if (typeof bar !== "function") return post({ type: "bad", n, why: "noBar" });
    post({ type: "line", n, json: JSON.stringify(await bar({ now, settings, data })) ?? "false" });
  } catch (error) {
    console.error(error);
    post({ type: "bad", n, why: "threw" });
  }
}

addEventListener("message", (event) => {
  if (event.source !== parent) return;
  if (event.data.type === "ping") post({ type: "pong", n: event.data.n });
  if (event.data.type === "reply") settle(event.data);
  if (event.data.type === "render") void draw(event.data);
  if (event.data.type === "bar") void line(event.data);
});
const press = (event) => post({ type: "press", button: event.button });
addEventListener("mousedown", (event) => {
  if (event.button !== 2 && !event.target.closest?.("button")) press(event);
});
// The right click, on a button too and before the view's own listeners: none of them can take
// the tile's menu away by accident. The menu opens only if its press was announced.
addEventListener("mousedown", (event) => event.button === 2 && press(event), { capture: true });
addEventListener(
  "contextmenu",
  (event) => {
    event.preventDefault();
    post({ type: "menu" });
  },
  { capture: true },
);
root.addEventListener("pointerenter", () => post({ type: "hover", over: true }));
root.addEventListener("pointerleave", () => post({ type: "hover", over: false }));

// Imported here, not at the top, so that a view that does not load is reported.
const view = import("../view.js");
view.catch((error) => {
  console.error(error);
  post({ type: "failed" });
});
post({ type: "ready" });
