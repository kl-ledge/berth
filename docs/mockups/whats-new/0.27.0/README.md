# Quoi de neuf 0.27.0 : la fenêtre en grand depuis le dock

The scene of the « Quoi de neuf » video for Berth 0.27.0, two features: a window shown at full size from its dock preview, and previews from a single window (`docs/superpowers/specs/2026-12-30-dock-window-peek-design.md`).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 18.5 s. The dock, its panel and the windows' pictures come from the approved mockup, `docs/mockups/berth-dock-previews.html`. Fictional data only.
- Timeline: title (0–2.8 s); two previews hovered one after the other, then left (2.8–10.3 s); an application with one minimized window, shown then clicked (10.3–16 s); the end (16–18.5 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.27.0             # writes apps/berth/public/whats-new/0.27.0.webm
node tools/render/whats-new.cjs 0.27.0 frame=6.5   # one frame as a PNG, to look at a moment
```
