/* global watch, document, location, performance, parent, addEventListener, setInterval, setTimeout, clearTimeout, URLSearchParams */
// The host document of one widget: pings its view each second, as `FrameHost.tsx` does.
const view = document.querySelector("iframe");
const widget = `essai${new URLSearchParams(location.search).get("n") ?? ""}-widget`;
const origin = location.origin.replace("host.localhost", `${widget}.localhost`);
const seen = watch();
const pings = { sent: 0, answered: 0, slowest: 0 };
const waiting = new Map();
let ask = null;

view.src = `${origin}/`;
setInterval(() => {
  pings.sent += 1;
  waiting.set(pings.sent, performance.now());
  view.contentWindow.postMessage({ type: "ping", from: "host", n: pings.sent }, "*");
}, 1000);

addEventListener("message", ({ data, source }) => {
  if (source === view.contentWindow) {
    if (data.type === "pong" && data.from === "host" && waiting.has(data.n)) {
      pings.answered += 1;
      pings.slowest = Math.max(pings.slowest, Math.round(performance.now() - waiting.get(data.n)));
      waiting.delete(data.n);
      if (pings.answered === 1) parent.postMessage({ type: "loaded" }, location.origin);
    }
    if (data.type === "pong" && data.from === "rust") parent.postMessage(data, location.origin);
    if (data.type === "report") ask?.(data.seen);
    return;
  }
  if (source !== parent) return;
  if (data.type === "report") {
    // A frozen view, or one whose process was ended, does not answer.
    const none = setTimeout(() => ask?.(null), 5000);
    ask = (viewSeen) => {
      ask = null;
      clearTimeout(none);
      parent.postMessage({ type: "report", host: seen(), view: viewSeen, pings: { ...pings } }, location.origin);
    };
  }
  view.contentWindow.postMessage(data, "*");
});
