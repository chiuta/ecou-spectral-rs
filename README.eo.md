# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versio: 0.1.1 · Laste ĝisdatigite: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Denaska redaktilo de spektrogramoj en Rust kun kromprogramoj por bruoredukto kaj voĉdetektado.

Trade-free: sen spurado, sen reklamoj, sen kontoj, funkcias senrete.

La kontrolo pri nova versio estas nur mana: `cargo run -- check-update` kontaktas api.github.com, kiu vidas vian IP-adreson; ĝi neniam ruliĝas memstare kaj nenion elŝutas aŭ instalas (ĝi bezonas `curl`).

## Stato

Alfa: la deponejo enhavas la strukturon, la datumskemon aŭ la unuajn ekzemplojn kaj la gvidilojn pri kontribuado. La amplekso malsupre estas la plano, ne tio, kio funkcias hodiaŭ.

## Planita amplekso

- WAV-ŝargilo (hound), STFT kun Hann-fenestro (rustfft) provita per sinusa ondo, kaj inversa STFT kun overlap-add kaj perfekta rekonstruo.
- Bildigo de spektrogramo kiel PNG el la komandlinio.
- Kromprogramoj: bruoforigo per spektra subtraho kaj energi-bazita detektilo de voĉa aktiveco, kun la ABI de kromprogramoj (trait object aŭ WASM) specifita en `docs/plugins.md`.
- Elekto en la komandlinio (`--select t0-t1,f0-f1 --delete`) por tempo–frekvencaj regionoj.
- Enigo de FLAC kaj MP3 per symphonia, kaj plursistema CI (Windows, macOS, Linux).

Nenio el tio estas ankoraŭ realigita: ĉiu ero estas preta tasko en `ISSUES_GOOD_FIRST.md`.

## Kontribuu en 5 minutoj

1. Forku ĉi tiun deponejon.
2. Kopiu `data/plugins/example.json` en `data/plugins/` kaj redaktu ĝin.
3. Rulu `python scripts/validate.py`.
4. Malfermu pull request — datumaj kontribuoj ne postulas programadon.

## Bonaj unuaj taskoj

Vidu `ISSUES_GOOD_FIRST.md` por pretaj taskoj.

## Licenco

Kodo: Apache-2.0. Kontribuitaj datumoj: indiku la fonton; ili estas publikigitaj sub la sama licenco, krom se la dosiero diras alie.

## Subteno

Se ĉi tiu projekto utilas al vi, vi povas [aĉeti al mi kafon](https://buymeacoffee.com/echo.of.the.strings).

## Kontribuantoj

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Aldonu vin per `@all-contributors please add @you for data` en via pull request.

## Kvalito kaj sekureco

Kontroloj rulitaj loke (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings kaj cargo test --workspace: bone.
- `cargo audit`: ne rulita (ne instalita en la kontrola medio); la dependecoj estas sekvataj de Dependabot.
- Retpaĝo (`index.html`): poentoj de Lighthouse 12.8.2 mezuritaj je 2026-12-18 sur loka servilo, sen kunpremo, kun imitado de movebla aparato kaj malrapidigita 4G-reto: rendimento 97, alirebleco 100, plej bonaj praktikoj 100, SEO 92. La dialogo «Kvalito kaj sekureco» malfermiĝas per `index.html?calitate` aŭ `#calitate` kaj montras tiujn poentojn kune kun kontroloj faritaj ĝuste en via retumilo.
- Raportado de vundeblecoj: vidu [SECURITY.md](SECURITY.eo.md) (alexio@trom.tf).
