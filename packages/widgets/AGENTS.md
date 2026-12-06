# @berth/widgets

Repo-wide rules are in the root `AGENTS.md`. This package is the widget registry and the tiles. It has no Tauri dependency and must not gain one: nothing under `src/` imports `@tauri-apps/*`.

A widget asks the host through `WidgetActionsContext` (`actions.ts`): open the Widgets settings page, send a media command, fetch a cover by id. Without a provider those actions do nothing, which is what the tests rely on.

## Add a widget

1. Create `src/<id>/` with `manifest.ts`, the component, and tests. Follow `clock/` (no data) or `weather/` (a slice of the snapshot).
2. Add one `entry(...)` line in `src/registry.ts`. Registration is that line.
3. Export anything new from `src/index.ts` with TSDoc. Typedoc (`pnpm exec typedoc` at the repo root) treats a missing doc comment as an error.

The manifest fields are `kind`, French `name` and `description`, `sizes` (a subset of `small` | `wide` | `large`), `select`, and `Component`. The component receives `WidgetProps`: `size`, `data`, `now`. Use `now` for the clock; do not call `Date.now()` on a timer of your own.

If the widget needs data the snapshot does not carry yet, add that field in `berth-core` and mirror it in `src/snapshot.ts` (same camelCase JSON as `crates/berth-core/tests/fixtures/snapshot.json`). Do not fetch the network from this package. Do not place the tile here: placement is `berth-core::layout`.

Grid constants in `Tile.tsx` (`CELL_W` 142, `CELL_H` 150, `GUTTER` 14) match the core's module at 100 %. Change them only together with `crates/berth-core/src/layout/grid.rs`.

Buttons inside a tile are real `<button>` elements. The host must not turn those into a tile drag.

## Commands

From the repo root (verified):

```sh
pnpm --filter @berth/widgets test   # 46 tests
pnpm -r exec tsc --noEmit
pnpm exec eslint .
```

Pure tests import `vitest` only. Component tests start with `// @vitest-environment jsdom`. There is no `vitest.config`.

Renders, after `pnpm --filter @berth/app build`:

```sh
node tools/render/shot.cjs <outDir> [dark|light] [pct] [kind] [state]
```

`shot.cjs` loads Playwright from a hardcoded path on the owner's machine, so it will not run in a fresh checkout.
