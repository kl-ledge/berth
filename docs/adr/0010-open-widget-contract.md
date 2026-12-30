# 0010 — Open widget contract

## Context

Berth is meant to be shared, and a contributor should add a widget without reading the core. Adding one used to mean touching the widget kind list three times (TypeScript, the snapshot guard, the Rust enum), and a new datum meant five more places (core field, snapshot, TS mirror, guard, fixture). Forgetting the guard list made every view of Berth reject the whole snapshot. Declared sizes were enforced only in the gallery.

## Decision

- The TypeScript registry is the only list of widget kinds. A kind is a free identifier (`^[a-z][a-z0-9-]{1,31}$`); the Rust `WidgetKind` is a string newtype serialized transparently, so saved settings do not change. The core knows no kind.
- Widget data is generic: `snapshot.widgets` maps a kind to JSON. Each manifest validates its own entry (`parse`); a bad value empties that tile only.
- Data comes from a Rust `Source` per widget in `apps/berth/src-tauri/src/sources/`: one OS thread, `wanted()` to know whether a tile exists, a rate-limited `Publisher` (one publication per second, 64 KiB), registered with one line. Widgets send actions with `WidgetActions.send(name, payload)`, routed to the source with the tile id; `send` resolves with the JSON value the source's `action` returns (`null` when it has none).
- A tile of an unknown kind shows « Widget indisponible » with a remove button and keeps its place. Declared sizes are respected in the menu and the tile window.
- `pnpm new-widget <id> [--source]` and `docs/widgets.md` are the contributor path; a contract test loops over the registry.
- Widgets ship with Berth's source (fork or PR), not as installable packages. Superseded for external widgets by [0022](0022-external-widgets.md).

## Consequences

- A widget without data is a folder and a registry line; one with data adds a Rust source and one registration line. No core, snapshot, guard or fixture change.
- Weather and music keep their dedicated fields and actions; they are not migrated.
- Only plain JSON crosses between a widget and its source, so loading widgets without recompiling Berth (option B) stays possible later: it would replace the compile-time lists, not the contract.
- The list of sources is fixed at compile time, and source data is not persisted across restarts.
- A third-party source runs with Berth's full rights: there is no sandbox. Contributions are reviewed as code.

## Amendment 2026-12-16

The manifest also declares `glyph` (the widget's icon), `source` (where its data comes from, shown in the tile menu), and optionally `settingsPage` and `menu`. Menu entries name existing intents only (`mediaCommand`, `setLolQueue`, `openSettings`, `setBarWidgets`); a widget adds no command. The app adds « Afficher dans la barre » itself.

## Amendment 2026-12-30

Widgets can now be installed into a compiled Berth, as external widgets ([0022](0022-external-widgets.md)). This is not option B above: an external view does not use this contract (no manifest of the registry, no React component, no source) but a `widget.json` and a `render` function in a sandboxed frame. This contract still holds for every widget that ships with Berth.
