# 0008 — Control center

Status: accepted (lot 4). Views checked on renders against the mockups; Windows behaviour measured on the bench on 2026-12-07 (`docs/recette/lot-4.md`). Replaces the section « The status group opens Settings pages » of ADR 0005.

> Amended on 2026-12-16: liquid glass was removed and the surface now derives from the « Transparence » slider (ADR 0004, « Revision »). The liquid passages below are the record of that time.

> Captures cited here (`docs/screens/`, `docs/recette/captures/`) stay on the owner's machine, out of git.

## Context

Lot 2 left the status group of the top bar as three buttons, each opening a Windows Settings page (ADR 0005, decision 5 of lot 2), « until lot 4's control center ». The mockups (`docs/mockups/berth-proto.dc.html` and `berth-proto-clair.dc.html`, block `openCc`) draw that control center: a 364 px panel under the bar on the right, with Réseau and Bluetooth, Mode sombre and Ne pas déranger, a Son module (output, volume, two links) and a Luminosité module.

Windows exposes only some of these settings through a public API:

- volume and mute: Core Audio (`IAudioEndpointVolume`), documented;
- the list of outputs: `IMMDeviceEnumerator`, documented; choosing the default output has no public API;
- Bluetooth: `Windows.Devices.Radios`, documented, gated by an access request;
- dark mode: the values `AppsUseLightTheme` and `SystemUsesLightTheme` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, which Settings writes; not an API, but stable since Windows 10;
- do not disturb: no API; Windows keeps the state in WNF;
- brightness of an external screen: the monitor configuration API (`dxva2`), which speaks DDC/CI, documented but slow and only as good as the screen's firmware.

Measures on the owner's machine (lot 4, task 1, `crates/berth-shell/examples/probe/control.rs`, 2026-12-07): 10 active outputs with long names (SteelSeries Sonar alone makes several), enumeration in 2 ms; Bluetooth radio present, access `Allowed`; theme read from `Personalize`; the WNF quiet-hours state readable; two screens answering DDC/CI with min 0 and max 100, about 60 ms per read or write.

## Decision

- **Where the panel lives.** The panel is drawn in the bar window itself, like the bar's menus (lot 2): while it is open the bar window grows by `PANEL_HEIGHT` (`berth-core::bar`, now 560 logical pixels, up from 480: the panel is about 344 px, plus the output list, five rows visible then scrolling). No new window, no new z-order or focus rules. The status group is one button, « Centre de contrôle », with `aria-haspopup="dialog"`; the panel is a non-modal `role="dialog"` (it holds sliders, so it is no menu): Escape or a press outside closes it, Tab cycles inside. The command `open_status_settings` and `SettingsPage::Battery` are gone.
- **The panel follows Surfaces like the bar's other panels** (R19, ADR 0004, « Lot 2: the top bar »). It is drawn in the bar window, which drops its acrylic while any panel is open (`bar::panel::wears_glass`), as DWM's glass would frost the whole grown rectangle. So: opaque, the card; translucent, the same opaque card; liquid glass, the liquid dress (135° sheen, white border at 26 %, light top edge; in light the border takes the theme's line) on a full base. The material is the menus' own, `.berth-panel` in `views/bar/bar.css`, which the panel wears next to its shape (`.berth-cc`). A see-through panel would need its own window.
- **Default output: `IPolicyConfig`** (`crates/berth-shell/src/status/policy.rs`), undocumented: interface `f8679f50-850a-41cf-9c72-430f290290c8` (`IPolicyConfigWin7`), coclass `PolicyConfigClient` `870af99c-171d-4f9e-af0d-e63df40c2bc9`, `SetDefaultEndpoint` for the three roles (console, multimedia, communications). Identifiers from EarTrumpet (<https://github.com/File-New-Project/EarTrumpet/blob/master/EarTrumpet/Interop/MMDeviceAPI/IPolicyConfig.cs>), which SoundSwitch also relies on. A failure is logged; the list shows what Windows reports, never the choice.
- **Do not disturb is read only**, from the WNF state `WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED` (`0x0D83063EA3BF1C75`, 0 = off, 1 = priority only, 2 = alarms only; <https://gist.github.com/riverar/980120d7e3a13ed8b1d665cf974c8e31>) through `NtQueryWnfStateData` in `ntdll` (`status/quiet.rs`), polled every five seconds since Windows announces nothing. Task 1 measured that writing the state is accepted and read back, but the Settings switch stays « Désactivé »: the write changes no real setting. So the chip shows the state read (« Activé », « Désactivé », « Inconnu ») and opens `ms-settings:notifications`. It deliberately differs from the mockup, which draws it as a switch; it carries no `aria-pressed`.
- **Bluetooth** through `Windows.Devices.Radios` (`status/radio.rs`), read and switched on the status thread. No radio or access denied: the chip is disabled, « Indisponible ». A refused write is logged; the chip reads the state again, so it shows the truth.
- **Dark mode** (`status/theme.rs`): write `AppsUseLightTheme` and `SystemUsesLightTheme` together, as Settings does, then broadcast `WM_SETTINGCHANGE` with « ImmersiveColorSet » through `SendMessageTimeoutW(HWND_BROADCAST, …, SMTO_ABORTIFHUNG)` from a short thread of its own, so a hung window never blocks the status thread or the exit. The broadcast goes out even when the second write fails. Berth's views follow `prefers-color-scheme`.
- **Brightness over DDC/CI** (`berth-shell::brightness`): `dxva2` calls block ~60 ms each, so a single thread, `berth-shell-brightness`, runs them in order from a queue where the latest write per screen wins; the caller never waits, and only the last value of a drag reaches the screen. A screen is read at start, at every monitor change and at each opening of the panel, and again after each write. The panel shows the brightness of the screen whose bar opened it (`index.html?view=bar&monitor=<id>`); a screen that does not answer shows « Indisponible sur cet écran » and a disabled slider. Laptop panels (WMI) are not covered; the machine has none. (Covered since ADR 0017.)
- **Network** is not switched from the bar: the chip opens `ms-settings:network-status`. No Wi-Fi name: reading the SSID needs the location permission since Windows 11 24H2.
- **Links.** « Mélangeur de volume » opens `ms-settings:apps-volume` and « Paramètres du son » `ms-settings:sound`, always shown, even without any output.

## Consequences

- A Windows build may change `IPolicyConfig`'s vtable or the WNF state id. The output switch then fails and is logged; the do-not-disturb chip reads « Inconnu ». Nothing else breaks.
- Do not disturb costs one more click than the mockup; « Activé » has not been measured, since that would mean switching the owner's real setting.
- Dark mode reaches an application only if it listens to `WM_SETTINGCHANGE`; others keep their theme until they restart.
- Moving the brightness slider sends DDC/CI writes to a real screen, at most about one per 60 ms during a drag (the latest-wins queue); the bench writes only the value already set.
- The transparent area under the open bar window is 80 px taller than in lot 2.
- The views were compared with the mockups on renders (`tools/render/bar.cjs`, `tools/render/mockup-cc.cjs`, captures in `docs/recette/captures/lot-4/render-*.png`): the panel's box and its modules measure the same as the mockup's (364 × 344 px closed, 444 with three outputs). Two differences are intended: the do-not-disturb chip has a state line (above), and the mixer link keeps its 14 px pictogram, which the mockup squeezes to nothing in its narrow column.
- Under each surface, in both themes, the panel was rendered next to the bar's menus (`node tools/render/bar.cjs <dir> <theme> <surface>`, captures `render-cc-<surface>-<theme>.png`): same base, same liquid dress. Sharing the material left the menus' and the tray list's renders byte-identical.
