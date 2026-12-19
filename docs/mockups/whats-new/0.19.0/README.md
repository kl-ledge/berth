# Quoi de neuf 0.19.0 : le widget Ledge

The scene of the « Quoi de neuf » video for Berth 0.19.0, one feature: the Ledge widget (#131).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 30.5 s. Surfaces and values follow the built widget (`packages/widgets/src/ledge/Ledge.tsx`, `LedgeBar.tsx`): small, wide and large tiles, the bar item and its menu. Fictional data only (sessions Nova, Iris, Otto, Max, Lu on the project « Berth »). Nothing is answered from Berth; Ledge Desktop is only named, not shown.
- Timeline: title (0–3.2 s), the top bar with Nova's wait, then Iris's wait and the 300 ms coral flash (3.2–9.2 s), the bar menu (9.2–14 s), the large tile (14–19 s), « Ouvrir » opens Nova in Ledge Desktop (19–23.6 s), calm state « 2 au travail » (23.6–27.4 s), « Rien à régler » (27.4–30.5 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.19.0            # writes apps/berth/public/whats-new/0.19.0.webm
node tools/render/whats-new.cjs 0.19.0 frame=12   # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps rather than recording it in real time, so no frame is dropped on a loaded machine, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
