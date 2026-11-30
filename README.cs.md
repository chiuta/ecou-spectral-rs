# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verze: 0.1.0 · Naposledy aktualizováno: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Nativní editor spektrogramů v Rustu s pluginy pro redukci šumu a detekci hlasu.

Trade-free: bez sledování, bez reklam, bez účtů, funguje offline.

## Stav

Alfa: repozitář obsahuje strukturu, datové schéma nebo první příklady a příručky pro přispěvatele. Níže uvedený rozsah je plán, nikoli to, co dnes funguje.

## Plánovaný rozsah

- Načítání WAV (hound), STFT s Hannovým oknem (rustfft) otestovaná na sinusovce a inverzní STFT s overlap-add a perfektní rekonstrukcí.
- Vykreslení spektrogramu do PNG z CLI.
- Pluginy: odšumování spektrálním odečtem a detektor hlasové aktivity založený na energii; ABI pluginů (trait objekt nebo WASM) je specifikováno v `docs/plugins.md`.
- Výběr v CLI (`--select t0-t1,f0-f1 --delete`) pro časově-frekvenční oblasti.
- Vstup FLAC a MP3 přes symphonia a multiplatformní CI (Windows, macOS, Linux).

Nic z toho zatím není implementováno: každá položka je hotový úkol v `ISSUES_GOOD_FIRST.md`.

## Přispějte za 5 minut

1. Vytvořte fork tohoto repozitáře.
2. Zkopírujte `data/plugins/example.json` do `data/plugins/` a upravte jej.
3. Spusťte `python scripts/validate.py`.
4. Otevřete pull request — příspěvky dat nevyžadují programování.

## Vhodné první úkoly

Hotové úkoly najdete v `ISSUES_GOOD_FIRST.md`.

## Licence

Kód: MIT. Přispěná data: uveďte jejich zdroj; jsou zveřejněna pod toutéž licencí, pokud soubor neuvádí jinak.

## Podpora

Pokud je tento projekt užitečný, můžete mi [koupit kávu](https://buymeacoffee.com/echo.of.the.strings).

## Přispěvatelé

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Přidejte se pomocí `@all-contributors please add @you for data` ve svém pull requestu.
