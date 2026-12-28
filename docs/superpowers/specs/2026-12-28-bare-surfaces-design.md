# « Sans fond »: bare top bar, widgets and dock

Status: mockup approved by the owner on 2026-12-28 (« Magnifique je valide la maquette »). Reference: `docs/mockups/berth-sans-fond-reglages.html` (the first study, `berth-sans-fond.html`, is kept for history; its « Contour » style and « Texte » control are dropped).

## Intent

The « Transparence » slider goes from opaque to translucent, never to nothing. The owner wants a third look, « Sans fond »: content laid straight on the wallpaper, no card, no blur. They choose it separately for the top bar, the widgets and the dock.

## Behaviour

1. Réglages › Apparence keeps the « Transparence » slider as it is. Under it, a group « Sans fond », described « Posé directement sur le fond d'écran. Même apparence en clair et en sombre. », holds three switches: « Barre du haut », « Widgets », « Dock ». All off by default, also after an update.
2. A bare part has no fill, border, shadow or blur, whatever the slider. Switched off, it wears the slider's surface again. Changes apply at once.
3. A bare part looks the same in both themes: the dark theme's inks and accent (light text) with a thin dark shadow on text and icons. The bar and the widgets share the same shadow. The owner chose the light shadow knowing small text is harder to read on a light wallpaper.
4. Menus, panels, dock previews, the search, the gallery and Berth's windows are never bare: they keep the theme and the slider's surface.
5. The slider's caption says what it still drives: « 0 : opaque. 100 : translucide. S'applique à toutes les fenêtres de Berth. » with nothing bare, else « 0 : opaque. 100 : translucide. Règle <parts not bare>, les menus et les fenêtres de Berth. », parts in the order « la barre du haut », « les widgets », « le dock », joined by commas and a final « et ».
6. The settings' screen preview follows: bare bar and dock lose their fill and border, bare tiles become a 1 px dashed outline.
7. A bare widget shows a hairline on hover, so that its edges can be found for dragging. Cards inside a widget lose their fill and keep a hairline.

## Values (from the mockup)

- Tokens on a bare root, over the dark theme: `--at-ink2` ink at 88 %, `--at-line` 26 %, `--at-line2` 42 %, `--at-line3` 60 %, `--at-raise` 22 %, `--at-well` 14 %, each `color-mix(in srgb, var(--at-ink) N%, transparent)`.
- Text: `text-shadow: 0 0 1px rgba(0,0,0,.5), 0 1px 2px rgba(0,0,0,.35)`; none on accent-filled pills and buttons.
- Icons (svg): `drop-shadow(0 .5px 1px rgba(0,0,0,.45))`; none inside accent-filled controls. Tracks and gauges: `box-shadow: 0 0 1px rgba(0,0,0,.45)`.
- Dock icons: `drop-shadow(0 3px 5px rgba(0,0,0,.45))`; the open-app dot `0 0 0 1px rgba(0,0,0,.8)`. The name pill keeps its card.

## Approaches

- **Chosen: three booleans beside the slider; a bare part is "opaque" to Windows and its view drops the card.** An opaque window is already transparent around its card and wears no blur, so nothing new is asked of DWM. Each part is its own window, so its root simply wears `data-theme="dark"` and `data-bare`.
- A third `Surface` variant for every window: rejected, the choice is per part and popups are never bare.
- Extending the slider past 100: rejected, the owner wants a separate choice per part.

## Non-goals

No text colour choice, no measure of the wallpaper's brightness, no per-widget choice.
