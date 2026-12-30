# Changelog

All notable changes to ControllerToMouse are documented in this file.

## [0.3.3] - 2026-12-30

### Fixed
- Reserved action button space first in the error banner so long localized messages wrap cleanly inside the remaining width without clipping or pushing the button off-screen at normal or minimum window sizes.
- Added a dedicated empty-config warning message across all 15 bundled languages that does not mention a backup file when `config.toml` is empty or whitespace-only.
- Pinned the Rust toolchain to `1.101.0` via `rust-toolchain.toml` and aligned GitHub Actions CI and Release workflows to the same toolchain version.
- Split unit tests and Clippy into separate steps in `release.yml` so test failures cannot be masked by a passing Clippy run.

## [0.3.2] - 2026-12-29

### Fixed
- Made `config.toml` saves atomic via a sibling temporary file, `sync_all`, and rename so sudden power loss cannot leave a truncated empty file.
- Empty or whitespace-only `config.toml` files now raise a parse warning instead of silently resetting to English defaults, while keeping any existing `config.toml.bak` intact.
- Resuming from the system tray while no controller is connected now shows the disconnected OSD message and styling instead of "Mouse on", with dynamic width sizing for longer localized labels.
- Replaced GDI `Ellipse` with 4x4 supersampled anti-aliased rendering for the OSD status dot and switched OSD fonts from `CLEARTYPE_QUALITY` to `ANTIALIASED_QUALITY` to eliminate color fringing.
- Mentioned `config.toml.bak` in the parse error message across all 15 bundled languages and in `README.md`.
- Declared `rust-version = "1.92"` in `Cargo.toml` to match the documented minimum Rust version.

## [0.3.1] - 2026-12-29

### Fixed
- Widened the multi-button toggle chord window from `65 ms` to `300 ms` so `LB + RB` and `Start + Back` toggles do not leak unintended clicks even with staggered presses.
- Added a `250 ms` stale-state reset when a Raw Input HID controller sends unparseable reports, preventing stuck sticks or buttons without affecting quiet idle controllers.
- Displayed config save error banners on all detail pages, not only on the Home screen.
- Added raw-byte loading for non-UTF-8 (ANSI) `config.toml` files: raw bytes are backed up to `config.toml.bak`, settings are recovered via lossy UTF-8 decoding, and saving refuses to overwrite a broken file if backup creation fails.
- Replaced title-based `FindWindowW` lookup with direct `raw-window-handle` HWND retrieval from `eframe::Frame` so window styling never targets another window with the same title.

### Feedback wanted
- PlayStation (DualSense / DualShock 4) testing is welcome: if you have a DualSense or DS4 controller, please try gradual `L2`/`R2` speed scaling and Bluetooth mode and share how it behaves in GitHub Issues.

## [0.3.0] - 2026-12-29

### Added
- Native Windows corner OSD notification toast showing active/paused status when toggling mouse mode (click-through, no focus stealing, optional toggle in Bindings settings across all 15 languages).
- Optional hold-to-toggle duration (`Instant`, `0.5s`, `1s`, `1.5s`) to prevent accidental toggles while playing games.
- Regression test suite covering UI slider persistence, Sony/Nintendo/generic HID report parsing, combo click suppression, config backup/recovery, Windows startup path matching, and worker loop error reporting.

### Fixed
- Eliminated continuous `config.toml` writes while viewing detail pages caused by floating-point slider rounding.
- Fixed PlayStation (DualSense / DualShock 4) `L2`/`R2` analog trigger scaling so digital trigger switches no longer override analog pull depth.
- Prevented `LB + RB` and `Start + Back` toggle shortcuts from leaking unintended clicks on press or staggered release.
- Automatic backup to `config.toml.bak` and language preservation when a syntax error occurs in `config.toml`.
- Hiding the window via the titlebar `X` button or minimizing now properly pauses background 30 Hz UI telemetry repaints.
- Ignored non-gamepad auxiliary HID reports so multi-report controllers do not momentarily drop held buttons.
- `--probe` now enumerates and inspects Raw Input HID controllers alongside XInput.
- Surfaced `config.toml` save errors in the settings panel error banner.
- System tray Pause/Resume label now updates accurately even when no controller is connected.
- Windows startup toggle now verifies that the registered command matches the current executable path.
- Unified Turkish percentage formatting (`%45`) across all settings pages.
- Manual `workflow_dispatch` releases now check out the requested release tag instead of the selected branch.

## [0.2.0] - 2026-12-29

### Added
- Embedded multi-resolution application icon, Windows file metadata, and PerMonitorV2 `asInvoker` manifest into `ControllerToMouse.exe`.
- Automated GitHub Actions CI (`ci.yml`) running locale validation, unit tests, Clippy, and Windows x64 release builds.
- Automated GitHub Releases workflow (`release.yml`) publishing standalone `ControllerToMouse.exe`, a portable `.zip` bundle with pre-generated `config.toml`, `SHA256SUMS.txt`, and GitHub build provenance attestations.
- `--version` (`-V`) and `--write-default-config <path>` CLI flags.
- Offline version summary and Releases link in the System settings page across all 15 bundled languages.
- Added 10 bundled translations: Bulgarian, Czech, Dutch, Greek, Hungarian, Lithuanian, Polish, Portuguese, Swedish, and Ukrainian (15 languages total).

### Changed
- Updated README to put direct Windows Release downloads first and added guidelines for contributing community README translations.

## [0.1.0] - 2026-12-29

### Added
- Background controller-to-mouse engine for Windows using XInput and Windows Raw Input (`RIDEV_INPUTSINK`) with `SendInput`.
- Smooth left-stick cursor movement with radial deadzone, response curve, fractional pixel accumulation, and continuous `LT`/`L2` precision slowdown and `RT`/`R2` speedup.
- Right-stick vertical and horizontal scrolling with `LT`/`L2` slowdown and optional natural scroll.
- Remappable face buttons, bumpers, and repeating D-pad arrows, plus `L3 + R3` toggle with XInput rumble confirmation.
- Dark system-tray settings panel with live stick and trigger gauges, Windows startup option, portable or `%APPDATA%` `config.toml`, and initial 5 languages (English, German, Spanish, French, Turkish).
