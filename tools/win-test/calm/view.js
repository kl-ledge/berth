/* global document, setInterval */
// A widget that behaves. Its colours tell a capture of the screen, without any debugger, that it
// lives (a square that beats twice a second), answers (a square that changes at each click) and
// has its folder's files by relative addresses (the squares of images/, from its HTML and its CSS).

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
  if (beat.isConnected) return;
  tile.innerHTML = `<style>.mark { position: absolute; left: 200px; top: 20px; width: 40px; height: 40px; background: url("images/style.svg") }</style>
    <img src="images/html.svg" alt="" style="position:absolute;left:140px;top:20px;width:40px;height:40px"><i class="mark"></i>`;
  tile.append(beat, touch);
}
