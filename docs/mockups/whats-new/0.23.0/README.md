# Quoi de neuf 0.23.0 : tes missions OpenRig sur le bureau

The scene of the « Quoi de neuf » video for Berth 0.23.0, one feature: the OpenRig missions widget (`ledge-missions`), in the top bar and as a tile, after the validated mockup `docs/mockups/berth-missions-widget.dc.html` and the spec `docs/superpowers/specs/2026-12-23-missions-widget-design.md`.

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 27 s. One screen of 1536×864 logical px seen through a camera that zooms on the tile, then on the top bar. Durations and curves after `docs/mockups/motion-menus/Spec.dc.html` (bar menu 200 ms ease-pop, window 300 ms, widget arrival 420 ms with its halo). Ledge Desktop is drawn as a plain board, not its real UI. Fictional data only; the permission card shows only the tool (decision M6).
- Timeline: title (0–3.2 s); the desktop, then the large tile and its « À toi » cards (3.2–10.8 s); the top bar, its menu opened and an entry clicked (10.8–15.8 s); Ledge Desktop opening on that card (15.8–21.6 s); the three sizes on the desktop (21.8–27 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.23.0          # writes apps/berth/public/whats-new/0.23.0.webm
node tools/render/whats-new.cjs 0.23.0 frame=9  # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
