# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzia: 0.1.0 · Posledná aktualizácia: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Natívny editor spektrogramov v Ruste s pluginmi na redukciu šumu a detekciu hlasu.

Trade-free: bez sledovania, bez reklám, bez účtov, funguje offline.

## Stav

Alfa: repozitár obsahuje štruktúru, dátovú schému alebo prvé príklady a príručky pre prispievateľov. Rozsah uvedený nižšie je plán, nie to, čo funguje dnes.

## Plánovaný rozsah

- Načítavač WAV (hound), STFT s Hannovým oknom (rustfft) otestovaný na sínusovke a inverzné STFT s prekrývaním a sčítaním a dokonalou rekonštrukciou.
- Vykresľovanie spektrogramov do PNG z príkazového riadka.
- Pluginy: potláčanie šumu spektrálnym odčítaním a detektor hlasovej aktivity založený na energii, s ABI pluginov (trait object alebo WASM) špecifikovaným v `docs/plugins.md`.
- Výber v príkazovom riadku (`--select t0-t1,f0-f1 --delete`) pre časovo-frekvenčné oblasti.
- Vstup FLAC a MP3 cez symphonia a multiplatformové CI (Windows, macOS, Linux).

Nič z toho zatiaľ nie je implementované: každá položka je hotová úloha v `ISSUES_GOOD_FIRST.md`.

## Prispejte za 5 minút

1. Vytvorte fork tohto repozitára.
2. Skopírujte `data/plugins/example.json` do `data/plugins/` a upravte ho.
3. Spustite `python scripts/validate.py`.
4. Otvorte pull request — príspevky dátami nevyžadujú programovanie.

## Dobré prvé úlohy

Hotové úlohy nájdete v `ISSUES_GOOD_FIRST.md`.

## Licencia

Kód: MIT. Prispené dáta: uveďte ich zdroj; sú zverejnené pod rovnakou licenciou, pokiaľ súbor neuvádza inak.

## Podpora

Ak je tento projekt užitočný, môžete [kúpiť kávu](https://buymeacoffee.com/echo.of.the.strings).

## Prispievatelia

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Pridajte sa napísaním `@all-contributors please add @you for data` do vášho pull requestu.
