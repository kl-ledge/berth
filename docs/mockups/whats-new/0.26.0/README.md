# Quoi de neuf 0.26.0 : « Démarrer » et l'icône Netflix

The scene of the « Quoi de neuf » video for Berth 0.26.0, two features: the Start menu's name in the top bar and Netflix's icon in the music widget (`docs/superpowers/specs/2026-12-29-start-name-netflix-design.md`).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 20 s. The bar and the tiles come from the approved mockup, `docs/mockups/berth-start-netflix.html`. Fictional data only.
- Timeline: title (0–2.8 s); the bar on an application, the Windows key, « Démarrer », the application again (2.8–11 s); the music widget without a cover, then with the icon (11–17.2 s); the end (17.2–20 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.26.0           # writes apps/berth/public/whats-new/0.26.0.webm
node tools/render/whats-new.cjs 0.26.0 frame=7   # one frame as a PNG, to look at a moment
```
