# Quoi de neuf 0.25.0 : Sans fond

The scene of the « Quoi de neuf » video for Berth 0.25.0, one feature: the bar, the widgets and the dock without a background (`docs/superpowers/specs/2026-12-28-bare-surfaces-design.md`).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 26 s. One screen of 1536×864 logical px seen through a camera that zooms on the settings' « Sans fond » group. The markup, the styles and the night wallpaper come from the approved mockup, `docs/mockups/berth-sans-fond-reglages.html`; the bare rules from `apps/berth/src/styles/bare.css`. The desk is drawn twice, bare below and with its cards above, so a switch fades its cards out; the app changes at once. Durations and curves after `docs/mockups/motion-menus/Spec.dc.html`. Fictional data only.
- Timeline: title (0–2.8 s); the desktop with its cards, then the Berth menu (2.8–6.1 s); the settings, « Sans fond » (6.1–10.2 s); the three switches, one by one (10.2–15.6 s); the bare desktop (15.6–19.4 s); the control center, « Mode sombre » off: the menu turns light, the desktop does not (19.4–23.2 s); the name (23.2–26 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.25.0           # writes apps/berth/public/whats-new/0.25.0.webm
node tools/render/whats-new.cjs 0.25.0 frame=18  # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
