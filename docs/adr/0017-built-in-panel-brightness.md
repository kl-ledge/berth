# 0017 — Built-in panel brightness through WMI

Status: written. Measured on one laptop. Extends ADR 0008, which left laptop panels out because the machine of the time had none.

## Context

The Luminosité module only spoke DDC/CI (`dxva2`). On a ThinkPad X1 2-in-1 Gen 9 with two external screens, all three showed « Indisponible sur cet écran ». Measured on 2026-12-16, from an ordinary (not elevated) process:

- **Built-in panel (Intel Graphics).** `GetMonitorBrightness` fails with `0xC0262589` after about 70 ms. `SetMonitorBrightness` returns success and changes nothing. WMI (`root\wmi`) reads the level in about 35 ms and sets it in 30 to 40 ms; the new level is read back at once.
- **Two AOC Q27G4 on a USB display adapter (SMI770).** Every DDC/CI call fails with `ERROR_NOT_SUPPORTED` (`0x32`) in about 1 ms, and WMI does not list them. The adapter's driver does not pass DDC/CI on.

## Decision

- **WMI for the screens DDC/CI does not reach.** `brightness/panel.rs` reads `WmiMonitorBrightness` and calls `WmiSetBrightness` on `WmiMonitorBrightnessMethods`, on the same brightness thread. The WMI instance is matched with the monitor's interface path: both hold the same device path.
- **A read tries DDC/CI, then WMI; a write goes the way the last reading came.** A write cannot try DDC/CI and fall back, since the failure is not reported.
- **The range is 0 to 100.** WMI's levels are percentages. The list of levels a panel supports is not read.
- **WMI security is set on each proxy** (`CoSetProxyBlanket`), not with `CoInitializeSecurity`, which is process-wide and belongs to the application.

## Consequences

- External screens that speak DDC/CI are read and set as before, with no added call.
- A screen that answers neither way costs one more WMI query (about 35 ms, on the brightness thread) at each reading, and still shows « Indisponible sur cet écran ».
- A level changed with the keyboard while the panel is open shows at its next opening, as for external screens.
- To measure: a panel with few levels (older laptops), and two built-in panels.
