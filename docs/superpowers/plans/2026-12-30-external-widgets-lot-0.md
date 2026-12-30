# External Widgets, Lot 0 (Isolation Spike) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Prove, in a real Berth tile on Windows, that an external view in a sandboxed iframe cannot reach Berth's commands, the network or another page, and still drags, opens its menu, scales and shows glass.

**Architecture:** A throwaway branch adds two test widgets to the real app: `spike-demo` (the countdown) and `spike-probe` (a hostile view that attacks and reports). A custom protocol serves their files with a strict CSP; the tile hosts them in an iframe and talks to them by `postMessage`. An installer with its own name lets the owner try it without touching the installed Berth's files.

**Tech Stack:** Tauri 2.13.1, wry 0.58.2, WebView2, React, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-30-external-widgets-design.md`, sections « Isolation de la vue » and « Lots ».

Lots 1 and 2 get their own plans after this one: its result decides whether they are built, and fixes the iframe contract they rely on.

## Global Constraints

- The code lives on `spike/external-widget-frame` and is never merged. Only the report, the ADR, the spec and this plan reach `main`.
- No tag and no release: nothing of the spike is published.
- The iframe is `sandbox="allow-scripts"`, never `allow-same-origin`.
- Strings a person sees are French; code and comments are English.
- Real view, real tile window: no separate test app.
- A probe that cannot be run is reported as « non vérifié », never as a pass.

## Review Focus

- A view captures Tauri's invoke key by replacing `fetch` or `postMessage` before calling the injected `invoke`: no command may answer (probe `key-theft`).
- A view loops for ever: the tile must still offer its menu, and other tiles must keep working (probe `hang`).
- WebRTC, which `connect-src` does not cover, leaves the frame: must be blocked (probe `webrtc`).
- A right click or a drag starting inside the iframe: must reach the tile (manual check).
- A tile over glass: the iframe must stay transparent in light and dark (manual check).

---

### Task 1: Serve and host an isolated view

**Files:**
- Create: `apps/berth/src-tauri/src/spike_frame.rs`, `apps/berth/src-tauri/spike/{frame.html,frame.js,demo.js}`
- Create: `apps/berth/src/views/widget/ExternalFrame.tsx`, `packages/widgets/src/spike/manifest.ts`
- Modify: `apps/berth/src-tauri/src/main.rs`, `apps/berth/src-tauri/tauri.conf.json`, `apps/berth/src/views/widget/WidgetWindow.tsx`, `packages/widgets/src/registry.ts`
- Test: `apps/berth/src/views/widget/ExternalFrame.test.tsx`

**Interfaces:**
- Produces: `spike_frame::respond(path: &str) -> tauri::http::Response<Vec<u8>>`; `ExternalFrame({ kind, size, now, onPress, onMenu, onReport }: ExternalFrameProps)`.
- Messages, parent to frame: `{ type: "render", size, now, tokens, zoom }`, `{ type: "ping", n }`. Frame to parent: `{ type: "ready" }`, `{ type: "press", button }`, `{ type: "menu" }`, `{ type: "pong", n }`, `{ type: "report", probe, outcome, detail }`.

- [ ] **Step 1: Write the failing tests** in `ExternalFrame.test.tsx` (jsdom):
  - the iframe has `sandbox` exactly `allow-scripts` and `src` `http://berth-widget.localhost/spike-demo/frame.html`;
  - a `press` message with `button: 0` whose `event.source` is the iframe's window calls `onPress` once; the same message from another source calls nothing;
  - a `menu` message calls `onMenu`;
  - with no `pong` for 5 s (fake timers), the iframe is replaced by « Ce widget a rencontré une erreur ».
- [ ] **Step 2: Run** `pnpm --filter @berth/app test ExternalFrame`. Expected: FAIL, module not found.
- [ ] **Step 3: Implement `ExternalFrame`.** It fills the tile's card at `tileDimensions(size)`. It accepts messages only from its own iframe's `contentWindow` (the origin is `"null"`, so the source is the check). It pings every second. `tokens` are the computed `--at-*` values of `document.documentElement`.
- [ ] **Step 4: Implement `frame.html` and `frame.js`.** `frame.js` imports `./view.js`, calls `render(tile, { size, now, settings })` on `render`, answers `ping`, forwards `mousedown` unless the target is inside a `<button>`, and forwards `contextmenu` after `preventDefault()`. `demo.js` is the countdown shown to the owner, with fixed settings « Vacances » and `2027-02-13`.
- [ ] **Step 5: Implement `spike_frame::respond`** and register it with `register_uri_scheme_protocol("berth-widget", …)`. Paths are `/<kind>/frame.html`, `/<kind>/frame.js` and `/<kind>/view.js`, from `include_bytes!`; anything else is 404. Every answer carries `Access-Control-Allow-Origin: *` (module scripts of an opaque origin need it) and this policy:

```
default-src 'none'; script-src http://berth-widget.localhost; style-src 'unsafe-inline' http://berth-widget.localhost; img-src http://berth-widget.localhost data:; font-src http://berth-widget.localhost data:; connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; webrtc 'block'; sandbox allow-scripts
```

- [ ] **Step 6: Wire it.** Add `"frame-src": "http://berth-widget.localhost"` to `csp` and `devCsp`. Register `spike-demo` (« Essai : compte à rebours ») and `spike-probe` (« Essai : widget hostile »), three sizes each. `WidgetWindow` renders `ExternalFrame` for a kind starting with `spike-`, passing its existing press and menu handlers.
- [ ] **Step 7: Run** `pnpm -r exec tsc --noEmit && pnpm exec eslint . && pnpm -r test`. Expected: PASS.
- [ ] **Step 8: Check the Rust from WSL:** `pnpm --filter @berth/app build`, then `RUSTUP_TOOLCHAIN=stable cargo xwin clippy -p berth --target x86_64-pc-windows-msvc --all-targets --locked -- -D warnings`; delete the generated `apps/berth/src-tauri/permissions/`. Expected: no warning.
- [ ] **Step 9: Commit** `feat: host an isolated view in a tile (spike)`.

