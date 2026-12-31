/* global watch, parent, addEventListener */
// The widget's view: sandboxed, in a process of its own.
const seen = watch();
addEventListener("message", ({ data, source }) => {
  if (source !== parent) return;
  if (data.type === "ping") parent.postMessage({ type: "pong", from: data.from, n: data.n }, "*");
  if (data.type === "report") parent.postMessage({ type: "report", seen: seen() }, "*");
  if (data.type === "freeze") for (;;);
});
