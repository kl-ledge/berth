# Quoi de neuf 0.22.0 : les réglages, une fenêtre comme les autres

The scene of the « Quoi de neuf » video for Berth 0.22.0, one feature: the settings window can be resized, maximized and placed like any window (#149, ADR 0011).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 29 s. One screen of 1536×864 logical px drawn at 0.683×, with the settings window after `apps/berth/src/views/settings`, including its narrow layout under 940 px. Fictional data only.
- Timeline: title (0–3.2 s); the window at its size, then resized by a corner (3.2–10.4 s); maximized and restored with its button, the dock hiding and coming back (10.4–15.2 s); dragged to the left edge, with the preview frame (15.2–19.7 s); Ctrl Alt →, U and ↑ (19.7–25 s); closed and reopened at the same place (25–29 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.22.0            # writes apps/berth/public/whats-new/0.22.0.webm
node tools/render/whats-new.cjs 0.22.0 frame=8.6  # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
