/* global watch, document, location, performance, addEventListener, fetch, URLSearchParams */
// The page of the hidden window. Rust calls `trial` and reads what is posted to `/note`.
const host = document.querySelector("iframe");
const seen = watch();
const rust = { received: 0, answered: 0, latest: 0, slowest: 0 };
const waiting = new Map();
let label = "";

// The other widgets only weigh: the first alone is asked for what it saw.
const views = Number(new URLSearchParams(location.search).get("views") ?? 1);
const others = Array.from({ length: views - 1 }, (_, i) => {
  const other = document.createElement("iframe");
  other.src = `/host?n=${i + 2}`;
  return document.body.appendChild(other);
});
const running = new Set();

const note = (what, value) => fetch("/note", { method: "POST", body: JSON.stringify({ what, ...value }) });

addEventListener("message", ({ data, source }) => {
  if (data.type === "loaded" && [host, ...others].some((frame) => frame.contentWindow === source)) {
    running.add(source);
    if (running.size === views) note("loaded", { page: document.visibilityState, views });
  }
  if (source !== host.contentWindow) return;
  if (data.type === "pong" && waiting.has(data.n)) {
    rust.answered += 1;
    rust.slowest = Math.max(rust.slowest, Math.round(performance.now() - waiting.get(data.n)));
    waiting.delete(data.n);
  }
  if (data.type === "report") note(label, { page: seen(), host: data.host, view: data.view, pings: data.pings, rust });
});

globalThis.trial = {
  report(name) {
    label = name;
    host.contentWindow.postMessage({ type: "report" }, location.origin);
  },
  freeze: () => host.contentWindow.postMessage({ type: "freeze" }, location.origin),
  /** A ping that Rust sent at `at`, in ms since 1970. */
  ping(n, at) {
    rust.received += 1;
    rust.latest = Math.max(rust.latest, Date.now() - at);
    waiting.set(n, performance.now());
    host.contentWindow.postMessage({ type: "ping", from: "rust", n }, location.origin);
  },
};
