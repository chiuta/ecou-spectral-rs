# Gute erste Aufgaben

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · **Deutsch** · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Die vorläufige `main.rs` durch einen WAV-Lader ersetzen (Crate hound)
- [ ] Die STFT mit Hann-Fenster (rustfft) implementieren und an einer Sinuswelle testen
- [ ] Die inverse STFT mit Overlap-Add implementieren und die perfekte Rekonstruktion prüfen
- [ ] Ein Plugin zur Rauschminderung durch spektrale Subtraktion hinzufügen
- [ ] Ein einfaches energiebasiertes Plugin zur Sprachaktivitätserkennung hinzufügen
- [ ] Das Spektrogramm per CLI als PNG rendern (Crate image)
- [ ] Die Plugin-ABI (Trait-Objekt oder WASM) in docs/plugins.md definieren
- [ ] In der CLI `--select t0-t1,f0-f1 --delete` für Zeit-Frequenz-Bereiche hinzufügen
- [ ] Eine plattformübergreifende CI einrichten (Windows, macOS, Linux)
- [ ] FLAC- und MP3-Eingabe über symphonia hinzufügen

Lege sie alle auf GitHub mit `scripts/create_issues.sh` an (benötigt die `gh`-CLI).
