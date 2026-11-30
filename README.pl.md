# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Wersja: 0.1.0 · Ostatnia aktualizacja: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Natywny edytor spektrogramów w Ruście z wtyczkami do redukcji szumu i wykrywania głosu.

Trade-free: bez śledzenia, bez reklam, bez kont, działa offline.

## Status

Alfa: repozytorium zawiera strukturę, schemat danych lub pierwsze przykłady oraz przewodniki dla współtwórców. Poniższy zakres to plan, a nie to, co działa dzisiaj.

## Planowany zakres

- Ładowanie WAV (hound), STFT z oknem Hanna (rustfft) przetestowana na sinusoidzie oraz odwrotna STFT z overlap-add i doskonałą rekonstrukcją.
- Renderowanie spektrogramu do PNG z poziomu CLI.
- Wtyczki: odszumianie metodą odejmowania widmowego i detektor aktywności głosowej oparty na energii; ABI wtyczek (obiekt cechy lub WASM) opisano w `docs/plugins.md`.
- Zaznaczanie w CLI (`--select t0-t1,f0-f1 --delete`) dla obszarów czas–częstotliwość.
- Wejście FLAC i MP3 przez symphonia oraz wieloplatformowe CI (Windows, macOS, Linux).

Nic z tego nie jest jeszcze zaimplementowane: każdy punkt to gotowe zadanie w `ISSUES_GOOD_FIRST.md`.

## Dołącz w 5 minut

1. Zrób fork tego repozytorium.
2. Skopiuj `data/plugins/example.json` do `data/plugins/` i edytuj go.
3. Uruchom `python scripts/validate.py`.
4. Otwórz pull request — wkład w postaci danych nie wymaga programowania.

## Dobre pierwsze zadania

Gotowe zadania znajdziesz w `ISSUES_GOOD_FIRST.md`.

## Licencja

Kod: MIT. Przekazane dane: podaj ich źródło; są udostępniane na tej samej licencji, chyba że plik stanowi inaczej.

## Wsparcie

Jeśli ten projekt jest przydatny, możesz [postawić mi kawę](https://buymeacoffee.com/echo.of.the.strings).

## Współtwórcy

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Dodaj siebie, wpisując `@all-contributors please add @you for data` w swoim pull requeście.
