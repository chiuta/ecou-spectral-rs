# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verzija: 0.1.1 · Zadnje ažuriranje: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Izvorni uređivač spektrograma u Rustu s dodacima za smanjenje šuma i otkrivanje glasa.

Trade-free: bez praćenja, bez oglasa, bez računa, radi izvan mreže.

Provjera nove verzije samo je ručna: `cargo run -- check-update` kontaktira api.github.com, koji vidi vašu IP adresu; nikada se ne pokreće sama i ništa ne preuzima niti instalira (potreban je `curl`).

## Status

Alfa: repozitorij sadrži strukturu, shemu podataka ili prve primjere i vodiče za doprinos. Opseg u nastavku je plan, a ne ono što danas radi.

## Planirani opseg

- WAV učitavač (hound), STFT s Hannovim prozorom (rustfft) testiran na sinusnom valu te inverzni STFT s preklapanjem i zbrajanjem (overlap-add) i savršenom rekonstrukcijom.
- Iscrtavanje spektrograma u PNG iz naredbenog retka.
- Dodaci: uklanjanje šuma spektralnim oduzimanjem i detektor glasovne aktivnosti temeljen na energiji, s ABI-jem dodataka (trait object ili WASM) opisanim u `docs/plugins.md`.
- Odabir u naredbenom retku (`--select t0-t1,f0-f1 --delete`) za vremensko-frekvencijska područja.
- Ulaz FLAC i MP3 putem symphonia te višeplatformski CI (Windows, macOS, Linux).

Ništa od toga još nije implementirano: svaka stavka je gotov zadatak u `ISSUES_GOOD_FIRST.md`.

## Doprinesite u 5 minuta

1. Napravite fork ovog repozitorija.
2. Kopirajte `data/plugins/example.json` u `data/plugins/` i uredite ga.
3. Pokrenite `python scripts/validate.py`.
4. Otvorite pull request — za doprinose podacima nije potrebno programiranje.

## Laki zadaci za početak

Gotove zadatke potražite u `ISSUES_GOOD_FIRST.md`.

## Licenca

Kod: Apache-2.0. Doprinijeti podaci: navedite izvor; objavljuju se pod istom licencom osim ako datoteka ne kaže drukčije.

## Podrška

Ako vam je ovaj projekt koristan, možete mi [kupiti kavu](https://buymeacoffee.com/echo.of.the.strings).

## Suradnici

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Dodajte se pomoću `@all-contributors please add @you for data` u svom pull requestu.

## Kvaliteta i sigurnost

Provjere pokrenute lokalno (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings i cargo test --workspace: uspješno.
- `cargo audit`: nije pokrenut (nije instaliran u okruženju za provjeru); ovisnosti prati Dependabot.
- Web stranica (`index.html`): Lighthouse 12.8.2 rezultati izmjereni 2026-12-18 na lokalnom poslužitelju, bez kompresije, s emulacijom mobilnog uređaja i usporenom 4G mrežom: izvedba 97, pristupačnost 100, najbolje prakse 100, SEO 92. Dijalog „Kvaliteta i sigurnost” otvara se pomoću `index.html?calitate` ili `#calitate` i prikazuje te rezultate zajedno s provjerama izvedenima izravno u vašem pregledniku.
- Prijava ranjivosti: pogledajte [SECURITY.md](SECURITY.hr.md) (alexio@trom.tf).
