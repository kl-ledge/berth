# About Page Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The About page tells a newcomer what Berth is, where to go next, and whose data it uses.

**Architecture:** `berth-shell` owns a fixed list of web links and opens one through the Windows shell. A thin command, granted to the settings window alone, takes the link's name. The React page renders the new content and folds the credits in a native `<details>`.

**Tech Stack:** Rust (`windows` 0.62), Tauri 2, React 19, TypeScript strict, Vitest + Testing Library.

**Spec:** `docs/superpowers/specs/2026-12-16-about-page-design.md` · mockup `docs/mockups/berth-about.html` (drawing B)

## Global Constraints

- Branch `feat/about-page`, from `main`. Conventional Commits, no scope.
- The view sends a link's name, never an address. Only `capabilities/settings.json` grants the command.
- No new dependency, no snapshot or settings change. `unsafe` only in `berth-shell`.
- Visible strings in French, copied verbatim from the spec; code and doc comments in English, on every public item.
- The update row keeps its texts and behaviour.

## Review Focus

- The longest update text (`idle`, `ready`) with the credits folded: the page still does not scroll (render check, Task 2).
- « À propos de Berth » chosen again while the hidden window kept the page with its credits open: they are folded again (test in Task 2).
- A link name the app does not know: refused before anything opens (test in Task 1).
- Keyboard only: the credits unfold and every link can be reached and pressed (native elements; test in Task 2).
- Windows refuses to open the browser: a log line, no error in the page (same path as `open_settings_page`; read in review, not testable without acting on the desktop).

---

### Task 1: Open a known web link from the settings window

**Files:**
- Create: `crates/berth-shell/src/shell_open.rs`, `crates/berth-shell/src/web_link.rs`, `apps/berth/src-tauri/src/commands/links.rs`
- Modify: `crates/berth-shell/src/{lib.rs,system_settings.rs}`, `crates/berth-shell/README.md`, `apps/berth/src-tauri/{build.rs,src/main.rs,src/commands/mod.rs,capabilities/settings.json}`, `apps/berth/src/lib/ipc.ts`
- Test: `web_link.rs` and `links.rs` (`mod tests`); the existing `commands/allow_list.rs` covers the registration

**Interfaces:**
- Produces:

```rust
// berth-shell
pub(crate) fn shell_open(uri: &str, prefix: &str);   // ShellExecuteW "open"; logs "<prefix>: <uri> not opened (<code>)"
pub enum WebLink { Source, Releases, Issues, OpenMeteo, AdsbLol, Adsbdb }
impl WebLink { pub fn url(self) -> &'static str }
pub fn open_web_link(link: WebLink);
// app, commands/links.rs
pub enum AboutLink { /* same six */ }                // Deserialize, camelCase; From<AboutLink> for WebLink
#[tauri::command] pub async fn open_web_link(link: AboutLink);
```

```ts
export type WebLink = "source" | "releases" | "issues" | "openMeteo" | "adsbLol" | "adsbdb";
intents.openWebLink(link: WebLink): Promise<void>   // invoke("open_web_link", { link })
```

- [ ] **Step 1:** Create the branch and commit the spec, the mockup and this plan: `docs: design the About page for newcomers`.
- [ ] **Step 2: Failing tests.** In `web_link.rs`, `each_link_has_its_address` asserts the six addresses of the spec's table. In `links.rs`, `links_are_named_in_camel_case` asserts that `"openMeteo"` and `"adsbLol"` deserialise to their variants, and `an_unknown_link_is_refused` asserts that `"https://example.com"` is an error.
- [ ] **Step 3: Implement.** Move the `ShellExecuteW` call of `open_settings_page` into `shell_open`, and use it from both modules (the log prefix `settings` stays; links use `link`). Mirror `SystemPage` / `open_system_page` in `commands/control.rs` for the command.
- [ ] **Step 4:** Register the command in `main.rs`, `build.rs` and `capabilities/settings.json` (`allow-open-web-link`, and say so in its `description`). Add the type and the intent to `ipc.ts`. Add `open_web_link` to the crate's README next to `open_settings_page`.
- [ ] **Step 5: Verify.**

```sh
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable
cargo fmt --all -- --check
pnpm --filter @berth/app build
for c in berth-shell berth; do cargo xwin clippy -p $c --target x86_64-pc-windows-msvc --all-targets --locked -- -D warnings; done
for c in berth-shell berth; do cargo xwin test -p $c --target x86_64-pc-windows-msvc --locked --no-run; done
rm -rf apps/berth/src-tauri/permissions
```

Run the printed `.exe` files **with a filter only** (`web_link::`, `links::`, `allow_list::`); unfiltered, they act on the live desktop. Expected: all pass.

- [ ] **Step 6:** Commit `feat: open Berth's web links from the settings window`.

### Task 2: The page

**Files:**
- Create: `apps/berth/src/views/settings/pages/AboutLinks.tsx` (the link rows and the folded credits)
- Modify: `apps/berth/src/views/settings/pages/{About.tsx,pages.css}`, `apps/berth/src/views/settings/SettingsWindow.tsx`, `tools/render/settings.cjs`, `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (the « À propos » row)
- Test: `pages/About.test.tsx`, `SettingsWindow.test.tsx`

**Interfaces:**
- Consumes: `intents.openWebLink(link: WebLink)`, `send(name, promise)`
- Produces: `ProjectLinks()` and `Credits()`, used by `About`

- [ ] **Step 1: Failing tests.** In `About.test.tsx` (the version test now expects « Version 0.1.0 · licence MIT »):
  - `says what Berth is`: the presentation sentence is shown.
  - `each link sends its name`: pressing « Code source », « Notes de version », « Signaler un problème », « Open-Meteo », « adsb.lol », « adsbdb » gives `callsTo("open_web_link")` equal to `[{link:"source"},{link:"releases"},{link:"issues"},{link:"openMeteo"},{link:"adsbLol"},{link:"adsbdb"}]`.
  - `the credits start folded`: the `<details>` has `open === false`, its `<summary>` reads « Crédits et mentions légales », and it contains the Riot Games sentence.

  In `SettingsWindow.test.tsx`, `opening About again folds the credits`: set `open = true` on the `<details>`, send `SETTINGS_PAGE_EVENT` with `"about"`, expect a `<details>` with `open === false`.
- [ ] **Step 2:** Run `pnpm --filter @berth/app test`. Expected: the new tests fail.
- [ ] **Step 3: Implement.** Link rows are `<button type="button">` in a `Group`: label, muted detail, arrow (`aria-hidden`). Copy the « New for this page » styles of the mockup into `pages.css`, adapted from `<a>` to `<button>` (full width, no own border or background, text at the start). For the last test, `SettingsWindow` counts the page events and gives the count to `About` as its `key`.
- [ ] **Step 4:** Run `pnpm -r exec tsc --noEmit && pnpm exec eslint . && pnpm format:check && pnpm -r test && pnpm exec typedoc`. Expected: no error.
- [ ] **Step 5: Render.** In `settings.cjs`, add the shot `about-credits` (unfolds, scrolls to the end), and make every other `about*` shot fail the script when `.berth-set-body` has `scrollHeight > clientHeight`. Build, then run it in `dark` and `light`. Expected: no failure, and the images match the mockup.
- [ ] **Step 6:** Update the « À propos » row of the main spec, then commit `feat: introduce Berth on the About page`.

## After the tasks

Push and open a pull request only when the owner asks. To try in the release: each link opens the default browser in front of the settings window.
