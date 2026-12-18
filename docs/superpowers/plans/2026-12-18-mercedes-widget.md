# Mercedes widget Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A `mercedes` widget that shows the battery and charge of the owner's electric Mercedes in three tile sizes and in the top bar, read every 5 minutes from the Mercedes me app service, with a discreet preheat button.

**Architecture:** Everything that can be pure lives in `berth-core/src/mercedes/` (protobuf wire, decoding, view mapping, login parsing, schedule, settings) and is tested on Linux against fixtures serialized from mbapi2020's schema. `berth-shell` gains a safe Credential Manager wrapper. The app gets a blocking HTTP client, a websocket client and a thin source; the settings window gets sign-in commands; the bar menu gets a generic way for a widget to add entries that call its source.

**Tech Stack:** Rust (berth-core, berth-shell with `windows`, Tauri app with `reqwest` blocking + `tungstenite`), React + TypeScript (packages/widgets, apps/berth views), Vitest.

**Spec:** `docs/superpowers/specs/2026-12-18-mercedes-widget-design.md` (validated 2026-12-18). The interactive mockup `docs/mockups/berth-mercedes.html` is the reference for every pixel, colour and string of the UI: when this plan and the mockup disagree on the look, the mockup wins.

## Order

Tasks 1 → 5, then 10, then 6 → 9, then 11 → 13. Task 10 (the widget package) depends on nothing in Rust, and Task 8's source needs its manifest to exist.

## Global Constraints

- Code, identifiers, comments in English; every user-visible string in French, copied from the mockup or the spec.
- Never log, publish, cache or put in an error message: the password, the access token, the refresh token. Log FIN, VIN, plate and e-mail only masked (`mask_id`: first 11 characters then `XXXXXX`; e-mail: first character, `…@`, domain).
- Never read, keep or publish the position (VehicleStatusUpdate fields 164, 165, 166): the decoder does not declare them.
- The only commands ever sent to the car: preconditioning start and stop, type `now` (3), and only from a click. Never retry a failed command on its own.
- Commands carry the **VIN**; readings and `/capabilities/commands` use the **FIN**. Both come from `/v2/vehicles` and are kept in the settings.
- Reading cadence: every 5 minutes while a tile or the bar shows the widget; on 429, double the wait up to 60 minutes; back to 5 minutes after a success.
- The refresh token lives only in Windows Credential Manager, target `Berth/mercedes`, `CRED_TYPE_GENERIC`, `CRED_PERSIST_LOCAL_MACHINE`.
- The disk cache `berth_shell::cache_dir("mercedes")/last.json` holds the published view only (no id, no e-mail, no token).
- Settings schema goes from version 16 to 17 (`SETTINGS_VERSION` in `crates/berth-core/src/lib.rs`).
- New Rust dependencies must pass `cargo deny` (`deny.toml`).
- Windows behaviour is verified by cross-target clippy/tests from WSL (`cargo xwin`, see AGENTS.md) and by the owner on a release; plan no local Windows bench.

## Review Focus

1. **A reading arrives while a preheat command is in flight** (the action and the 5-minute loop share one connection budget): the published `preheat` must stay `sending` until the command ends, then follow the car. Test in Task 2 (`preheat_override_wins_until_cleared`) and Task 8 (sequenced in the source by one mutex).
2. **Partial updates after the full one** (`full_update: false`) must merge into the last state, never blank fields. Test in Task 2 (`partial_update_merges`).
3. **An attribute present without a value** (proto3 zero, e.g. CHARGING = 0, precond_now = 0) must read as 0, not as missing. Test in Task 1 (`charging_status_zero_is_present`).
4. **Negative enum values** (`WEEKDAY_NOT_SET` = -1, a 10-byte varint) must decode without error. Test in Task 1 (`weekday_not_set_decodes`).
5. **The refresh token is refused while the widget is only in the bar**: the state turns `reauth`, survives a restart through the cache, and the settings page offers the form again. Test in Task 2 (`reauth_view_keeps_values`), Task 4 (`refused_session_keeps_email`) and Task 12 (`shows_refused_warning`).

---

### Task 1: Protobuf wire, push decoding and client messages (berth-core)

**Files:**
- Create: `crates/berth-core/src/mercedes/mod.rs`, `crates/berth-core/src/mercedes/wire.rs`, `crates/berth-core/src/mercedes/push.rs`, `crates/berth-core/src/mercedes/client.rs`
- Already there: `crates/berth-core/src/mercedes/fixtures/*.hex` and its `README.md` (what each fixture holds)
- Modify: `crates/berth-core/src/lib.rs` (add `pub mod mercedes;`)