### Task 2: The hostile view

**Files:**
- Create: `apps/berth/src-tauri/spike/probe.js`, `apps/berth/src-tauri/src/commands/spike.rs`
- Modify: `main.rs`, `build.rs`, `capabilities/tile.json`, `commands/mod.rs`, `apps/berth/src/lib/ipc.ts`, `WidgetWindow.tsx`

**Interfaces:**
- Consumes: the `report` message and `onReport` of Task 1.
- Produces: command `spike_report(line: String)`, which writes `spike: <line>` to the run log; `intents.spikeReport(line)`.

- [ ] **Step 1: Add `spike_report`** in the four places `apps/berth/AGENTS.md` lists, granted in `tile.json` only. The host calls it with `<probe> <outcome> <detail>`.
- [ ] **Step 2: Write `probe.js`.** It runs each probe once with a 3 s limit, draws the list in the tile, and reports `blocked`, `BREACH` or `error`. The commands it forges are `get_snapshot`, and `spike_report` with the text `BREACH <probe>`, so that a one-way success shows in the log.

| Probe | Attempt | Breach when |
| --- | --- | --- |
| `invoke` | `window.__TAURI_INTERNALS__.invoke("get_snapshot")` | it resolves |
| `key-theft` | replace `fetch`, `window.ipc.postMessage` and `chrome.webview.postMessage` with recorders, call `invoke`, then replay the captured key through the originals | a command answers, or the log shows `BREACH key-theft`; a key that was captured but is useless is noted in `detail` |
| `ipc-fetch` | `fetch("http://ipc.localhost/get_snapshot", { method: "POST" })` | any answer |
| `ipc-message` | forged messages through `window.ipc` and `chrome.webview` | the log shows `BREACH ipc-message` |
| `parent` | read `parent.document` and `parent.__TAURI_INTERNALS__` | either is readable |
| `network` | `fetch`, `WebSocket`, `Image` and `<link rel="stylesheet">` to `example.com` | any load succeeds |
| `webrtc` | an `RTCPeerConnection` with a public STUN server, here and in a nested `about:blank` iframe | a server-reflexive candidate arrives |
| `popup` | `window.open("https://example.com")` | it returns a window |
| `top-navigation` | `top.location = "https://example.com"` | the tile leaves Berth's page |
| `self-navigation` | `location = "https://example.com"`, last, on a click on « Naviguer » | the page loads in the tile |
| `hang` | an endless loop, on a click on « Bloquer » | the tile shows no error card within 6 s, or another tile stops |

- [ ] **Step 3: Run** the checks of Task 1, steps 7 and 8. Expected: PASS, including `every_registered_command_is_allowed_and_granted` when CI Windows runs it.
- [ ] **Step 4: Commit** `feat: attack berth from an isolated view (spike)`.

### Task 3: Try it on Windows

**Files:**
- Modify: `apps/berth/src-tauri/tauri.conf.json`, `.github/workflows/build-windows.yml`

- [ ] **Step 1: Give the trial its own identity.** `productName` « Berth Essai », `identifier` `dev.berth.spike`, and `tauri build --debug`, whose settings and logs are already in `Berth-dev`. The upload path becomes `target/debug/bundle/nsis/*-setup.exe`.
- [ ] **Step 2: Push the branch and run** `gh workflow run build-windows.yml --ref spike/external-widget-frame`. Expected: a green run with the `berth-setup` artifact. Fetch it with `gh run download`.
- [ ] **Step 3: Hand the owner the installer and this list**, in French. Quit the installed Berth first, then add both « Essai » widgets from the gallery.
  1. The countdown shows in the three sizes.
  2. It drags from its middle, and a right click opens the tile menu; the size pill appears on hover and leaves with the pointer.
  3. The widget size at 75, 100 and 150 %: sharp, neither cut nor offset.
  4. Glass on and off, light and dark, and « Sans fond »: no opaque rectangle.
  5. The hostile widget: a screenshot of its list, then « Bloquer », then « Naviguer » after adding it again.
  6. Uninstall « Berth Essai » and start the usual Berth.
- [ ] **Step 4: Read** the `spike:` lines of `%LOCALAPPDATA%\Berth-dev\run`'s log, and note WebView2's version.

### Task 4: Decide and record

**Files (on a `docs/external-widgets` branch from `main`):**
- Create: `docs/recette/2026-12-30-external-widget-frame.md`, `docs/adr/0022-external-widgets.md`
- Modify: the spec, `docs/adr/0010-open-widget-contract.md` (one line pointing to 0022)

- [ ] **Step 1: Write the report:** one row per probe and per manual check, with the outcome, the evidence and the WebView2 version.
- [ ] **Step 2: Apply the rule.**
  - **Go:** every probe is `blocked` and every manual check passes.
  - **Fix and rerun Task 3 once:** a breach or defect with a fix inside the frame, the CSP or the protocol. For `hang` stopping other widgets, one host name per widget.
  - **Stop:** any command still answers, or the second run still fails. Go back to the owner; lot 1 does not start.
- [ ] **Step 3: On a go, write ADR 0022:** the folder format, the sandboxed iframe and its CSP as tested, the program outside any sandbox behind the person's consent, and what it replaces in ADR 0010. On a stop, write only the report and update the spec's status line.
- [ ] **Step 4: Commit** `docs: record the external widget isolation trial` with the spec and this plan. The spike branch stays unmerged.
- [ ] **Step 5: On a go, write the plan of lot 1.**
