# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verzia: 0.1.1 · Posledná aktualizácia: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Natívny editor spektrogramov v Ruste s doplnkami na redukciu šumu a detekciu hlasu.

Trade-free: bez sledovania, bez reklám, bez účtov, funguje offline.

Kontrola novej verzie je iba ručná: `cargo run -- check-update` kontaktuje api.github.com, ktorý vidí vašu IP adresu; nikdy sa nespúšťa sama a nič nesťahuje ani neinštaluje (vyžaduje `curl`).

## Stav

Alfa: repozitár obsahuje štruktúru, schému údajov alebo prvé príklady a príručky na prispievanie. Rozsah uvedený nižšie je plán, nie to, čo funguje dnes.

## Plánovaný rozsah

- Načítavač WAV (hound), STFT s Hannovým oknom (rustfft) otestovaná na sínusovke a inverzná STFT s prekrývaním a sčítaním (overlap-add) a dokonalou rekonštrukciou.
- Vykresľovanie spektrogramu do PNG z príkazového riadka.
- Doplnky: odstraňovanie šumu spektrálnym odčítaním a detektor hlasovej aktivity založený na energii, s ABI doplnkov (trait object alebo WASM) určeným v `docs/plugins.md`.
- Výber v príkazovom riadku (`--select t0-t1,f0-f1 --delete`) pre časovo-frekvenčné oblasti.
- Vstup FLAC a MP3 cez symphonia a multiplatformové CI (Windows, macOS, Linux).

Nič z toho zatiaľ nie je implementované: každá položka je hotová úloha v `ISSUES_GOOD_FIRST.md`.

## Prispejte za 5 minút

1. Vytvorte fork tohto repozitára.
2. Skopírujte `data/plugins/example.json` do `data/plugins/` a upravte ho.
3. Spustite `python scripts/validate.py`.
4. Otvorte pull request — príspevky s údajmi nevyžadujú programovanie.

## Úlohy vhodné na začiatok

Hotové úlohy nájdete v `ISSUES_GOOD_FIRST.md`.

## Licencia

Kód: Apache-2.0. Prispené údaje: uveďte ich zdroj; vydávajú sa pod rovnakou licenciou, ak súbor neuvádza inak.

## Podpora

Ak je tento projekt užitočný, môžete mi [kúpiť kávu](https://buymeacoffee.com/echo.of.the.strings).

## Prispievatelia

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Pridajte sa pomocou `@all-contributors please add @you for data` vo svojom pull requeste.

## Kvalita a bezpečnosť

Kontroly spustené lokálne (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings a cargo test --workspace: v poriadku.
- `cargo audit`: nespustený (nie je nainštalovaný v prostredí na overovanie); závislosti sleduje Dependabot.
- Webová stránka (`index.html`): skóre Lighthouse 12.8.2 zmerané 2026-12-18 na lokálnom serveri, bez kompresie, s emuláciou mobilného zariadenia a spomalenou sieťou 4G: výkon 97, prístupnosť 100, osvedčené postupy 100, SEO 92. Dialóg „Kvalita a bezpečnosť” sa otvára pomocou `index.html?calitate` alebo `#calitate` a zobrazuje tieto skóre spolu s kontrolami vykonanými priamo vo vašom prehliadači.
- Nahlasovanie zraniteľností: pozrite [SECURITY.md](SECURITY.sk.md) (alexio@trom.tf).
