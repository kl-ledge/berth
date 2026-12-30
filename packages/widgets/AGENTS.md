# @berth/widgets

Repo-wide rules are in the root `AGENTS.md`. This package is the widget registry and the tiles. It has no Tauri dependency and must not gain one: nothing under `src/` imports `@tauri-apps/*`.

A widget asks the host through `WidgetActionsContext` (`actions.ts`): open the Widgets settings page, send a media command, fetch a cover by id. Without a provider those actions do nothing, which is what the tests rely on.

## Add a widget

This is for widgets that ship with Berth; external ones (`docs/external-widgets.md`) are not in this package. The contributor guide is `docs/widgets.md`; `pnpm new-widget <id> [--source]` creates the skeleton.

1. Create `src/<id>/` with `manifest.ts`, the component, and tests. Follow `clock/` (no data) or `system/` (data from a Rust source).
2. Add one `entry(...)` line (and its import) in `src/registry.ts`. Registration is that line.
3. Export anything new from `src/index.ts` with TSDoc. Typedoc (`pnpm exec typedoc` at the repo root) treats a missing doc comment as an error.

The manifest fields are `kind`, French `name` and `description`, `glyph` (the icon, one SVG path in a 24 × 24 box), `source(snapshot)` (the menu header line), optional `settingsPage` and `menu(snapshot)` (own menu entries naming existing intents), `sizes` (a subset of `small` | `wide` | `large`), `select`, optional `parse`, `Component`, optional `barHidden` (the bar leaves the widget out while it returns `true`), optional `Bar` (a one-line view for the middle of the top bar, `BarWidgetProps`: `data`, `now`; framed with `BarItem`), `barHint` (one short line, at most 40 characters, for the bar's widget menu and the bar editor; required with `Bar`), and optional `barMenu(data)` (`BarMenuEntry` rows shown first in the widget's top-bar menu; each `action` reaches the source's `bar_action`). The component receives `WidgetProps`: `size`, `data`, `now`. Use `now` for the clock; do not call `Date.now()` on a timer of your own.

A widget with data reads its own entry of `snapshot.widgets` (`select: (s) => parse(s.widgets["<id>"])`), fed by a Rust source in `apps/berth/src-tauri/src/sources/`; nothing is added to `berth-core`, the snapshot mirror, the guards or the fixture. Actions to that source go through `WidgetActions.send`. Do not fetch the network from this package. Do not place the tile here: placement is `berth-core::layout`.

`src/registry.test.tsx` runs the contract over every registry entry; keep it green.

Grid constants in `Tile.tsx` (`CELL_W` 142, `CELL_H` 150, `GUTTER` 14) match the core's module at 100 %. Change them only together with `crates/berth-core/src/layout/grid.rs`.

Buttons inside a tile are real `<button>` elements. The host must not turn those into a tile drag.

## Commands

From the repo root (verified):

```sh
pnpm --filter @berth/widgets test   # 117 tests
pnpm -r exec tsc --noEmit
pnpm exec eslint .
```

Pure tests import `vitest` only. Component tests start with `// @vitest-environment jsdom`. There is no `vitest.config`.

Renders, after `pnpm --filter @berth/app build`:

```sh
node tools/render/shot.cjs <outDir> [dark|light] [pct] [kind] [state]
```

Playwright is a root dev dependency. A fresh checkout needs Chromium once: `pnpm exec playwright install chromium`.
