# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0 · Laste ĝisdatigita: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Denaska Rust-redaktilo de spektrogramoj kun kromprogramoj por brudredukto kaj voĉdetekto.

Trade-free: sen spurado, sen reklamoj, sen kontoj, funkcias senrete.

## Stato

Alfa: la deponejo enhavas la strukturon, la datumskemon aŭ la unuajn ekzemplojn kaj la gvidilojn por kontribuantoj. La suba amplekso estas la plano, ne tio, kio funkcias hodiaŭ.

## Planita amplekso

- Ŝargilo de WAV (hound), STFT kun Hann-fenestro (rustfft) provita per sinusa ondo, kaj inversa STFT kun overlap-add kaj perfekta rekonstruo.
- Bildigo de spektrogramo en PNG el la CLI.
- Kromprogramoj: brudforigo per spektra subtraho kaj energi-bazita detektilo de voĉa aktiveco, kun la ABI de kromprogramoj (trait-objekto aŭ WASM) specifita en `docs/plugins.md`.
- Elekto per CLI (`--select t0-t1,f0-f1 --delete`) por tempo–frekvencaj regionoj.
- Enigo de FLAC kaj MP3 per symphonia, kaj plurplatforma CI (Windows, macOS, Linux).

Nenio el tio estas ankoraŭ realigita: ĉiu punkto estas preta tasko en `ISSUES_GOOD_FIRST.md`.

## Kontribuu en 5 minutoj

1. Forku ĉi tiun deponejon.
2. Kopiu `data/plugins/example.json` en `data/plugins/` kaj redaktu ĝin.
3. Rulu `python scripts/validate.py`.
4. Malfermu pull request — datumaj kontribuoj ne postulas programadon.

## Bonaj unuaj taskoj

Vidu `ISSUES_GOOD_FIRST.md` por pretaj taskoj.

## Licenco

Kodo: MIT. Kontribuitaj datumoj: indiku ilian fonton; ili estas eldonitaj sub la sama licenco, krom se la dosiero diras alie.

## Subteno

Se ĉi tiu projekto utilas, vi povas [aĉeti al mi kafon](https://buymeacoffee.com/echo.of.the.strings).

## Kontribuantoj

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Aldonu vin per `@all-contributors please add @you for data` en via pull request.
