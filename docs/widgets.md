# Writing a Berth widget

A widget is a folder of TypeScript in `packages/widgets/src/<id>/` and one line in the registry. A widget that needs live data also has a small Rust source in `apps/berth/src-tauri/src/sources/`. You never touch `berth-core`, the snapshot, or the settings code.

This guide is about the widgets that ship with Berth: fork the repository or open a pull request, then rebuild.

## Built in or external?

- **Built in** (this guide) if it serves most people: everybody gets it with Berth, it can read the system or the network through a Rust source, and its code is reviewed.
- **External** otherwise: a folder of a few files that anyone installs into an already compiled Berth, without a pull request. See [external-widgets.md](external-widgets.md) (in French, written for the people who make them), [ADR 0022](adr/0022-external-widgets.md), and the examples in [`examples/widgets/`](../examples/widgets). Its data comes from a program of its own, which the person must allow; Berth keeps that program's keys and accounts in Windows' Credential Manager; there is no web call yet.

## Quick start

```sh
pnpm new-widget world-clock            # a widget with no data of its own
pnpm new-widget world-clock --source   # the same, plus a Rust source
```

The command refuses an invalid or taken id, creates `packages/widgets/src/world-clock/` (manifest, component, a render test for every declared size; with a source, a sample to fill in), and adds one line to `packages/widgets/src/registry.ts`. With `--source` it also creates `sources/world_clock.rs` and registers it in `sources/mod.rs`. Then fill in the French `name` and `description` in the manifest and build the component.

## Anatomy

```
packages/widgets/src/<id>/
  manifest.ts      the WidgetManifest
  <Name>.tsx       the component
  sample.ts        made-up data for the gallery's preview, when the widget has data
  <Name>.test.tsx  render tests
```

The manifest (`WidgetManifest<D>` in `src/types.ts`):

