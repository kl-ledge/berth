// The view of the hostile program: shows that data still comes, whatever its size, and asks its
// program, which never reads, for more than a pipe holds when the trial says so.
export function render(tile, { data, send }) {
  globalThis.askTooMuch = () => {
    for (let n = 0; n < 32; n++) send("more", "x".repeat(60_000)).catch(() => {});
  };
  tile.textContent = `data ${data.n ?? "none"}`;
}
