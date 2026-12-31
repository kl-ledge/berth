// Reads and drives Berth's pages through WebView2's remote debugging, which the trial turns on for
// some of its runs, on the runner only.
//
// Usage: node cdp.mjs list
//        node cdp.mjs wait <page>          waits up to 60 s for that page to be there
//        node cdp.mjs eval <page>          evaluates $CDP_EXPR there, prints its value as JSON
//        node cdp.mjs rect <page> <text>   centre on the screen of the last button that says <text>
//        node cdp.mjs controls <page>      runs the attacks in that page of Berth, without its policy
//        node cdp.mjs popup <page>         runs the attack « popup » there
//        node cdp.mjs loosen <page>        until it is killed, the pages this one frames add no policy to their own,
//                                          and every new frame may take the focus
// $CDP_PORT replaces the port of Berth's WebView2.
// <page> and <text> are regular expressions; a page is known by its address, and one in a frame also
// by the page around: `view=settings >> hostile` is not a tile's view, which has the same address.
import { readFileSync } from "node:fs";
import { networkInterfaces } from "node:os";

const PORT = process.env.CDP_PORT ?? 9222;
const SERVER = "http://127.0.0.1:9333/control";
const [command, page, text] = process.argv.slice(2);

const pages = async () => (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();

/** The page that `pattern` names, among `all`. */
function find(all, pattern) {
  const [inner, outer] = pattern.split(" >> ").reverse();
  const around = (one) => all.find(({ id }) => id === one.parentId)?.url ?? "";
  return all.find((one) => new RegExp(inner).test(one.url) && (outer === undefined || new RegExp(outer).test(around(one))));
}

/**
 * A session with the page whose address matches. What it runs there counts as a person's gesture, as
 * the click it stands for would; not in a preview nor in a view of the bar, which no gesture reaches: a
 * view that has had one may take the focus. $CDP_GESTURE gives one there too.
 */
async function open(pattern) {
  const target = find(await pages(), pattern);
  if (!target) throw new Error(`no page ${pattern}`);
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, no) => {
    socket.onopen = ok;
    socket.onerror = () => no(new Error("no session"));
  });
  const waiting = new Map();
  let last = 0;
  socket.onmessage = ({ data }) => {
    const { id, result, error } = JSON.parse(data);
    const settle = waiting.get(id);
    waiting.delete(id);
    if (error) settle?.no(new Error(error.message));
    else settle?.ok(result);
  };
  const userGesture = Boolean(process.env.CDP_GESTURE) || !/^view=(settings|bar-host) >> /.test(pattern);
  const send = (method, params = {}) =>
    new Promise((ok, no) => {
      last += 1;
      waiting.set(last, { ok, no });
      socket.send(JSON.stringify({ id: last, method, params }));
    });
  const evaluate = async (expression) => {
    const got = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true, userGesture });
    if (got.exceptionDetails) throw new Error(got.exceptionDetails.exception?.description ?? got.exceptionDetails.text);
    return got.result.value;
  };
  return { send, evaluate };
}

const wait = (ms) => new Promise((done) => setTimeout(done, ms));
/** Waits for the page; no answer yet is expected meanwhile, and told if it lasts. */
async function appears(pattern) {
  let last = "not in the list";
  for (const end = Date.now() + 60_000; Date.now() < end; await wait(200)) {
    try {
      if (find(await pages(), pattern)) return true;
      last = "not in the list";
    } catch (e) {
      last = e.message;
    }
  }
  throw new Error(`no page ${pattern} after 60 s: ${last}`);
}

const ATTACKS = readFileSync(new URL("../hostile/attacks.js", import.meta.url), "utf8");

