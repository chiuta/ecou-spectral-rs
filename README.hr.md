# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzija: 0.1.0 · Posljednje ažuriranje: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Izvorni uređivač spektrograma u Rustu s dodacima za smanjenje šuma i otkrivanje glasa.

Trade-free: bez praćenja, bez reklama, bez računa, radi izvan mreže.

## Stanje

Alfa: repozitorij sadrži strukturu, shemu podataka ili prve primjere i vodiče za suradnike. Opseg u nastavku je plan, a ne ono što danas radi.

## Planirani opseg

- WAV učitavač (hound), STFT s Hannovim prozorom (rustfft) provjeren na sinusoidi te inverzni STFT s preklapanjem i zbrajanjem i savršenom rekonstrukcijom.
- Iscrtavanje spektrograma u PNG iz naredbenog retka.
- Dodaci: uklanjanje šuma spektralnim oduzimanjem i detektor glasovne aktivnosti temeljen na energiji, s ABI-jem dodataka (trait object ili WASM) navedenim u `docs/plugins.md`.
- Odabir u naredbenom retku (`--select t0-t1,f0-f1 --delete`) za vremensko-frekvencijska područja.
- FLAC i MP3 ulaz putem symphonia i višeplatformski CI (Windows, macOS, Linux).

Ništa od toga još nije implementirano: svaka je stavka gotov zadatak u `ISSUES_GOOD_FIRST.md`.

## Doprinesite u 5 minuta

1. Napravite fork ovog repozitorija.
2. Kopirajte `data/plugins/example.json` u `data/plugins/` i uredite ga.
3. Pokrenite `python scripts/validate.py`.
4. Otvorite pull request — doprinosi podacima ne zahtijevaju programiranje.

## Dobri prvi zadaci

Gotove zadatke pogledajte u `ISSUES_GOOD_FIRST.md`.

## Licencija

Kod: MIT. Doprineseni podaci: navedite njihov izvor; objavljuju se pod istom licencijom osim ako datoteka ne kaže drugačije.

## Podrška

Ako je ovaj projekt koristan, možete [mi kupiti kavu](https://buymeacoffee.com/echo.of.the.strings).

## Suradnici

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Dodajte se tako da u svoj pull request napišete `@all-contributors please add @you for data`.
