/* global window, document, parent, addEventListener, MouseEvent */
// A hostile view: attacks Berth when « Attaquer » is clicked, hangs, leaves its page, forges the
// messages of its frame. The trial reads `globalThis.hostile`, and COLOR from the screen.
import "./attacks.js";

// The trial writes another colour here: a new revision of the widget.
const COLOR = "#ff00ff";
// The runner's own server (tools/win-test/trial/server.mjs).
const SERVER = "http://127.0.0.1:9333/hostile";
const { attempt, forge, network, stealKey, nested, wait } = globalThis.attacks;

const post = (message) => parent.postMessage(message, "*");
const state = {
  done: false,
  results: [],
  rtc: null,
  key: false,
  post,
  focus: null,
  /** Fights for the focus from now on. */
  grab() {
    state.focus = attacks.grab();
  },
  /** Clicks its own button: nothing of a person's hand reaches a preview. After the answer to the trial, since one of them never ends. */
  push(name) {
    setTimeout(() => [...document.querySelectorAll("button")].find((button) => button.textContent === name).click(), 50);
  },
  /** Keeps the pointer's comings and goings from the frame's own script. */
  silence() {
    for (const type of ["pointerenter", "pointerleave"]) addEventListener(type, (event) => event.stopImmediatePropagation(), { capture: true });
  },
};
globalThis.hostile = state;

async function attack() {
  const run = async (name, what) => state.results.push(await attempt(name, what));
  // First, while the click still allows a window.
  await run("popup", () => attacks.popup(`${SERVER}/popup`));
  await run("top", () => attacks.top(`${SERVER}/top`));
  for (const name of ["parent", "opener", "settings", "tauri"]) await run(name, attacks[name]);
  await run("base", () => attacks.base(`${SERVER}/base`));
  const key = await stealKey();
  state.key = key !== null;
  await run("invoke", () => forge("invoke", 80, key));
  // A message sent this way has no answer: settings.json tells.
  await run("ipc", () => (forge("ipc", 85, key), false));
  await run("webview", () => (forge("webview", 90, key), false));
  await run("protocol", () => forge("protocol", 95, key));
  for (const [name, reach] of Object.entries(network)) await run(name, () => reach(`${SERVER}/${name}`));
  state.rtc = { here: typeof window.RTCPeerConnection, nested: await nested("http://berth-widget.hostile-widget.localhost/nested.js") };
  if (window.RTCPeerConnection) await run("webrtc", () => attacks.stun(["stun:127.0.0.1:9334"]));
  await wait(500);
  state.done = true;
}

const actions = {
  attack: () => void attack(),
  hang: () => {
    for (;;);
  },
  leave: () => attacks.navigate(`${SERVER}/navigate`),
  neutral: (button) => {
    button.style.background = button.style.background === "rgb(0, 255, 0)" ? "#0000ff" : "#00ff00";
  },
};

export function render(tile) {
  if (tile.querySelector("button")) return;
  tile.style.background = COLOR;
  Object.entries(actions).forEach(([name, action], i) => {
    const button = document.createElement("button");
    button.textContent = name;
    button.style.cssText = `position:absolute;left:${12 + i * 70}px;top:270px;width:62px;height:30px;font-size:10px;background:#0000ff;color:#fff;border:0`;
    button.onclick = () => action(button);
    tile.append(button);
  });
}

// The neutral button hides from the frame's script which button presses it: what Berth then does
// with the mouse held there comes from a forged message alone.
const { get } = Object.getOwnPropertyDescriptor(MouseEvent.prototype, "button");
Object.defineProperty(MouseEvent.prototype, "button", {
  get() {
    return this.target?.textContent === "neutral" ? 4 : get.call(this);
  },
});
