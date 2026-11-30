# Úlohy vhodné pro začátek

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · **Čeština** · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Nahradit zástupný `main.rs` načítáním WAV (crate hound)
- [ ] Implementovat STFT s Hannovým oknem (rustfft) a otestovat ji jednotkovým testem proti sinusovce
- [ ] Implementovat inverzní STFT s overlap-add a ověřit dokonalou rekonstrukci
- [ ] Přidat plugin odšumění spektrálním odečítáním
- [ ] Přidat jednoduchý plugin detektoru hlasové aktivity založený na energii
- [ ] Vykreslit spektrogram do PNG (crate image) z CLI
- [ ] Definovat ABI pluginů (trait object vs. WASM) v docs/plugins.md
- [ ] Přidat do CLI `--select t0-t1,f0-f1 --delete` pro časově-frekvenční oblasti
- [ ] Nastavit multiplatformní CI (Windows, macOS, Linux)
- [ ] Přidat vstup FLAC a MP3 přes symphonia

Všechny je vytvoříte na GitHubu pomocí `scripts/create_issues.sh` (vyžaduje CLI `gh`).
