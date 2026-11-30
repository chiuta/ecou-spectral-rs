# Dobri prvi zadaci

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Zamijeniti rezervni `main.rs` WAV učitavačem (paket hound)
- [ ] Implementirati STFT s Hannovim prozorom (rustfft) i jedinično ga testirati na sinusnom valu
- [ ] Implementirati inverzni STFT s overlap-add i provjeriti savršenu rekonstrukciju
- [ ] Dodati dodatak za uklanjanje šuma spektralnim oduzimanjem
- [ ] Dodati jednostavan dodatak za detekciju glasovne aktivnosti temeljen na energiji
- [ ] Iscrtati spektrogram u PNG (paket image) iz CLI-ja
- [ ] Definirati ABI dodataka (objekt osobine ili WASM) u docs/plugins.md
- [ ] Dodati CLI `--select t0-t1,f0-f1 --delete` za vremensko-frekvencijska područja
- [ ] Postaviti višeplatformski CI (Windows, macOS, Linux)
- [ ] Dodati FLAC i MP3 ulaz preko symphonije

Sve ih stvorite na GitHubu pomoću `scripts/create_issues.sh` (treba CLI `gh`).
