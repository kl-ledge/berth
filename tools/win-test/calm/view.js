/* global document, setInterval */
// A widget that behaves. Its colours tell a capture of the screen, without any debugger, that it
// lives (a square that beats twice a second) and answers (a square that changes at each click).

const square = (left, color, tag = "div") => {
  const el = document.createElement(tag);
  el.style.cssText = `position:absolute;left:${left}px;top:20px;width:40px;height:40px;border:0;padding:0;background:${color}`;
  return el;
};

const beat = square(20, "#00ff00");
const touch = square(80, "#ffff00", "button");
let on = false;
setInterval(() => {
  on = !on;
  beat.style.background = on ? "#0000ff" : "#00ff00";
}, 500);
let touched = false;
touch.onclick = () => {
  touched = !touched;
  touch.style.background = touched ? "#00ffff" : "#ffff00";
};

export function render(tile, { size }) {
  tile.dataset.size = size;
  tile.style.background = "#202020";
  if (!beat.isConnected) tile.append(beat, touch);
}
