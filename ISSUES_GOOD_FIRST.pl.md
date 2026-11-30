# Dobre pierwsze zadania

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · **Polski** · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Zastąpić zastępczy `main.rs` ładowarką WAV (crate hound)
- [ ] Zaimplementować STFT z oknem Hanna (rustfft) i przetestować jednostkowo na sinusoidzie
- [ ] Zaimplementować odwrotne STFT z nakładaniem i dodawaniem oraz sprawdzić doskonałą rekonstrukcję
- [ ] Dodać wtyczkę odszumiania metodą odejmowania widmowego
- [ ] Dodać prostą wtyczkę wykrywania aktywności głosowej opartą na energii
- [ ] Renderować spektrogram do PNG (crate image) z poziomu CLI
- [ ] Zdefiniować ABI wtyczek (obiekt cechy vs. WASM) w docs/plugins.md
- [ ] Dodać do CLI `--select t0-t1,f0-f1 --delete` dla obszarów czas-częstotliwość
- [ ] Skonfigurować wieloplatformowe CI (Windows, macOS, Linux)
- [ ] Dodać wejście FLAC i MP3 przez symphonia

Utwórz je wszystkie na GitHubie za pomocą `scripts/create_issues.sh` (wymaga CLI `gh`).
