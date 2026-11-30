# Добри први задачи

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · **Македонски** · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Заменете го привремениот `main.rs` со вчитувач на WAV (crate hound)
- [ ] Имплементирајте STFT со Hann прозорец (rustfft) и тестирајте го единечно спрема синусен бран
- [ ] Имплементирајте инверзен STFT со overlap-add и проверете совршена реконструкција
- [ ] Додајте приклучок за отстранување шум со спектрално одземање
- [ ] Додајте едноставен приклучок за детекција на гласовна активност врз основа на енергија
- [ ] Прикажете го спектрограмот во PNG (crate image) од CLI
- [ ] Дефинирајте го ABI на приклучоците (trait object наспроти WASM) во docs/plugins.md
- [ ] Додајте во CLI `--select t0-t1,f0-f1 --delete` за временско-фреквентни региони
- [ ] Поставете меѓуплатформски CI (Windows, macOS, Linux)
- [ ] Додајте влез FLAC и MP3 преку symphonia

Создајте ги сите на GitHub со `scripts/create_issues.sh` (потребен е `gh` CLI).
