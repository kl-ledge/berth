# @berth/widgets

One folder per widget plus the registry (`src/registry.ts`). Adding a widget = a folder and one registry line (plus a Rust source if it has data). The contributor guide is `docs/widgets.md`; `pnpm new-widget <id> [--source]` creates the skeleton.

Widgets so far: `system` (CPU, GPU, memory and drives from the `system` source), `network` (link name and throughput from the `network` source), `clock` (dial, digits, date), `weather` (Open-Meteo forecast in four states: unset, loading, ready or stale, unavailable), `music` (the system media session: cover, title, artist, progress, transport buttons; « Aucune lecture en cours » with disabled buttons when nothing plays), `calendar` (today, the month, the month on a large grid), `aircraft` (the aircraft within the radius of the house from the `aircraft` source, nearest first, with their route; a radar in the large size; states unset, loading, ready, unavailable), and `lol` (League of Legends: rank, LP and latest games from the `lol` source, the queue chosen on the settings page; states unset and profile, client open or closed; champion icons through `useSourceImage`). Each folder holds a manifest, a component and its tests; the calendar's pure date maths (`monthGrid`, `isoWeek`) lives in `calendar/month.ts`, the weather pictograms in `weather/icons.tsx`; the music buttons in `music/controls.tsx` and its progress bar, which moves on locally between two snapshots while playing (one timer, only while playing), in `music/Progress.tsx`; `music/useArt.ts` fetches the cover once per `artId` and drops a late reply for an id no longer current.

Widgets never import `@tauri-apps`: what they may ask of the app (open the Widgets settings page, send a `MediaCommand` to the player, fetch a cover by its id) comes through `WidgetActionsContext`, provided by the window that hosts them. Their buttons are real `<button>`s, which the host window never turns into a tile drag.

Public interface (`src/index.ts`):

- `registry`, `manifestFor(kind)`: the list of widget manifests and the lookup by kind.
- `Tile`, `tileDimensions`, `CELL_W`, `CELL_H`, `GUTTER`: the card every widget is drawn on and the grid metrics.
- `WidgetManifest`, `WidgetProps`: the types a widget implements. `sample(now)` (each widget's `sample.ts`) gives the made-up data the gallery's preview shows; `samples.test.tsx` renders it at every size. `SAMPLE_COVER` is the cover of the music sample, which the preview's `mediaArt` answers.
- `WidgetActionsContext`, `WidgetActions`, `MediaCommand` (`"playPause" | "next" | "previous"`): the app actions a widget may call (no-op without a provider); `send(name, payload)` reaches the widget's own Rust source.
- `SkyIcon`, `SKY_LABEL`: the weather pictogram of a `Sky` and its French label.
- `isoWeek(date)`: the ISO 8601 week number of a local date, shared with the bar's clock panel.
- `Snapshot` and its parts (`TileView`, `SettingsView`, `WidgetKind`, `WidgetSize`, `WeatherView`, `Forecast`, `Day`, `Sky`, `Place`, `MediaState`, …) and `isSnapshot`: the TypeScript mirror of the Rust snapshot, checked down to each weather state and the media fields.

Test: `pnpm --filter @berth/widgets test`. Render a widget at each size it allows (a widget of `examples/widgets`, by its folder name, from 1×1 to 4×4) with `node tools/render/shot.cjs <outDir> [dark|light] [pct] [kind] [state]` (weather: `unset`, `loading`, `ready`, `stale` or `unavailable`; music: `playing`, `paused`, `noart`, `empty` or `long`; aircraft: `ready`, `empty`, `unset`, `loading` or `unavailable`) after `pnpm --filter @berth/app build`.
