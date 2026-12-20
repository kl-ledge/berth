# Quoi de neuf 0.20.0 : le dock te prévient

The scene of the « Quoi de neuf » video for Berth 0.20.0, one feature: attention in the dock and the pending UAC prompt (#137, ADR 0019).

- `scene.html`: one 1280×720 page; `render(t)` draws the frame at `t` seconds, `DURATION` is 32.8 s. The dock follows `apps/berth/src/views/dock/dock.css` and the mockup `docs/mockups/berth-dock-attention.html` (32 px icons, 12 px gap, the 10 px accent badge beating 1 → 1.35 → 1 in 1.1 s, the shield entry and its tip), drawn at 1.75×. Fictional apps (Notes, Terminal, W, Messagerie, a music app) and data only. The opened prompt is a plain card in Berth's style, not a copy of Windows' dialog.
- Timeline: title (0–3.2 s); a maximized Notes window, Messagerie flashes, the hidden dock comes back with the badge (3.2–9.3 s); a click brings Messagerie in front, the badge goes and the dock hides (9.3–11.6 s); `wsl --update` in a terminal asks for elevation while the person is in Notes, and the dock shows the shield entry with its tip (11.6–19 s); a click opens the prompt, « Oui », the entry leaves and the update ends (19–24.6 s); over a fullscreen film, only the pending prompt brings the dock back (24.6–29.4 s); « Rien à régler » (29.4–32.8 s).

Render (Node 22, `pnpm exec playwright install chromium` once, `ffmpeg` on the PATH):

```sh
pnpm --filter @berth/app build
node tools/render/whats-new.cjs 0.20.0            # writes apps/berth/public/whats-new/0.20.0.webm
node tools/render/whats-new.cjs 0.20.0 frame=18   # one frame as a PNG, to look at a moment
```

The script steps the scene frame by frame at 30 fps rather than recording it in real time, so no frame is dropped on a loaded machine, then encodes WebM VP9 (CRF 24, two passes, no audio) and fails above 3 MB.
