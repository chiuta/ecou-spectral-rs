# Ecou Spectral (Rust)

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Version: 0.1.1 · Last updated: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> A native Rust spectrogram editor with plugins for noise reduction and voice detection.

Trade-free: no tracking, no ads, no accounts, works offline.

The new-version check is manual only: `cargo run -- check-update` contacts api.github.com, which sees your IP address; it never runs by itself and downloads or installs nothing (it needs `curl`).

## Status

Alpha: the repository holds the structure, the data schema or the first examples and the contribution guides. The scope below is the plan, not what works today.

## Planned scope

- A WAV loader (hound), an STFT with a Hann window (rustfft) tested against a sine wave, and an inverse STFT with overlap-add and perfect reconstruction.
- Spectrogram rendering to PNG from the CLI.
- Plugins: spectral-subtraction denoising and an energy-based voice-activity detector, with the plugin ABI (trait object or WASM) specified in `docs/plugins.md`.
- A CLI selection (`--select t0-t1,f0-f1 --delete`) for time–frequency regions.
- FLAC and MP3 input via symphonia, and cross-platform CI (Windows, macOS, Linux).

None of this is implemented yet: each item is a ready-made task in `ISSUES_GOOD_FIRST.md`.

## Contribute in 5 minutes

1. Fork this repository.
2. Copy `data/plugins/example.json` into `data/plugins/` and edit it.
3. Run `python scripts/validate.py`.
4. Open a pull request — data contributions need no coding.

## Good first issues

See `ISSUES_GOOD_FIRST.md` for ready-made tasks.

## License

Code: Apache-2.0. Contributed data: state its source; it is released under the same licence unless the file says otherwise.

## Support

If this project is useful, you can [buy me a coffee](https://buymeacoffee.com/echo.of.the.strings).

## Contributors

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Add yourself with `@all-contributors please add @you for data` in your pull request.

## Calitate și securitate

Verificări rulate local (18 dec. 2026):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings și cargo test --workspace: ok.
- `cargo audit`: nerulat (nu este instalat în mediul de verificare); dependențele sunt urmărite prin Dependabot.
- Pagina web (`index.html`): scoruri Lighthouse 12.8.2 măsurate la 18 dec. 2026 pe un server local, fără compresie, cu emulare mobilă și rețea 4G încetinită: performanță 97, accesibilitate 100, bune practici 100, SEO 92. Dialogul „Calitate și securitate” se deschide cu `index.html?calitate` sau `#calitate` și arată aceste scoruri împreună cu verificări făcute chiar în browserul tău.
- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).
