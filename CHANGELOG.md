# Changelog

All notable changes to ControllerToMouse are documented in this file.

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
