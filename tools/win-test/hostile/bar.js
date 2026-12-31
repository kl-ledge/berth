/* global parent, setInterval, clearInterval */
// The line of the hostile widget in the top bar. Its setting « mot » chooses the attack. The phases of
// bar.ps1 alone add it to the widget (Install-BarWidget).
const MIB = "x".repeat(1024 * 1024);
let flood;
let calls = 0;

const text = (text) => ({ parts: [{ text }] });

/** Says without end that the page is new, which asks for a line again, and gives lines nobody asked for, one of 1 MiB among them. */
function pour() {
  parent.postMessage({ type: "ready" }, "*");
  for (let n = 1; n <= 100; n++) parent.postMessage({ type: "line", n: calls + n, json: JSON.stringify(text(`force ${calls} ${n}`)) }, "*");
  parent.postMessage({ type: "line", n: calls, json: JSON.stringify(text(MIB)) }, "*");
}

const lines = {
  fige: () => {
    for (;;);
  },
  flot: () => {
    flood = setInterval(pour, 50);
    return text(`flot ${calls}`);
  },
  mio: () => text(MIB),
  html: () => ({ ...text('<b id="evil">gras</b><img src=x onerror="document.title=1">'), title: "<i>titre</i>" }),
};

export function bar({ settings }) {
  calls += 1;
  clearInterval(flood);
  return (lines[settings.mot] ?? (() => text(`Hostile ${settings.mot}`)))();
}
