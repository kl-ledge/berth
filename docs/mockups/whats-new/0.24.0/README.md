# Quoi de neuf 0.24.0 : Hold, ton gestionnaire de fichiers

The scene of the « Quoi de neuf » video for Berth 0.24.0, one feature: Hold as a file manager (#163), after the built views of the settings' Dock page, of the search and of Hold 0.7.0.

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 25.5 s. One screen of 1536×864 logical px seen through a camera that zooms on the settings, the search, then Hold's window. Durations and curves after `docs/mockups/motion-menus/Spec.dc.html`. Fictional data only.
- Timeline: title (0–3.2 s); the settings, Hold chosen and its program found (3.2–10 s); the dock's Files slot opens Hold (10–14.8 s); a file picked in the search, Ctrl Entrée (14.8–18.8 s); Hold's new tab, the cursor on the file (18.8–25.5 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.24.0             # writes apps/berth/public/whats-new/0.24.0.webm
node tools/render/whats-new.cjs 0.24.0 frame=21.5  # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
