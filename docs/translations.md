# Contributing translations

ControllerToMouse keeps all UI panel labels, tray menu items, tooltips, and error messages in TOML files under `locales/`. English (`locales/en.toml`) is the reference file, and Bulgarian (`bg`), Czech (`cs`), German (`de`), Greek (`el`), Spanish (`es`), French (`fr`), Hungarian (`hu`), Lithuanian (`lt`), Dutch (`nl`), Polish (`pl`), Portuguese (`pt`), Swedish (`sv`), Turkish (`tr`), and Ukrainian (`uk`) are bundled.

## Add a new language

1. Duplicate [`locales/en.toml`](../locales/en.toml) as `locales/<code>.toml` (for example `locales/it.toml`, `locales/pt.toml`, or `locales/ja.toml`).
2. Translate only the string values. Keep every section header (`[home]`, `[tray]`, etc.), key name, and placeholder (`{count}`, `{combo}`, `{pps}`, `{dz}`, `{curve}`, `{tps}`, `{scale}`, `{pct}`, `{err}`) unchanged.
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

## Guidelines

- Use sentence case (capitalize only the first word and proper nouns).
- Prefer plain everyday words over hardware jargon.
- Keep button labels short so quick-select pills fit on one line.
