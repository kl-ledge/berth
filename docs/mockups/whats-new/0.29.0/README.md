# Quoi de neuf 0.29.0 : tes widgets, à ta façon

The scene of the « Quoi de neuf » video for Berth 0.29.0, five features: resizing a tile by its corner, a settings page per widget, the transparency of each part with the new gallery, widgets that run a program (`docs/external-widgets.md`), and installed widgets in the top bar.

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 41 s. The settings, the gallery, the question and the bar are drawn after the built views, as `tools/render/settings.cjs` and `bar.cjs` render them; the two widgets are those of `examples/widgets/`. Fictional data only.
- Timeline: title (0–2.8 s); a corner pulled from 1×1 to 3×2 (2.8–9.4 s); the page of a widget and its preview (9.4–15.6 s); the widgets down to « Sans fond » while the bar stays (15.6–20.4 s); the gallery (20.4–24.6 s); the agreement asked, then the disks measured (24.6–31.4 s); the disks in the top bar and their menu (31.4–38.4 s); the end (38.4–41 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.29.0              # writes apps/berth/public/whats-new/0.29.0.webm
node tools/render/whats-new.cjs 0.29.0 frame=6.6    # one frame as a PNG, to look at a moment
```
