# Quoi de neuf 0.21.0 : à chaque écran ses applications

The scene of the « Quoi de neuf » video for Berth 0.21.0, one feature: each screen's apps in its own dock (#146, ADR 0020).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 30 s. Three screens side by side, each with its dock, after the mockup `docs/mockups/berth-dock-screens.html` and `apps/berth/src/views/dock/dock.css`, drawn at 1.2×. Fictional apps (Web, pinned; Code and Terminal, not pinned) and data only.
- Timeline: title (0–3.2 s); every dock shows the same apps, then « Celles de l'écran » is chosen and the secondary docks keep their own (3.2–10.8 s); the primary dock still shows everything (10.8–13.9 s); the terminal is dragged from screen 2 to screen 3 and its icon changes dock once most of the window is there (13.9–18.6 s); the pinned app stays on screen 2's dock, and a click there brings its window in front on screen 3 (18.6–25.8 s); how to turn it on (25.8–30 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.21.0            # writes apps/berth/public/whats-new/0.21.0.webm
node tools/render/whats-new.cjs 0.21.0 frame=12   # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
