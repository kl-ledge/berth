# Quoi de neuf 0.28.0 : tes propres widgets

The scene of the « Quoi de neuf » video for Berth 0.28.0, two features: installing widgets made by others, and making one with two text files (`docs/superpowers/specs/2026-12-30-external-widgets-design.md`, `docs/external-widgets.md`).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 24 s. The settings page and the tiles come from the approved mockup, `docs/mockups/berth-external-widgets.html`; the countdown is the example of `examples/widgets/`. Fictional data only.
- Timeline: title (0–2.8 s); a `.zip` chosen in the settings, its widget in the list (2.8–9.4 s); the die thrown and the countdown at its large size (9.4–15.6 s); a word changed in `view.js`, the tile follows (15.6–21.4 s); the end (21.4–24 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.28.0              # writes apps/berth/public/whats-new/0.28.0.webm
node tools/render/whats-new.cjs 0.28.0 frame=14.6   # one frame as a PNG, to look at a moment
```
