# apps/berth

Repo-wide rules are in the root `AGENTS.md`. This directory is the application: `src-tauri` (crate `berth`) wires `berth-core` and `berth-shell` to windows; `src` is the React UI those windows load.

Lot 1's views are the tile (`views/widget`), the menu (`views/menu`), and settings (`views/settings`: Apparence, Widgets, Général, À propos). There is no top bar, dock, or control center in `src/`.

## Rust (`src-tauri`)

A command does three things: validate, call `app::intent` (or the module that already owns that side effect), return the result. Layout math stays in `berth-core`. Win32 stays in `berth-shell`.

Adding a command means all of:

1. the function in `src/commands.rs`, registered in `main.rs` `generate_handler!`;
2. its name in the allow-list in `build.rs`;
3. a permission in `capabilities/default.json`, or in `capabilities/settings.json` when tiles must not have it (`close_settings`, `core:window:allow-start-dragging`);
4. a method on `intents` in `src/lib/ipc.ts`.

Some windows have a capability file of their own besides `default.json`: `capabilities/tile.json` (`tile-*`: `tile_drawn`, `size_pill_hover`, and `external_press`, `external_menu`, `external_hover`, `external_stop` for the view of an external widget, whose messages Rust checks), `tile-menu.json` (the menu window: `widget_duplicate`, `open_widget_gallery`, `set_lol_queue`, `external_set`), `gallery.json` (the gallery window), `pill.json` (the size pill window), `grip.json` (the resize handle window: `show_size_grip`, `size_grip_pointer`, `widget_resize_grab`), `bar.json` (`bar-*`), `panel.json` (the bar's panel window), `bar-host.json` (the hidden window that runs the installed widgets' views of the bar; its label is `external-bar`, since `bar-*` would match `bar-host`), `dock.json`, `dock-menu.json` (the menu window, for the dock's menus), `preview.json` (the dock's preview panel), `search.json` (the search panel) and `status-tip.json` (the status bubble: `status_tip_content`, `status_tip_ready`). A command only the tiles may call goes in `tile.json`, one only the menu window may call in `tile-menu.json`; `every_registered_command_is_allowed_and_granted` fails when a command is granted to none.

`cargo test -p berth` does not compile on Linux (Tauri asks for `gdk-3.0`, and this crate calls Windows-only `berth-shell` APIs with no `cfg` gate). Run it with `tools/win/berth-win cargo test -p berth`. The unit tests already in `front/`, `menu/opening.rs`, `media/throttle.rs`, and `startup.rs` are part of that Windows run; do not delete them because Linux could not execute them.

Network stays in `weather_http.rs`, `aircraft_http.rs`, `mercedes_http.rs`, `mercedes_socket.rs` and `lol_http.rs` (the last one only to 127.0.0.1, the League client). Do not give the webview its own HTTP access; CSP forbids it (`tauri.conf.json`).

A debug build's identifier is `dev.berth.app.dev` (`startup::identifier`). Do not point a debug run at the installed app's settings, WebView2 profile, or Run value.

External widgets (ADR 0022) are in `src-tauri/src/external/`: `scan` (the widgets folder), `serve` (the `berth-widget` protocol, its policy on every answer), `limit`, `watch`, `gesture`, `stop` (a stuck view's process), `archive`, `folders`, `install`, `program` (the programs of allowed widgets). The thread that starts and ends programs sleeps until it is told something: a change of what `Core::external_programs` reads (tiles, screens, settings, agreements) goes through `app::sync_and_publish_later`, which wakes it, never through `publish_snapshot_later` alone. `src-tauri/frame/` is the page a view runs in (`frame.html`, `frame.js`, its styles and fonts; tested by Vitest), compiled into the binary; `src/views/widget/FrameHost.tsx` is the other half of its protocol, in a tile and in the document that previews a widget in the settings (`src/views/settings/preview/`). A page that hosts a view narrows its `frame-src` to that widget for good, so a page that shows several gives each its own host document; never widen the policy instead. The widgets are strangers' code: change none of this without the CI job `external-frame` (`tools/win-test/external-trial.ps1`), which is never run on a developer's own PC. A change to the message protocol or to what a view may do also changes `docs/external-widgets.md`. No view of a widget is loaded before the person allows its program, nor once the program gave up (`isHeldBack`, `views/widget/ProgramCard.tsx`); only the settings ask the question (`Consent.tsx`), and the access sent back is the one shown. A program's data and answers come from `lib/programData.ts` and `FrameHost.tsx`: never log them, nor what a view asks.

## React (`src`)

The view renders the snapshot from `useSnapshot` and sends intents. It does not keep a copy of layout, settings, or playback as the source of truth. Local UI that Rust does not own is fine: the music bar advancing between snapshots, a search box before the debounced intent.

User-visible strings are French, as in `ContextMenu.tsx` and the settings pages. `index.html` is `lang="fr"`.

Widgets are imported from `@berth/widgets`. Pass `WidgetActionsContext` from the host. Do not reach into a widget folder for a private component.

Settings pages talk to Rust only through `intents` (see `views/settings/pages/send.ts`). The title bar's brand and empty cells and the page titles carry `data-tauri-drag-region`; the search field and window buttons never sit inside one. Other surfaces have none.

## Commands that run here

From the repo root (verified on Linux):

```sh
pnpm --filter @berth/app dev      # Vite, port 1420, HTTP 200 checked
pnpm --filter @berth/app build    # apps/berth/dist
pnpm --filter @berth/app test     # 302 tests
pnpm -r exec tsc --noEmit
pnpm exec eslint .
```

`pnpm dev` / `pnpm build` inside `apps/berth` are what `tauri.conf.json` calls (`beforeDevCommand`, `beforeBuildCommand`). The shell itself still needs `tools/win/berth-win tauri build --debug` on Windows. `src-tauri/gen/` is generated and gitignored.
