# Добры першы задачі

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · **Русиньскый язык** · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Заміньте заміснуючу `main.rs` чітачом WAV (crate hound)
- [ ] Реалізуйте STFT з окном Hann (rustfft) і юніт-тестуйте го проти сінусовой хвылі
- [ ] Реалізуйте інверзну STFT з overlap-add і провірте досконалу реконструкцію
- [ ] Додайте плаґін на одшумліня спектралным одчітаньом
- [ ] Додайте простый плаґін детектора ґласовой активности на основі енерґії
- [ ] Выкресліть спектроґрам до PNG (crate image) з CLI
- [ ] Означте ABI плаґінів (trait object проти WASM) у docs/plugins.md
- [ ] Додайте у CLI `--select t0-t1,f0-f1 --delete` про часо-частотны области
- [ ] Наставте CI про вшыткы платформы (Windows, macOS, Linux)
- [ ] Додайте входы FLAC і MP3 през symphonia

Створте іх вшыткы на GitHub з `scripts/create_issues.sh` (потребує CLI `gh`).
