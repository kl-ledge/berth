# Quoi de neuf 0.17.0 : le widget Mercedes

The scene of the « Quoi de neuf » video for Berth 0.17.0, one feature: the Mercedes widget (#119).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 25.5 s. Surfaces and values come from the validated mockup [`../../berth-mercedes.html`](../../berth-mercedes.html). Fictional data only (EQA 250+, no account).
- Timeline: title (0–3.2 s), charging, 72 → 79 % (3.2–10.8 s), charge done in green (10.8–14.8 s), preheat from the top bar's menu (14.8–22 s), « Réglages › Widgets › Mercedes » (22–25.5 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.17.0            # writes apps/berth/public/whats-new/0.17.0.webm
node tools/render/whats-new.cjs 0.17.0 frame=18   # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps rather than recording it in real time, so no frame is dropped on a loaded machine, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
