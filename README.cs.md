# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verze: 0.1.1 · Poslední aktualizace: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Nativní editor spektrogramů v Rustu s pluginy pro redukci šumu a detekci hlasu.

Trade-free: bez sledování, bez reklam, bez účtů, funguje offline.

Kontrola nové verze je pouze ruční: `cargo run -- check-update` kontaktuje api.github.com, který vidí vaši IP adresu; nikdy se nespouští sama a nic nestahuje ani neinstaluje (vyžaduje `curl`).

## Stav

Alfa: repozitář obsahuje strukturu, schéma dat nebo první příklady a příručky pro přispívání. Níže uvedený rozsah je plán, nikoli to, co dnes funguje.

## Plánovaný rozsah

- Načítač WAV (hound), STFT s Hannovým oknem (rustfft) otestovaná na sinusovce a inverzní STFT s překrýváním a sčítáním (overlap-add) a dokonalou rekonstrukcí.
- Vykreslování spektrogramu do PNG z příkazového řádku.
- Pluginy: odstraňování šumu spektrálním odečítáním a detektor hlasové aktivity založený na energii, s ABI pluginů (trait object nebo WASM) specifikovaným v `docs/plugins.md`.
- Výběr v příkazovém řádku (`--select t0-t1,f0-f1 --delete`) pro časově-frekvenční oblasti.
- Vstup FLAC a MP3 přes symphonia a multiplatformní CI (Windows, macOS, Linux).

Nic z toho zatím není implementováno: každá položka je hotový úkol v `ISSUES_GOOD_FIRST.md`.

## Přispějte za 5 minut

1. Vytvořte fork tohoto repozitáře.
2. Zkopírujte `data/plugins/example.json` do `data/plugins/` a upravte ho.
3. Spusťte `python scripts/validate.py`.
4. Otevřete pull request — příspěvky s daty nevyžadují programování.

## Úkoly vhodné pro začátek

Hotové úkoly najdete v `ISSUES_GOOD_FIRST.md`.

## Licence

Kód: Apache-2.0. Přispěná data: uveďte zdroj; vydávají se pod stejnou licencí, pokud soubor neuvádí jinak.

## Podpora

Pokud je tento projekt užitečný, můžete mi [koupit kávu](https://buymeacoffee.com/echo.of.the.strings).

## Přispěvatelé

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Přidejte se pomocí `@all-contributors please add @you for data` ve svém pull requestu.

## Kvalita a bezpečnost

Kontroly spuštěné lokálně (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings a cargo test --workspace: v pořádku.
- `cargo audit`: nespuštěno (není nainstalován v ověřovacím prostředí); závislosti sleduje Dependabot.
- Webová stránka (`index.html`): skóre Lighthouse 12.8.2 naměřené 2026-12-18 na místním serveru, bez komprese, s emulací mobilního zařízení a zpomalenou sítí 4G: výkon 97, přístupnost 100, osvědčené postupy 100, SEO 92. Dialog „Kvalita a bezpečnost“ se otevře pomocí `index.html?calitate` nebo `#calitate` a zobrazí tato skóre spolu s kontrolami provedenými přímo ve vašem prohlížeči.
- Hlášení zranitelností: viz [SECURITY.md](SECURITY.cs.md) (alexio@trom.tf).