| Field | Meaning |
| --- | --- |
| `kind` | The id: `^[a-z][a-z0-9-]{1,31}$`. Saved in the user's settings, so never rename it. With a source, equal to the source's `kind()`. |
| `name`, `description` | French strings shown in the gallery. |
| `glyph` | The widget's icon: one SVG path in a 24 × 24 box, drawn stroked (1.8). |
| `source(snapshot)` | The line under the name in the tile menu: where the data comes from (« Heure de ce PC »). |
| `settingsPage` | Optional: `weather`, `aircraft`, `lol` or `mercedes`. The widget's page of Réglages, offered as « Réglages de {nom}… ». |
| `menu(snapshot)` | Optional. The widget's own menu entries (`action`, `toggle`, `choice`), each naming an existing intent. The app adds « Afficher dans la barre » after them. |
| `sizes` | A non-empty subset of `small`, `wide`, `large`. Berth offers only these sizes everywhere. |
| `select(snapshot)` | Picks the data your component renders from the snapshot. |
| `parse(raw)` | Optional. Validates the raw JSON of your entry of `snapshot.widgets`; returns `null` when it does not fit. |
| `sample(now)` | Required for Berth's own widgets (`src/samples.test.tsx`). Made-up data for the gallery's preview, as `select` would give it: it fills every size, names no real person, holds no address, and is the same for the same `now`, from which its times count back. The preview starts no source and sends no action. `() => null` for a widget without data. |
| `Component` | A React component taking `{ size, data, now }`. |
| `Bar` | Optional. A one-line view for the middle of the top bar (24 px high), taking `{ data, now }` from the same `select`. Only widgets with a `Bar` are offered on the « Barre du haut » settings page. Frame it with `BarItem` (`src/BarItem.tsx`) and cut long text with `BarText`. A source keeps running while its widget is in the bar, tile or not (`Core::wants`). |
| `barHidden(data)` | Optional. `true` when the bar view has nothing to show: the bar leaves the widget out, separator included (music without a media session). |
| `barHint` | Optional, required with `Bar`. One short line (40 characters at most) for the bar's widget menu and the bar editor, such as « Processeur et mémoire ». |
| `barMenu(data)` | Optional. Entries (`label`, `action`, optional `payload`, `disabled` and `glyph` (an SVG path, 24 × 24, stroked 2, drawn at the row's end)) shown first in the widget's top-bar menu; the `action` and its `payload` reach the source's `bar_action`. Mercedes offers its preheat there, Ledge the sessions that wait. |

Registration is one `entry(yourManifest),` line (plus its import) in `registry.ts`.

## Example 1: no data (the clock)

The clock needs nothing from Berth, so `select` returns `null`:

```ts
export const clockManifest: WidgetManifest<null> = {
  kind: "clock",
  name: "Horloge",
  description: "L’heure à aiguilles ; en large et en grand, l’heure en chiffres et la date.",
  sizes: ["small", "wide", "large"],
  select: () => null,
  sample: () => null,
  Component: Clock,
};
```

`Clock` draws a `<Tile size={size}>` and reads the time from the `now` prop, which Berth refreshes at every exact minute. Do not start a timer of your own for the time.

## Example 2: with a source (System)

System shows CPU, memory and the system drive. Three pieces:

1. **The source** (`sources/system.rs`) measures every 2 s, only while a System tile exists, and publishes plain JSON:

   ```rust
   impl Source for SystemSource {
       fn kind(&self) -> &'static str { "system" }
       fn run(self: Arc<Self>, publisher: Publisher) {
           loop {
               publisher.wait_wanted();            // sleeps until a tile of this kind exists
               while publisher.wanted() {
                   // ... measure ...
                   publisher.publish(serde_json::to_value(&data).unwrap());
                   std::thread::sleep(STEP);
               }
           }
       }
   }
   ```

   Register it with one `Arc::new(system::SystemSource),` line in `sources/mod.rs` (`pnpm new-widget --source` does it). A Rust test in `sources/mod.rs` checks that every source's `kind()` is a valid widget kind, is unique, and equals the `kind` of a `packages/widgets/src/*/manifest.ts`: a typo on either side fails `cargo test`.

2. **The parser** (`system/parse.ts`) checks the JSON's shape and returns typed data or `null`.

3. **The manifest** reads its own entry of `snapshot.widgets`, keyed by `kind`:

   ```ts
   select: (snapshot) => parseSystem(snapshot.widgets.system),
   parse: parseSystem,
   ```

   A malformed value makes `select` return `null` for that tile only. The component must then show an empty or loading state (System shows « … »).

### Source lifecycle

- `run` is called once at startup on its own OS thread, whether or not a tile exists. Blocking calls are fine.
- `publisher.wanted()` is true while at least one tile of your kind exists; `publisher.wait_wanted()` blocks until then. When the last tile goes, stop measuring.
- The last published value is kept when the last tile is removed, so a tile added later shows it at once. Data does not survive a restart of Berth.
- A panic ends your source only and is logged; the tile keeps the last value.

### Actions from the widget to its source

```tsx
const actions = useContext(WidgetActionsContext);
void actions.send("open", { id: 42 });
```

`send(name, payload?)` returns a promise that resolves with the JSON value `Source::action` returns (`null` when the action has no result, which is what the default context resolves too), and rejects with the source's message when the action fails (the view also logs it), so `await` it in a try/catch to show a failure. It reaches `Source::action(tile, name, payload)` for your kind, with the id of the tile that sent it. The default `action` refuses everything; implement it to handle yours. `Source::action` returns `Result<serde_json::Value, String>`: return `Ok(serde_json::Value::Null)` when there is nothing to answer. Payloads and answers are plain JSON.

To show an image the source holds (a game icon), do not fetch it yourself: `useSourceImage(id, retryKey?)` (`src/useSourceImage.ts`) calls the source's `image` action with `{ id }` when the id changes and returns the `data:` URL it answers, or `null` while it is fetched or when there is none (a failed `send` included). Each hook instance asks for itself. While the answer is `null`, a change of `retryKey` asks again, so an icon the source lacked shows once it has it; a URL already resolved is not asked again. The source implements `image` and returns a `data:` string; the `lol` tile uses it for champion icons.

A widget in the top bar has no tile, so `send` is refused there. Its entries in the bar menu (`barMenu`) go instead through `bar_widget_action`: choosing one closes the menu and sends `(kind, action, payload)` to `Source::bar_action` for your kind, with no tile id; a failure is logged.

## Size and grid contract

- A tile is `small` (1 x 1 cell, 142 x 150 px), `wide` (2 x 1) or `large` (2 x 2), at 100 % scale. Wrap your content in `<Tile size={size}>`: it sets the dimensions, radius and surface.
- Draw for exactly the sizes you declare. Berth never offers another, and renders the largest declared size that fits if a saved tile has one you do not declare.
- Placement is the core's job, not yours.

## Rules

- A tile fades with its transparency, down to no card at all, straight on the wallpaper (« Sans fond », ADR 0024), in both themes. Take every colour from the `--at-*` tokens, and give these elements their class, which `fade.css` and `bare.css` (`apps/berth/src/styles/`) read: `berth-inset` on a filled card inside the tile, `berth-track` on a gauge's track, `berth-filled` on a control filled with the accent, `berth-backdrop` on a picture under the whole tile.
- No network and no Tauri in the widgets package: nothing under `packages/widgets/src` imports `@tauri-apps/*` or calls `fetch`. Anything that talks to the system or the network lives in a Rust source.
- Time comes from `now`, not from `Date.now()` on a timer of your own.
- Every clickable element is a real `<button>`: Berth never turns those into a tile drag.
- User-visible strings are French; code, identifiers and comments are English.
- Data crossing to your component is JSON: a source publishes at most 64 KiB serialized per value (larger values are refused and logged), and at most one publication per second per source (the last value wins). Publish a display state, not a log.
- Configuration of your own: the part « Réglages » of the widget's page in the settings window (a component in `apps/berth/src/views/settings/pages/`, drawn by `Settings` in `widget/WidgetPage.tsx`; add the page id to `WIDGET_PAGES` and `PAGES` in `jump.ts`, and a searchable `configuration: true` entry to `parts.ts`, which the list does not show), backed by a field of `Settings` in `berth-core` (a schema version and a migration), a core intent, a command granted to the settings window only, and an accessor your source reads. Météo and Avions are the examples. A secret (an API key) stays out of the snapshot: publish only whether it is set.
- TSDoc on every export.

## Test and render

```sh
pnpm --filter @berth/widgets test
```

`src/registry.test.tsx` runs a contract check over every registered widget: valid unique id, valid `sizes`, and a render in every declared size with `data = select(fixture)`. The fixture has no widget data, so a widget with data must render its empty state without throwing. `src/samples.test.tsx` renders each widget's `sample` in every declared size: no empty or loading text, no action but `image`. Add your own tests for each state (loading, normal, error).

To see the real render, build the app and use `node tools/render/shot.cjs <outDir> [dark|light] [pct] [kind] [state]` (it needs Playwright, see `tools/render`). The script injects `snapshot.widgets` for the aircraft widget (states `ready`, `empty`, `unset`, `loading`, `unavailable`), the system widget (`ready`, `loading`) and the League widget (`profile`, `apex`, `unset`; fake data, champions as initials since `image` answers `null`), the Mercedes widget and the Ledge widget (`waiting`, `calm`, `long`, `one`, `crowd`, `resting`, `empty`, `offline`, `absent`; fake sessions from `tools/render/ledge.cjs`, "4 min" and "12 min" counted from the tools' fixed clock; `bar.cjs` draws it in the top bar and its menu); any other widget with data is rendered in its empty state. Add your own states the same way.

Before opening a PR run `tools/check.sh` (it needs a Windows machine for the Rust part), or at least `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .` and `pnpm -r test`.

## Propose it

One widget per pull request. In the description, say what you ran and what you could not run (Windows tests, the full gate), and attach a render of each size.