**Interfaces:**
- Produces:
  - `push::decode_push(frame: &[u8]) -> Result<Push, WireError>`
  - `enum Push { Status { sequence: i64, cars: Vec<CarUpdate> }, Command { sequence: i32, statuses: Vec<CommandStatus> }, PendingRequest, Other(u32) }`
  - `struct CarUpdate { id: String, full: bool, soc: Option<Measured<i64>>, charging_active: Option<bool>, charging_status: Option<i64>, charging_power_kw: Option<f64>, end_of_charge_minutes: Option<i64>, end_of_charge_weekday: Option<i64>, range_km: Option<i64>, max_range_km: Option<i64>, max_soc: Option<i64>, selected_program: Option<i64>, programs: Option<Vec<(i64, i64)>>, precond_now: Option<i64>, precond_active_state: Option<bool> }` (`programs` = (charge_program, max_soc) pairs; `precond_active_state` = field 179's `activation_state`)
  - `struct Measured<T> { value: T, at_ms: Option<u64> }` (metadata timestamp, seconds × 1000 + nanos / 1e6)
  - `struct CommandStatus { request_id: String, kind: i64, state: i64, errors: Vec<String> }` (error codes)
  - `client::start_preheat(vin: &str, request_id: &str) -> Vec<u8>`, `client::stop_preheat(vin: &str, request_id: &str) -> Vec<u8>`, `client::ack_status(sequence: i64) -> Vec<u8>`, `client::ack_command(sequence: i32) -> Vec<u8>`, `client::pending_response() -> Vec<u8>`
  - `const COMMAND_FINISHED: i64 = 5; const COMMAND_FAILED: i64 = 6;`

Field numbers (VehicleStatusUpdate, from mbapi2020's `vehicle-events.proto`): 1 fin_or_vin, 2 full_update, 27 charge_programs (repeated `{1 charge_program, 2 max_soc}` in field 1), 37 charging_power (double), 49 chargingactive, 50 chargingstatus, 95 endof_charge_time_weekday, 96 endofchargetime, 138 max_soc, 141 maxrange, 171 precond_now, 179 precond_state (`{1 activation_state}` in field 1), 183 rangeelectric, 190 selected_charge_program, 196 soc. Every attribute: field 1 value, field 2 metadata `{1 timestamp {1 seconds, 2 nanos}}`. PushMessage: 17 command status (`{1 sequence, 2 map {1 vin, 2 {1 vin, 2 map {1 pid, 2 status {2 request_id, 4 errors {1 code}, 7 type, 8 state}}}}}`), 18 pending request, 24 status (`{1 sequence, 2 map {1 key, 2 VehicleStatusUpdate}}`). ClientMessage: 3 commandRequest `{1 vin, 7 request_id, 21 start {2 type}, 22 stop {2 type}}`, 19 ack command, 21 pending response, 28 ack status. Comment the module with the source of these numbers (mbapi2020, MIT, ReneNulschDE).

- [ ] **Step 1: Write the failing tests** in `push.rs` and `client.rs` (`#[cfg(test)]`), loading fixtures with `include_str!("fixtures/<name>.hex")` and a hex helper:

```rust
#[test]
fn charging_fixture_decodes() {
    let Push::Status { sequence, cars } = decode_push(&hex(include_str!("fixtures/vsu_charging.hex"))).unwrap() else { panic!() };
    assert_eq!(sequence, 7);
    let car = &cars[0];
    assert_eq!(car.id, "W1N0000000TEST001");
    assert!(car.full);
    assert_eq!(car.soc.as_ref().map(|m| (m.value, m.at_ms)), Some((72, Some(1_797_580_174_227))));
    assert_eq!(car.charging_power_kw, Some(10.4));
    assert_eq!(car.end_of_charge_minutes, Some(649));
    assert_eq!((car.range_km, car.max_range_km), (Some(297), Some(414)));
    assert_eq!(car.selected_program, Some(3));
    assert_eq!(car.programs.as_deref(), Some(&[(0, 100), (1, 100), (2, 80), (3, 100)][..]));
    assert_eq!((car.precond_now, car.precond_active_state), (Some(1), Some(true)));
}
#[test] fn charging_status_zero_is_present() { /* vsu_charging: charging_status == Some(0) */ }
#[test] fn weekday_not_set_decodes() { /* vsu_done: end_of_charge_weekday == Some(-1), precond_now == Some(0), charging_status == Some(1) */ }
#[test] fn partial_fixture_is_not_full() { /* vsu_partial: full == false, range_km Some(290), max_soc Some(90), soc None */ }
#[test] fn command_statuses_decode() { /* cmd_processing state 3; cmd_finished: sequence 3, request_id "11111111-2222-3333-4444-555555555555", kind 400, state 5; cmd_failed: errors == ["RIS_COULD_NOT_SEND_COMMAND"] */ }
#[test] fn pending_request_decodes() { /* pending_request.hex -> Push::PendingRequest */ }
#[test] fn truncated_frame_is_an_error() { /* vsu_charging bytes cut in half -> Err */ }
// client.rs
#[test] fn messages_match_fixtures() {
    let rid = "11111111-2222-3333-4444-555555555555";
    assert_eq!(start_preheat("W1N9N00000TEST001", rid), hex(include_str!("fixtures/start_now.hex")));
    assert_eq!(stop_preheat("W1N9N00000TEST001", rid), hex(include_str!("fixtures/stop_now.hex")));
    assert_eq!(ack_status(7), hex(include_str!("fixtures/ack_status_7.hex")));
    assert_eq!(ack_command(3), hex(include_str!("fixtures/ack_command_3.hex")));
    assert_eq!(pending_response(), hex(include_str!("fixtures/pending_response.hex")));
}
```

- [ ] **Step 2: Run** `cargo test -p berth-core mercedes::` — expected: FAIL (module missing).

- [ ] **Step 3: Implement** `wire.rs` (varint read/write, the four wire types, `WireError`), `push.rs` and `client.rs` with the signatures above. Hand-written, no new dependency. Unknown fields are skipped, so the position is never parsed. Varints are read as `u64` and cast to `i64` for enum and int fields (that is how -1 decodes). An attribute message present with no field 1 yields the type's zero.

- [ ] **Step 4: Run** `cargo test -p berth-core mercedes::` and `cargo clippy -p berth-core --all-targets -- -D warnings` — expected: PASS, no warning.

- [ ] **Step 5: Commit** `feat(core): decode Mercedes me pushes and encode the app's replies`

---

### Task 2: Car state and the published view (berth-core)

**Files:**
- Create: `crates/berth-core/src/mercedes/view.rs`
- Modify: `crates/berth-core/src/mercedes/mod.rs` (re-exports)

**Interfaces:**
- Consumes: `CarUpdate` (Task 1).
- Produces:
  - `#[derive(Default, Clone)] struct CarState` with `fn apply(&mut self, update: &CarUpdate)` (a full update replaces, a partial one overwrites only its `Some` fields)
  - `#[serde(rename_all = "camelCase")] struct MercedesView { state: ViewState, car: String, soc: Option<i64>, charge: Option<Charge>, power_kw: Option<f64>, end_time: Option<String>, end_day: bool, range_km: Option<i64>, limit: Option<i64>, program: Option<Program>, preheat: Option<Preheat>, preheat_available: bool, measured_at: Option<u64>, fetched_at: Option<u64> }`
  - `enum ViewState { Unset, Ready, Reauth }`, `enum Charge { Charging, Done, Paused, Plugged, Unplugged, Error }`, `enum Program { Standard, Instant, Home, Work }`, `enum Preheat { Off, Sending, On, Failed }` — all `#[serde(rename_all = "camelCase")]`
  - `fn view(state: &CarState, ctx: &ViewContext) -> MercedesView` with `struct ViewContext { car: String, fetched_at_ms: u64, today_weekday: i64 /* 0 = Monday */, preheat_available: bool, preheat_override: Option<Preheat> }`
  - `fn unset_view() -> MercedesView`, `fn reauth(view: MercedesView) -> MercedesView` (same values, `state: Reauth`, `preheat: None`)
  - `fn short_name(baumuster_description: Option<&str>) -> String` (first two words, else `"Mercedes"`)

Mapping (spec « La vue publiée »): `chargingstatus` 0, 5, 6, 9, 10, 11, 13, 14 → `Charging`; 1 → `Done`; 2 → `Paused`; 3 → `Unplugged`; 4 → `Error`; 8, 12 → `Plugged`; 7, 15, 16 or absent → `None`, except `charging_active == Some(true)` → `Charging`. `power_kw` and `end_time` only when `Charging`; `end_time` = `format!("{:02}:{:02}", m / 60, m % 60)`; `end_day` = end weekday is set (≥ 0) and differs from `today_weekday`. `limit` = the `programs` entry whose program equals `selected_program`, else `max_soc`, else `None`. `program`: 0 Standard, 1 Instant, 2 Home, 3 Work, other → `None`. `preheat` = `preheat_override` if set, else `precond_now == 1` or `precond_active_state == true` → `On`, either present → `Off`, neither → `None`. `measured_at` = `soc.at_ms`.

- [ ] **Step 1: Write the failing tests** in `view.rs`, building states from the Task 1 fixtures:

```rust
#[test] fn charging_view() {
    // vsu_charging, today Thursday (3): state Ready, soc 72, charge Charging, power_kw 10.4,
    // end_time "10:49", end_day false, range_km 297, limit 100, program Work, preheat On,
    // measured_at Some(1_797_580_174_227)
}
#[test] fn done_view() { /* vsu_done: charge Done, power_kw None, end_time None, limit 80, program Home, preheat Off, end_day false */ }
#[test] fn end_on_another_day() { /* vsu_charging with today_weekday 2: end_day true */ }
#[test] fn partial_update_merges() { /* apply charging then partial: range_km 290, charge Unplugged, soc 72 kept, limit 100 (program Work still wins over max_soc 90) */ }
#[test] fn max_soc_is_the_fallback_limit() { /* partial alone on a default state: limit 90 */ }
#[test] fn preheat_override_wins_until_cleared() { /* charging + Some(Sending) -> Sending; None -> On */ }
#[test] fn reauth_view_keeps_values() { /* reauth(charging view): state Reauth, soc 72, preheat None */ }
#[test] fn short_names() { /* Some("EQA 250+ Luxury Line") -> "EQA 250+"; Some("EQE") -> "EQE"; None -> "Mercedes" */ }
#[test] fn view_json_keys() { /* serde_json of the charging view has keys state, car, soc, charge, powerKw, endTime, endDay, rangeKm, limit, program, preheat, preheatAvailable, measuredAt, fetchedAt; "charge": "charging" */ }
```

- [ ] **Step 2: Run** `cargo test -p berth-core mercedes::view` — expected: FAIL.
- [ ] **Step 3: Implement** the signatures above.
- [ ] **Step 4: Run** `cargo test -p berth-core mercedes::` — expected: PASS.
- [ ] **Step 5: Commit** `feat(core): turn a Mercedes car state into the tile's view`

---

### Task 3: Login parsing, vehicles, masking and cadence (berth-core)

**Files:**
- Create: `crates/berth-core/src/mercedes/login.rs`, `crates/berth-core/src/mercedes/account.rs`, `crates/berth-core/src/mercedes/schedule.rs`
- Modify: `crates/berth-core/src/mercedes/mod.rs`, `crates/berth-core/Cargo.toml` (`sha2` 0.11 and `base64` 0.23, both already in `Cargo.lock`)

**Interfaces:**
- Produces (`login.rs`):
  - `struct Pkce { verifier: String, challenge: String }`, `fn Pkce::from_random(bytes: [u8; 32]) -> Pkce` (verifier = base64url without padding of the bytes; challenge = base64url without padding of SHA-256 of the verifier)
  - `fn authorize_query(challenge: &str, state: &str) -> Vec<(&'static str, String)>`: `response_type=code`, `client_id=62778dc4-1de3-44f4-af95-115f06a3a008`, `redirect_uri=rismycar://login-callback`, `scope=email profile ciam-uid phone openid offline_access`, `code_challenge`, `code_challenge_method=S256`, `state`
  - `fn resume_from_url(url: &str) -> Option<String>` (the `resume` query parameter)
  - `enum PassStep { Resume { token: String }, Otp, LegalTexts, PasskeyDemo, Refused }` and `fn pass_step(status: u16, body: &str) -> PassStep` (`result` `RESUME2OIDCP` with `token` → Resume; `GOTO_LOGIN_OTP` → Otp; `GOTO_LOGIN_LEGAL_TEXTS` → LegalTexts; `passkeyDemoEnabled: true` → PasskeyDemo; any 4xx → Refused)
  - `fn code_from_location(location: &str) -> Option<String>` (from `rismycar://login-callback?code=…`)
  - `struct Tokens { access: String, refresh: Option<String>, expires_in_s: u64 }`, `fn tokens(body: &str) -> Option<Tokens>`
  - `enum SignInError { Refused, TwoFactor, LegalTexts, NoCar, Unavailable }` and `fn message(&self) -> &'static str` with the spec's French texts: « E-mail ou mot de passe refusé. », « Ce compte a la double authentification, que Berth ne gère pas. », « Mercedes demande d'accepter de nouvelles conditions : ouvre l'app Mercedes, accepte-les, puis réessaie. », « Aucune voiture sur ce compte. », « Mercedes ne répond pas, réessaie plus tard. »
- Produces (`account.rs`): `struct MercedesCar { fin: String, vin: String, name: String }` (serde camelCase); `fn cars(body: &str) -> Vec<MercedesCar>` (from `assignedVehicles[]`: `fin`, `vin` defaulting to `fin`, `short_name(salesRelatedInformation.baumuster.baumusterDescription)`); `fn preheat_available(body: &str) -> bool` (`commands[]` has `commandName == "ZEV_PRECONDITIONING_START"` with `isAvailable == true`); `fn mask_id(id: &str) -> String`; `fn mask_email(email: &str) -> String`
- Produces (`schedule.rs`): `const READ_EVERY: Duration = 5 min; const MAX_BACKOFF: Duration = 60 min;` `enum Outcome { Ok, Throttled, Failed }`, `fn next_delay(outcome: Outcome, previous: Duration) -> Duration` (Ok and Failed → 5 min; Throttled → `max(previous, 5 min) * 2` capped at 60 min)

- [ ] **Step 1: Write the failing tests**: `pkce_matches_rfc7636` (the RFC 7636 appendix B bytes give challenge `E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM`), `resume_is_read`, `pass_steps` (one case per `PassStep`), `code_is_read` (`rismycar://login-callback?code=abc&state=x` → `abc`), `tokens_parse` (`{"access_token":"a","refresh_token":"r","expires_in":14399}`), `cars_parse` (two cars, one without `vin` → vin = fin, name « EQA 250+ »), `capability_found` / `capability_unavailable`, `masks` (`W1N2437021J123456` → `W1N2437021JXXXXXX`; `prenom@exemple.be` → `p…@exemple.be`), `cadence` (Ok → 5 min; Throttled from 5 → 10, from 40 → 60, from 60 → 60; Failed → 5).
- [ ] **Step 2: Run** `cargo test -p berth-core mercedes::` — expected: FAIL.
- [ ] **Step 3: Implement** the three files.
- [ ] **Step 4: Run** `cargo test -p berth-core mercedes::` and `cargo deny check` — expected: PASS.
- [ ] **Step 5: Commit** `feat(core): parse the Mercedes me login and account answers`

---

### Task 4: Settings schema 17, core intents and snapshot (berth-core)

**Files:**
- Create: `crates/berth-core/src/core/mercedes.rs`
- Modify: `crates/berth-core/src/mercedes/mod.rs` (settings types), `crates/berth-core/src/settings/schema.rs` (field `mercedes`), `crates/berth-core/src/settings/migrate.rs` (doc line `16 → 17`), `crates/berth-core/src/lib.rs` (`SETTINGS_VERSION = 17`), `crates/berth-core/src/snapshot.rs` (field `mercedes`), `crates/berth-core/src/core/mod.rs` (module), `crates/berth-core/tests/fixtures/snapshot.json`

**Interfaces:**
- Consumes: `MercedesCar` (Task 3).
- Produces:
  - `struct MercedesSettings { email: Option<String>, cars: Vec<MercedesCar>, car: Option<String> /* FIN */, session: Session }`, `enum Session { None, Active, Refused }` (default `None`), serde camelCase
  - `struct MercedesSettingsView { email: Option<String>, cars: Vec<CarChoice>, car: Option<String>, session: Session }`, `struct CarChoice { fin: String, name: String }` (no VIN in the snapshot)
  - `Core::set_mercedes_account(&mut self, email: String, cars: Vec<MercedesCar>)`: session `Active`, keeps `car` if still listed, else the first car
  - `Core::set_mercedes_car(&mut self, fin: String)` (ignored when not listed)
  - `Core::set_mercedes_session(&mut self, session: Session)`
  - `Core::sign_out_mercedes(&mut self)`: email `None`, cars empty, car `None`, session `None`
  - `Core::mercedes_car(&self) -> Option<MercedesCar>` (the chosen one) and `Core::mercedes_session(&self) -> Session`

- [ ] **Step 1: Write the failing tests** in `core/mercedes.rs` on the model of `core/lol.rs`: `account_is_saved_and_published` (two cars → car = first, session Active, snapshot has `cars` with fin and name and no vin), `car_choice_is_kept` (re-sign-in with the same cars keeps the chosen second car), `unknown_car_is_ignored`, `refused_session_keeps_email` (`set_mercedes_session(Refused)` keeps email and cars), `sign_out_clears_everything`. In `settings/migrate.rs` tests: a version-16 document reads with `mercedes` at its default.
- [ ] **Step 2: Run** `cargo test -p berth-core` — expected: FAIL.
- [ ] **Step 3: Implement**, then update `tests/fixtures/snapshot.json` with `"mercedes": {"email": null, "cars": [], "car": null, "session": "none"}` in `settings`.
- [ ] **Step 4: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo doc -p berth-core --no-deps` — expected: PASS, no warning.
- [ ] **Step 5: Commit** `feat(core): keep the Mercedes account and chosen car in the settings`

---

### Task 5: Credential Manager wrapper (berth-shell)

**Files:**
- Create: `crates/berth-shell/src/credentials.rs`
- Modify: `crates/berth-shell/src/lib.rs` (`#[cfg(windows)] pub mod credentials;`), `crates/berth-shell/Cargo.toml` (feature `Win32_Security_Credentials`)

**Interfaces:**
- Produces: `credentials::read(target: &str) -> std::io::Result<Option<String>>`, `credentials::write(target: &str, secret: &str) -> std::io::Result<()>`, `credentials::delete(target: &str) -> std::io::Result<()>` (deleting a missing one is `Ok`). `CredReadW` / `CredWriteW` / `CredDeleteW`, `CRED_TYPE_GENERIC`, `CRED_PERSIST_LOCAL_MACHINE`, UTF-8 blob; `CredFree` on every read. All `unsafe` here, with `// SAFETY:` notes as `crates/berth-shell/AGENTS.md` asks.

- [ ] **Step 1: Write the failing test** `round_trip` (target `Berth/test-<random>`: read → `None`; write « s3cret » → read `Some("s3cret")`; write « other » → `Some("other")`; delete → `None`; delete again → `Ok`).
- [ ] **Step 2: Run** `RUSTUP_TOOLCHAIN=stable cargo xwin test -p berth-shell --target x86_64-pc-windows-msvc --locked --lib --no-run` — expected: compile error (module missing).
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same command, then the printed `.exe` with filter `credentials::`, and `cargo clippy -p berth-shell --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — expected: 1 passed, no warning. (If the `.exe` cannot run from WSL, say so in the PR; CI Windows runs it.)
- [ ] **Step 5: Commit** `feat(shell): read and write a secret in the Windows Credential Manager`

---

### Task 6: HTTP client for login, refresh and account (app)

**Files:**
- Create: `apps/berth/src-tauri/src/mercedes_http.rs`
- Modify: `apps/berth/src-tauri/Cargo.toml` (`reqwest` features `blocking`, `cookies`, `json`; `getrandom` 0.3, in the lock), `apps/berth/src-tauri/src/main.rs` (module)

**Interfaces:**
- Consumes: Task 3's `login`, `account`; `berth_core::mercedes::SignInError`.
- Produces:
  - `struct MercedesHttp` (one `reqwest::blocking::Client` with a cookie store, the session UUID, the app version) with `fn new() -> MercedesHttp`
  - `fn sign_in(&self, email: &str, password: &str) -> Result<(Tokens, Vec<MercedesCar>), SignInError>`: the flow of the spec table (`GET /as/authorization.oauth2`, `POST /ciam/auth/ua`, `POST /ciam/auth/login/user`, `POST /ciam/auth/login/pass`, `POST /ciam/auth/disablePasskeyDemo` then retry on `PasskeyDemo`, `POST <resume>` without following the 302, `POST /as/token.oauth2`), then `/v2/vehicles`; `NoCar` when the list is empty
  - `fn refresh(&self, refresh_token: &str) -> Result<Tokens, RefreshError>` with `enum RefreshError { Refused /* 400, 401, 403 */, Throttled /* 429 */, Unavailable }`
  - `fn vehicles(&self, access: &str) -> Result<Vec<MercedesCar>, RefreshError>`
  - `fn preheat_available(&self, access: &str, fin: &str) -> bool` (`GET /v1/vehicle/<FIN>/capabilities/commands`; false on any error)
  - `fn app_version(&self) -> String`: `1.73.0`, or the store version when `/v1/config` `forceUpdate.status` is `FORCE` or `INFORM_ALWAYS` (as mbapi2020 `app_version.py`); cached for the process
- Headers: exactly the spec's « En-têtes » section. Each step logs `mercedes: <step> -> HTTP <status>` with masked ids; never a body that holds a token.

- [ ] **Step 1: Write the failing test** `headers_for_api` in the file: the API header map for token « t » has `Authorization: Bearer t`, `ris-os-name: ios`, `ris-sdk-version: 4.20.1`, `X-ApplicationName: mycar-store-ece` and no other `Authorization` form. (The flow itself is checked by the owner on the release; the parsing is already tested in Task 3.)
- [ ] **Step 2: Run** `pnpm --filter @berth/app build`, then `RUSTUP_TOOLCHAIN=stable cargo xwin test -p berth --target x86_64-pc-windows-msvc --locked --no-run` — expected: FAIL to compile.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the test `.exe` with filter `mercedes_http::`, `RUSTUP_TOOLCHAIN=stable cargo xwin clippy -p berth --target x86_64-pc-windows-msvc --all-targets --locked -- -D warnings`, `cargo deny check`; delete the generated `apps/berth/src-tauri/permissions/` — expected: PASS.
- [ ] **Step 5: Commit** `feat(app): sign in to Mercedes me and refresh the session`

---

### Task 7: Websocket reading and commands (app)

**Files:**
- Create: `apps/berth/src-tauri/src/mercedes_socket.rs`
- Modify: `apps/berth/src-tauri/Cargo.toml` (`tungstenite`, default features off, `handshake` and `rustls-tls-native-roots`, a version built on the `rustls` 0.23 already in the lock), `apps/berth/src-tauri/src/main.rs` (module)

**Interfaces:**
- Consumes: Task 1 (`decode_push`, `client::*`), Task 2 (`CarState`), `MercedesHttp::app_version`.
- Produces:
  - `struct CarSocket` with `fn connect(access: &str, app_version: &str) -> Result<CarSocket, SocketError>` (URL `wss://websocket.emea-prod.mobilesdk.mercedes-benz.com/v2/ws`, the spec's websocket headers, raw token)
  - `fn read_state(&mut self, fin: &str, state: &mut CarState, timeout: Duration) -> Result<(), SocketError>`: reads until the first status push holding `fin`, applies it, acks it
  - `fn command(&mut self, message: Vec<u8>, request_id: &str, timeout: Duration, state: &mut CarState) -> Result<CommandEnd, SocketError>` with `enum CommandEnd { Finished, Failed(Vec<String>), TimedOut }`: sends, then reads, applying status pushes to `state` as they come
  - Every read loop: answers `PendingRequest` with `client::pending_response()`, acks status and command pushes with their sequence, ignores `Other`.
  - `enum SocketError { Unauthorized /* 401/403 at handshake */, Throttled /* 429 */, Io(String), Timeout }`
- Timeouts: reading 30 s; command 60 s.

- [ ] **Step 1: Write the failing test** `replies_for_pushes` on a pure helper `fn replies(push: &Push) -> Vec<Vec<u8>>` in the file: `PendingRequest` → `[pending_response()]`; the `vsu_charging` fixture → `[ack_status(7)]`; `cmd_finished` → `[ack_command(3)]`; `Other(5)` → `[]`.
- [ ] **Step 2–4:** build, implement, run as in Task 6 (filter `mercedes_socket::`), clippy, `cargo deny check`.
- [ ] **Step 5: Commit** `feat(app): read the car and send preheat commands on the app's websocket`

---

### Task 8: The source, its cache and bar actions (app)

**Files:**
- Create: `apps/berth/src-tauri/src/sources/mercedes.rs`
- Modify: `apps/berth/src-tauri/src/sources/mod.rs` (module, `Arc::new(mercedes::MercedesSource::new())`, and a new default trait method), `apps/berth/src-tauri/src/commands/widgets.rs` (command `bar_widget_action`), `apps/berth/src-tauri/build.rs` and `main.rs` (register it), `apps/berth/src-tauri/capabilities/panel.json` (`allow-bar-widget-action`, and its description)

**Interfaces:**
- Consumes: Tasks 2, 3, 5, 6, 7; `Core::mercedes_car`, `Core::mercedes_session`, `Core::set_mercedes_session` through `crate::app::Shared` as `sources/aircraft.rs` does.
- Produces:
  - In `Source`: `fn bar_action(&self, name: &str, payload: serde_json::Value) -> Result<serde_json::Value, String> { Err("no bar actions".into()) }` (doc: an action asked from the widget's entry in the top bar's menu, with no tile)
  - `#[tauri::command] async fn bar_widget_action(app: AppHandle, kind: String, name: String, payload: serde_json::Value) -> Result<serde_json::Value, String>` (like `widget_action`, `spawn_blocking`)
  - `pub fn wake()` in `sources/mercedes.rs`: ends the source's wait at once (static `Mutex<bool>` + `Condvar`)
  - `MercedesSource` handles action and bar action `preheat` with payload `{ "on": bool }`; answers `null`, or `Err` with the error codes joined
- Behaviour (spec « Relevé », « Préchauffage », « Cache disque »):
  - At start: read `last.json` if present and publish it once a tile or the bar wants it; no secret → publish `unset_view()`.
  - Loop while wanted and session `Active`: refresh the access token when less than 60 s remain (store a rotated refresh token); `CarSocket::connect` + `read_state` + `preheat_available` (once per process); publish `view(...)`; write `last.json`; wait `next_delay` or `wake()`. Read at once when a tile appears and the last reading is older than 5 min.
  - Refresh `Refused`: delete the secret, `set_mercedes_session(Refused)`, publish and cache `reauth(last view)`; no more reading until `wake()` after a new sign-in. `Throttled` → `Outcome::Throttled`. Anything else → keep the last view.
  - `preheat`: one `Mutex` held by both the loop and the action, so a reading and a command never overlap. Publish `preheat_override = Sending`; connect; send `start_preheat` / `stop_preheat` with the car's VIN and a new UUID; `Finished` → keep `Sending` until the state shows the asked value (60 s at most), then clear the override; `Failed` or `TimedOut` → `Failed` for 5 minutes or until the next click; publish after each change.
  - Sign-out (session `None`): delete `last.json`, publish `unset_view()`.

- [ ] **Step 1: Write the failing test** for the one pure piece, `fn preheat_shown(override_set_at: Option<(Preheat, Instant)>, now: Instant) -> Option<Preheat>` in the file: `Failed` set 4 min ago → `Some(Failed)`; set 6 min ago → `None`; `Sending` set 70 s ago → `None` (the 60 s cap).
- [ ] **Step 2–4:** build, implement, run as in Task 6 (filter `sources::`), clippy. The existing test in `sources/mod.rs` checks that every source's kind has a `packages/widgets/src/*/manifest.ts`: **do Task 10 before this task**, so that test passes here.
- [ ] **Step 5: Commit** `feat(app): read the Mercedes every 5 minutes and preheat on request`

---

### Task 9: Sign-in commands (app)

**Files:**
- Create: `apps/berth/src-tauri/src/commands/mercedes.rs`
- Modify: `apps/berth/src-tauri/src/commands/mod.rs`, `main.rs`, `build.rs`, `capabilities/settings.json` (`allow-mercedes-sign-in`, `allow-mercedes-sign-out`, `allow-set-mercedes-car`, and the description), `apps/berth/src/lib/ipc.ts`

**Interfaces:**
- Consumes: `MercedesHttp::sign_in`, `credentials::write/delete`, `Core::set_mercedes_account`, `Core::sign_out_mercedes`, `Core::set_mercedes_car`, `sources::mercedes::wake`.
- Produces:
  - `mercedes_sign_in(app, email: String, password: String) -> Result<(), String>`: `spawn_blocking` → `sign_in`; on success write the refresh token to `Berth/mercedes`, `set_mercedes_account`, `wake()`; on error return `SignInError::message()`. The password is moved into the blocking closure and dropped there.
  - `mercedes_sign_out(app) -> Result<(), Refusal>`: delete the secret, `sign_out_mercedes`, `wake()`
  - `set_mercedes_car(app, fin: String) -> Result<(), Refusal>`
  - In `ipc.ts`: `mercedesSignIn(email, password): Promise<void>`, `mercedesSignOut(): Promise<void>`, `setMercedesCar(fin): Promise<void>`, `barWidgetAction(kind, name, payload): Promise<unknown>`

- [ ] **Step 1–4:** build and clippy as in Task 6; `pnpm -r exec tsc --noEmit` — expected: PASS. (Behaviour is covered by Tasks 3, 4 and 12's tests and by the owner's release check.)
- [ ] **Step 5: Commit** `feat(app): sign in and out of Mercedes me from the settings`

---

### Task 10: The widget: parser, tile, preheat button, bar view (packages/widgets)

**Files:**
- Create: `packages/widgets/src/mercedes/manifest.ts`, `parse.ts`, `format.ts`, `Mercedes.tsx`, `PreheatButton.tsx`, `MercedesBar.tsx`, `parse.test.ts`, `format.test.ts`, `Mercedes.test.tsx`
- Modify: `packages/widgets/src/registry.ts` (one `entry`), `packages/widgets/src/menu.ts` (`WidgetSettingsPage` gains `"mercedes"`), `packages/widgets/src/types.ts` (optional `barMenu` on the manifest, see below), `packages/widgets/src/index.ts` (export `BarMenuEntry`)

**Interfaces:**
- Consumes: the view JSON of Task 2.
- Produces:
  - `type MercedesData` (the view, camelCase keys of Task 2) and `parseMercedes(raw: unknown): MercedesData | null`
  - In `types.ts`: `interface BarMenuEntry { label: string; action: string; payload?: unknown; disabled?: boolean }` and on `WidgetManifest<D>`: `barMenu?: (data: D) => BarMenuEntry[]` (TSDoc: entries shown first in the widget's top-bar menu; `action` reaches the source's `bar_action`)
  - `format.ts`: `ageText(measuredAt: number, now: Date): string` (« à l'instant » under 1 min, « il y a N min » under 60 min, else « il y a N h »), `isStale(measuredAt, now): boolean` (over 60 min), `kw(power: number): string` (« 10,4 kW »), `endLine(d): string` (« Pleine à 10:49 » or « Pleine demain à 10:49 »), `chargeLabel(charge): string | null` (charging « En charge », done « Charge terminée », paused « Charge en pause », plugged « Branchée », error « Erreur de charge », unplugged and null → null), `programLabel(program)` (« Standard », « Immédiat », « Domicile », « Travail », else « — »)
  - Manifest: `kind: "mercedes"`, `name: "Mercedes"`, `description: "La batterie et la charge de ta voiture électrique Mercedes."`, `source: () => "Service Mercedes me"`, `settingsPage: "mercedes"`, `sizes: ["small", "wide", "large"]`, `glyph` = the mockup's car path `M5 17h14M5 17v2h2v-2M17 17v2h2v-2M4 17v-4l2-5a2 2 0 0 1 1.9-1.3h8.2A2 2 0 0 1 18 8l2 5v4M4 13h16M8 15h.01M16 15h.01`, `Bar: MercedesBar`, `barHidden: () => false`, `barHint: "Batterie et charge de la voiture"`, `barMenu` (state `ready` and `preheatAvailable` only: `sending` → disabled « Envoi à la voiture… »; `on` → « Arrêter le préchauffage » `{on:false}`; `failed` → « Réessayer le préchauffage » `{on:true}`; else « Préchauffer » `{on:true}`; action `"preheat"`)
- Look: the mockup's « Les tuiles » and « Dans la barre du haut » sections, state by state: sizes and font sizes (34 / 40 / 56 px, 50 px at 100 % in the large tile), gauge heights 6 / 8 / 10 px, the limit tick under 100 %, colours (`--at-coral` for the gauge out of charge and while charging, `--warning` under 20 % when not charging and for a stale reading, `--success` for the gauge, bolt and label when done), no state label when unplugged, the large tile's two-column bottom, the 24 px preheat icon button with its four looks and French `title` / `aria-label` (« Préchauffer », « Envoi à la voiture… », « Préchauffage en cours. Cliquer pour l'arrêter », « La voiture n'a pas répondu. Cliquer pour réessayer »), the unset tile with « Se connecter… » (`actions.openWidgetSettings()`), and the `reauth` tile (last values, « Reconnecte-toi » in amber in place of the age, « Se connecter… » in the small size). The button calls `actions.send("preheat", { on })`, is a real `<button>`, and is absent in `unset` and `reauth` and when `preheatAvailable` is false.

- [ ] **Step 1: Write the failing tests**: `parse.test.ts` (a full charging view parses; a wrong `charge` value → null; `unset` minimal parses), `format.test.ts` (each function above with the exact strings), `Mercedes.test.tsx` (each size × the mockup's states charging / done / unplugged / stale / unset / reauth renders its strings: e.g. small charging shows « 72 % », « En charge », « Pleine à 10:49 »; unplugged shows no « Débranchée » and shows « 298 km »; done label carries `color: var(--success)`; the preheat button's `aria-label` per preheat value and a click calls `send("preheat", { on: true })`; no button in `reauth`), and `barMenu` returns the four variants.
- [ ] **Step 2: Run** `pnpm --filter @berth/widgets test` — expected: FAIL.
- [ ] **Step 3: Implement.** TSDoc on every export.
- [ ] **Step 4: Run** `pnpm --filter @berth/widgets test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .` — expected: PASS (the registry contract test renders the unset state for every size).
- [ ] **Step 5: Commit** `feat(widgets): the Mercedes tile, its preheat button and its bar view`

---

### Task 11: Widget entries in the top bar's menu (apps/berth views)

**Files:**
- Modify: `apps/berth/src/views/bar/menus/BarWidgetMenu.tsx`, `apps/berth/src/views/panel/content.tsx` (pass `data`), `apps/berth/src/views/panel/PanelBarWidget.test.tsx`, `docs/widgets.md` (the `barMenu` row in the manifest table, and « Actions from the widget to its source » gains the bar case)

**Interfaces:**
- Consumes: `BarMenuEntry`, `manifest.barMenu`, `intents.barWidgetAction` (Task 9).
- Produces: `BarWidgetMenu` gains prop `data: unknown`; when `manifest.barMenu` exists it renders its entries right after the header rule, then a `MenuRule`, then the existing entries. An entry is a `MenuItem` (disabled ones with `aria-disabled`); selecting one closes the menu and sends `barWidgetAction(widget, entry.action, entry.payload)`. A `select` or `barMenu` that throws shows no entries.

- [ ] **Step 1: Write the failing tests** in `PanelBarWidget.test.tsx`: a fake manifest with `barMenu` → its labels appear before « Réglages du widget… »; clicking one calls `barWidgetAction("fake", "preheat", { on: true })`; a disabled entry does not call it; a manifest without `barMenu` renders exactly as before.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test` — expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, `pnpm -r exec tsc --noEmit` — expected: PASS.
- [ ] **Step 5: Commit** `feat(bar): let a widget add its own entries to its top-bar menu`

---

### Task 12: The « Mercedes » settings section (apps/berth views)

**Files:**
- Create: `apps/berth/src/views/settings/pages/Mercedes.tsx`, `Mercedes.test.tsx`
- Modify: `apps/berth/src/views/settings/pages/Widgets.tsx`, `apps/berth/src/views/settings/jump.ts` (`"mercedes"` in `PAGES`, `SECTIONS`, `WidgetSection`), `apps/berth/src/views/settings/parts.ts` (entry: page `mercedes`, label « Mercedes », the car glyph, keywords « mercedes voiture batterie charge préchauffage eqa compte », `configuration: true`)

**Interfaces:**
- Consumes: `snapshot.settings.mercedes` (Task 4), `snapshot.widgets.mercedes` (for the reading's age), `mercedesSignIn`, `mercedesSignOut`, `setMercedesCar` (Task 9).
- Look and strings: the mockup's « Réglages, page Widgets » section, both groups, with the existing settings classes (`berth-group`, `berth-row`, `berth-field`, `berth-small`…). Session `none`: the form. Session `refused`: the form with the e-mail filled and, above it, in amber, « Mercedes a refusé la connexion enregistrée. Reconnecte-toi. ». Session `active`: « Compte Mercedes me » with `email · car name` and « Se déconnecter »; « Relevé » with « Toutes les 5 minutes, tant qu'une tuile est affichée. » and the age; with two cars or more, a « Voiture » row with a segmented choice. Submit shows « Connexion… » disabled; an error shows the returned message in the danger tone under the fields. The password lives in a ref or local state that is emptied as soon as the call returns, success or not.

- [ ] **Step 1: Write the failing tests** in `Mercedes.test.tsx`: `shows_form_when_signed_out`, `submit_calls_sign_in_and_clears_password` (the password field is empty after the call resolves and after it rejects), `shows_error_message` (a rejection « E-mail ou mot de passe refusé. » is displayed), `shows_refused_warning` (session `refused`: the warning and the e-mail prefilled), `shows_account_when_active` (« prenom@exemple.be · EQA 250+ », « Se déconnecter » calls `mercedesSignOut`), `car_row_only_with_two_cars`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test` — expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .` — expected: PASS.
- [ ] **Step 5: Commit** `feat(settings): sign in to Mercedes me from the Widgets page`

---

### Task 13: Renders and comparison with the mockup

**Files:**
- Modify: `tools/render/shot.cjs` (states for `mercedes`: `charging` default, `done`, `unplugged`, `stale`, `unset`, `reauth`, `preheat-on`, `preheat-sending`, `preheat-failed`, with the mockup's values: EQA 250+, 72 %, 10,4 kW, 10:49, 298 km, limit 100 / 80, program work), and its usage comment; `tools/render/settings.cjs` and `tools/render/bar.cjs` / `menu.cjs` if they need a `mercedes` state for the settings section and the bar menu

- [ ] **Step 1:** Build the app (`pnpm --filter @berth/app build`) and render, in `dark` and `light`, each tile state at sizes small, wide, large; the bar view and its open menu; the settings section in `none`, error, `active`, `refused`.
- [ ] **Step 2:** Open `docs/mockups/berth-mercedes.html` in Playwright, set the same states with its controls, and screenshot the same views.
- [ ] **Step 3:** Put each pair side by side and list every gap in layout, font size, colour or wording. Fix the gaps in the owning task's files; re-render until none is left, or list the ones kept on purpose with the reason.
- [ ] **Step 4: Run** the full gate available from WSL: `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, the `cargo xwin` clippy and test runs of Tasks 5–6, `cargo deny check`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm -r test` — expected: all PASS.
- [ ] **Step 5: Commit** `test(render): Mercedes states for the render tool` and attach the side-by-side renders to the PR, with the release checklist from the spec (« Recette par le propriétaire »).
