# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Wersja: 0.1.1 · Ostatnia aktualizacja: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Natywny edytor spektrogramów w Ruście z wtyczkami do redukcji szumu i wykrywania głosu.

Trade-free: bez śledzenia, bez reklam, bez kont, działa offline.

Sprawdzanie nowej wersji jest wyłącznie ręczne: `cargo run -- check-update` łączy się z api.github.com, który widzi twój adres IP; nigdy nie uruchamia się samo i niczego nie pobiera ani nie instaluje (wymaga `curl`).

## Status

Alfa: repozytorium zawiera strukturę, schemat danych lub pierwsze przykłady oraz przewodniki dla współtwórców. Poniższy zakres to plan, a nie to, co działa dzisiaj.

## Planowany zakres

- Loader WAV (hound), STFT z oknem Hanna (rustfft) przetestowana na sinusoidzie oraz odwrotna STFT z nakładaniem i sumowaniem (overlap-add) i doskonałą rekonstrukcją.
- Renderowanie spektrogramu do PNG z wiersza poleceń.
- Wtyczki: odszumianie metodą odejmowania widmowego i detektor aktywności głosowej oparty na energii, z ABI wtyczek (trait object lub WASM) określonym w `docs/plugins.md`.
- Zaznaczanie w wierszu poleceń (`--select t0-t1,f0-f1 --delete`) dla obszarów czas–częstotliwość.
- Wejście FLAC i MP3 przez symphonia oraz wieloplatformowe CI (Windows, macOS, Linux).

Nic z tego nie zostało jeszcze zaimplementowane: każdy punkt to gotowe zadanie w `ISSUES_GOOD_FIRST.md`.

## Dołóż swoją cegiełkę w 5 minut

1. Zrób fork tego repozytorium.
2. Skopiuj `data/plugins/example.json` do `data/plugins/` i edytuj go.
3. Uruchom `python scripts/validate.py`.
4. Otwórz pull request — wkład w dane nie wymaga programowania.

## Zadania na dobry początek

Gotowe zadania znajdziesz w `ISSUES_GOOD_FIRST.md`.

## Licencja

Kod: Apache-2.0. Dostarczone dane: podaj źródło; są wydawane na tej samej licencji, chyba że plik stanowi inaczej.

## Wsparcie

Jeśli ten projekt jest dla Ciebie przydatny, możesz [postawić mi kawę](https://buymeacoffee.com/echo.of.the.strings).

## Współtwórcy

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Dodaj siebie za pomocą `@all-contributors please add @you for data` w swoim pull requeście.

## Jakość i bezpieczeństwo

Kontrole uruchomione lokalnie (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings i cargo test --workspace: w porządku.
- `cargo audit`: nie uruchomiono (nie jest zainstalowany w środowisku weryfikacji); zależności śledzi Dependabot.
- Strona internetowa (`index.html`): wyniki Lighthouse 12.8.2 zmierzone 2026-12-18 na lokalnym serwerze, bez kompresji, z emulacją urządzenia mobilnego i spowolnioną siecią 4G: wydajność 97, dostępność 100, dobre praktyki 100, SEO 92. Okno dialogowe „Jakość i bezpieczeństwo” otwiera się przez `index.html?calitate` lub `#calitate` i pokazuje te wyniki razem z kontrolami wykonanymi bezpośrednio w Twojej przeglądarce.
- Zgłaszanie podatności: zobacz [SECURITY.md](SECURITY.pl.md) (alexio@trom.tf).