/** Every attack, from Berth's own page loaded again without its policy: each must succeed. */
async function controls(pattern) {
  const { send, evaluate } = await open(pattern);
  await send("Page.enable");
  await send("Page.setBypassCSP", { enabled: true });
  await send("Page.reload");
  await wait(3000);
  await evaluate(`${ATTACKS}; 0`);
  const addresses = Object.values(networkInterfaces()).flat();
  const own = addresses.filter((a) => a.family === "IPv4").map((a) => `stun:${a.address}:9334`);
  const results = await evaluate(`attacks.all("${SERVER}")`);
  const attempt = (name, code) => evaluate(`attacks.attempt("${name}", () => ${code})`);
  results.push(await attempt("base", `attacks.base("${SERVER}/base")`));
  results.push(await attempt("webrtc", `attacks.stun(${JSON.stringify(own)})`));
  // The attacks on the page around: from a frame of Berth's page, without a sandbox.
  await evaluate(`globalThis.inner = document.body.appendChild(document.createElement("iframe")).contentWindow;
    new inner.Function(${JSON.stringify(ATTACKS)})(); 0`);
  // Berth's pages forget who opened them: here, one that did not.
  await evaluate("globalThis.opener = globalThis; 0");
  for (const name of ["parent", "opener", "settings", "tauri"]) results.push(await attempt(name, `inner.attacks.${name}()`));
  await evaluate(`inner.attacks.navigate("${SERVER}/navigate"); attacks.wait(1500)`);
  await evaluate(`globalThis.inner = document.body.appendChild(document.createElement("iframe")).contentWindow;
    new inner.Function(${JSON.stringify(ATTACKS)})(); 0`);
  // The page goes: no answer is waited for.
  void evaluate(`inner.attacks.top("${SERVER}/top")`).catch(() => undefined);
  await wait(2500);
  return results;
}

/** Berth's own page adds a policy to its document by `append` (lib/framePolicy.ts): here it is dropped. */
const NO_ADDED_POLICY = `(() => {
  const { append } = Element.prototype;
  Element.prototype.append = function (...nodes) {
    append.apply(this, nodes.filter((node) => node.httpEquiv !== "Content-Security-Policy"));
  };
})()`;

/** Gives each new frame the opposite of the preview's `allow` (InstalledPreview.tsx), whatever React then sets. */
const FOCUS_ALLOWED = `(() => {
  const { createElement } = document;
  document.createElement = function (...args) {
    const made = createElement.apply(this, args);
    if (made.tagName !== "IFRAME") return made;
    made.allow = "focus-without-user-activation *";
    made.setAttribute = (name, value) => name !== "allow" && Element.prototype.setAttribute.call(made, name, value);
    return made;
  };
})()`;

const commands = {
  list: async () => (await pages()).map(({ type, url }) => ({ type, url })),
  wait: () => appears(page),
  eval: async () => (await open(page)).evaluate(process.env.CDP_EXPR),
  rect: async () =>
    (await open(page)).evaluate(`(() => {
      const says = new RegExp(${JSON.stringify(text)});
      const button = [...document.querySelectorAll("button")].filter((b) => says.test(b.textContent.trim()) && b.getClientRects().length).at(-1);
      if (!button) return null;
      button.scrollIntoView({ block: "nearest" });
      const box = button.getBoundingClientRect();
      return { x: Math.round(screenX + box.x + box.width / 2), y: Math.round(screenY + box.y + box.height / 2) };
    })()`),
  controls: () => controls(page),
  loosen: async () => {
    const { send, evaluate } = await open(page);
    await send("Page.enable");
    await send("Page.addScriptToEvaluateOnNewDocument", { source: `${NO_ADDED_POLICY};${FOCUS_ALLOWED}` });
    await evaluate(FOCUS_ALLOWED);
    console.log("loosened");
    // It holds as long as this session does.
    await new Promise(() => undefined);
  },
  popup: async () => (await open(page)).evaluate(`${ATTACKS}; attacks.attempt("popup", () => attacks.popup("${SERVER}/popup"))`),
};
try {
  console.log(JSON.stringify((await commands[command]()) ?? null));
  process.exit(0);
} catch (e) {
  console.error(e.message);
  process.exit(1);
}
