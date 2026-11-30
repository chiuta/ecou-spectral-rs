# Добри први задаци

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · **Српски** · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Заменити привремени `main.rs` WAV учитавачем (crate hound)
- [ ] Имплементирати STFT са Hann прозором (rustfft) и unit-тестирати га према синусном таласу
- [ ] Имплементирати инверзни STFT са overlap-add и проверити савршену реконструкцију
- [ ] Додати плагин за уклањање шума спектралним одузимањем
- [ ] Додати једноставан плагин за детекцију говорне активности заснован на енергији
- [ ] Исцртати спектрограм у PNG (crate image) из CLI-ја
- [ ] Дефинисати ABI плагина (trait object насупрот WASM-у) у docs/plugins.md
- [ ] Додати CLI `--select t0-t1,f0-f1 --delete` за временско-фреквенцијске области
- [ ] Поставити вишеплатформски CI (Windows, macOS, Linux)
- [ ] Додати FLAC и MP3 улаз преко symphonia

Направите их све на GitHub-у помоћу `scripts/create_issues.sh` (потребан је `gh` CLI).
