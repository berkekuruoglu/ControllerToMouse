<p align="center"><picture><img src=".github/assets/icon.png" width="84" alt="ControllerToMouse cursor icon"></picture></p>

<h1 align="center">ControllerToMouse</h1>

<p align="center">Turns any Xbox, PlayStation, or USB game controller into a Windows mouse with live trigger speed scaling.</p>

<p align="center">
  <a href="https://github.com/berkekuruoglu/ControllerToMouse/releases/latest"><b>Download</b></a> |
  <a href="#default-controls">Controls</a> |
  <a href="docs/translations.md">Translations</a> |
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.png">
    <img src=".github/assets/hero-light.png" width="840" alt="ControllerToMouse settings window showing active mouse control, live cursor speed bar with deadzone threshold, and speed presets">
  </picture>
</p>

## Why and status

Using a Windows PC from a couch or away from a desk usually means keeping Steam open or installing bulky controller suites. ControllerToMouse runs as a single 6.4 MB Windows executable in the system tray with no Steam dependency, no background service, no network requests, and no admin prompt.

Status: Beta, ready for daily desktop use on Windows.

## Download

Grab the latest Windows x64 build from [GitHub Releases](https://github.com/berkekuruoglu/ControllerToMouse/releases/latest):

- `ControllerToMouse.exe`: double-click to run; stores settings in `%APPDATA%\ControllerToMouse\config.toml`.
- `ControllerToMouse-*-windows-x64-portable.zip`: extract anywhere; ships with `config.toml` next to the executable so all settings stay in that folder.
- `SHA256SUMS.txt`: SHA-256 checksums for verifying downloads.

If `config.toml` has a syntax or encoding error, the app saves a copy to `config.toml.bak` next to it before falling back to defaults.

When the window opens with a green **Active** indicator, move the left stick and the cursor should follow immediately. Closing the window hides it to the system tray; click the tray icon to open it again.

Optional command-line flags:

```powershell
.\ControllerToMouse.exe --minimized   # start hidden in the system tray
.\ControllerToMouse.exe --probe       # inspect connected controllers in a terminal
.\ControllerToMouse.exe --version     # print app version
```

## What it does

- Moves the cursor with the left stick using a radial deadzone, a power response curve, and sub-pixel remainder tracking so slow movements stay smooth.
- Adjusts speed continuously with the triggers: holding `LT` / `L2` slows both cursor motion and scrolling down to 28%, and holding `RT` / `R2` speeds the cursor up to 2.35x.
- Scrolls vertically and horizontally with the right stick, with an option for natural scrolling.
- Maps face buttons, bumpers, and D-pad to mouse clicks, browser back/forward, `Enter`, `Esc`, and repeating arrow keys.
- Toggles on or off anytime with `L3 + R3` (instant or optional 0.5s-1.5s hold to prevent accidental toggles in games), with a brief corner status notification and XInput rumble feedback.
- Stays active across desktop and fullscreen windows until you explicitly pause it.
- Releases any held mouse or keyboard button on pause, disconnect, or exit so inputs never get stuck.
- Includes a dark tray settings panel with live stick and trigger meters, instant config saving, and live language switching across 15 languages.

## Before you start

- Windows only (Windows 10 and 11, x64). It relies on XInput, Windows Raw Input, and `SendInput`, so Linux and macOS are not supported.
- Makes zero network requests. Clicking the Releases button inside the panel only opens your browser.
- Runs without administrator rights so it can start quietly with no UAC prompt. Because of Windows UIPI rules, it cannot click inside elevated windows (such as Task Manager or installers) unless you launch it as Administrator.
- Release binaries are built automatically by GitHub Actions without a paid Authenticode certificate, so Windows Defender SmartScreen may warn on first run. You can verify the binary against `SHA256SUMS.txt`, verify its GitHub build provenance with `gh attestation verify ControllerToMouse.exe --owner berkekuruoglu`, or build from source below.
- Verified live on an Xbox 360-compatible XInput controller. PlayStation (DualSense / DualShock 4), Nintendo Switch Pro, and generic USB HID controllers are read in the background through Windows Raw Input (`RIDEV_INPUTSINK`) without rumble; feedback from testing on other controllers is welcome.

## Default controls

| Input | Default action | Notes |
| --- | --- | --- |
| Left stick | Move cursor | Radial deadzone `14%`, curve `2.1` |
| Right stick | Vertical and horizontal scroll | Deadzone `18%`, curve `1.8` |
| `LT` / `L2` | Precision slow mode | Smoothly slows cursor and scrolling |
| `RT` / `R2` | Fast mode | Smoothly speeds up cursor |
| `A` / `B` / `X` | Left / Right / Middle click | Hold `A` to drag and drop |
| `Y` / `Back` | `Enter` / `Esc` | Remappable in the panel or `config.toml` |
| `LB` / `RB` | Browser back / forward | Sends `XBUTTON1` / `XBUTTON2` |
| D-pad | Arrow keys | Repeats after `340 ms` when held |
| `L3 + R3` | Toggle mouse mode | Pause or resume anytime with rumble feedback |

## Build from source

Requires Windows 10 or 11 and [Rust](https://www.rust-lang.org/tools/install) 1.92 or newer (tested with Rust 1.94.1).

```powershell
cargo build --release
.\target\release\ControllerToMouse.exe
```

Run the unit tests and linter:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
```

## Translations

English is the default language, with Bulgarian ([`locales/bg.toml`](locales/bg.toml)), Czech ([`locales/cs.toml`](locales/cs.toml)), German ([`locales/de.toml`](locales/de.toml)), Greek ([`locales/el.toml`](locales/el.toml)), Spanish ([`locales/es.toml`](locales/es.toml)), French ([`locales/fr.toml`](locales/fr.toml)), Hungarian ([`locales/hu.toml`](locales/hu.toml)), Lithuanian ([`locales/lt.toml`](locales/lt.toml)), Dutch ([`locales/nl.toml`](locales/nl.toml)), Polish ([`locales/pl.toml`](locales/pl.toml)), Portuguese ([`locales/pt.toml`](locales/pt.toml)), Swedish ([`locales/sv.toml`](locales/sv.toml)), Turkish ([`locales/tr.toml`](locales/tr.toml)), and Ukrainian ([`locales/uk.toml`](locales/uk.toml)) included. Every UI and tray string lives in a TOML file under [`locales/`](locales/en.toml).

To add another app language or contribute a translated README in your language, follow [`docs/translations.md`](docs/translations.md).

## License

Licensed under the [MIT License](LICENSE).
