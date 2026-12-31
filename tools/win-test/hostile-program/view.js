// The view of the hostile program: shows that data still comes, whatever its size.
export function render(tile, { data }) {
  tile.textContent = `data ${data.n ?? "none"}`;
}
