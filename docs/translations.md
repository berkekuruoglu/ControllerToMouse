# Contributing translations

ControllerToMouse keeps all UI panel labels, tray menu items, tooltips, and error messages in TOML files under `locales/`. English (`locales/en.toml`) is the reference file, and Bulgarian (`bg`), Czech (`cs`), German (`de`), Greek (`el`), Spanish (`es`), French (`fr`), Hungarian (`hu`), Lithuanian (`lt`), Dutch (`nl`), Polish (`pl`), Portuguese (`pt`), Swedish (`sv`), Turkish (`tr`), and Ukrainian (`uk`) are bundled.

## Add a new language

1. Duplicate [`locales/en.toml`](../locales/en.toml) as `locales/<code>.toml` (for example `locales/it.toml`, `locales/ja.toml`, or `locales/ko.toml`).
2. Translate only the string values. Keep every section header (`[home]`, `[tray]`, etc.), key name, and placeholder (`{count}`, `{combo}`, `{pps}`, `{dz}`, `{curve}`, `{tps}`, `{scale}`, `{pct}`, `{err}`, `{version}`, `{sec}`) unchanged.
3. Register the language in [`src/i18n.rs`](../src/i18n.rs):
   - Add a variant to `enum Language` (for example `It`).
   - Add it to `Language::ALL`, `Language::from_code`, `Language::native_name` (in its native name, like `"Italiano"`), and `strings()` with `include_str!("../locales/it.toml")`.
4. Verify that everything parses and fits cleanly:
   ```powershell
   cargo test
   cargo run -- --demo active --lang it
   cargo run -- --demo active --lang it --size 600x480
   ```
5. Open a pull request with the new `locales/<code>.toml` file and the update to `src/i18n.rs`.

## Translate the README

Translated versions of the README are also welcome:

1. Copy [`README.md`](../README.md) to `docs/readme/README.<code>.md` (for example `docs/readme/README.de.md` or `docs/readme/README.tr.md`).
2. Update relative links and image paths so they resolve from `docs/readme/` (for example `../../.github/assets/hero-dark.png` and `../../LICENSE`).
3. Open a pull request with the translated file.

## Guidelines

- Use sentence case (capitalize only the first word and proper nouns).
- Prefer plain everyday words over hardware jargon.
- Keep button labels short so quick-select pills fit on one line.
