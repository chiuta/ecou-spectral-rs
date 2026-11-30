# Перші прості задачі

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · **Українська** · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Замінити заглушку `main.rs` завантажувачем WAV (крейт hound)
- [ ] Реалізувати STFT з вікном Ханна (rustfft) і перевірити його модульним тестом на синусоїді
- [ ] Реалізувати обернене STFT з overlap-add і перевірити ідеальне відновлення
- [ ] Додати плагін придушення шуму спектральним відніманням
- [ ] Додати простий плагін виявлення голосової активності за енергією
- [ ] Відтворювати спектрограму в PNG (крейт image) з CLI
- [ ] Визначити ABI плагінів (об'єкт-трейт чи WASM) у docs/plugins.md
- [ ] Додати до CLI `--select t0-t1,f0-f1 --delete` для часово-частотних областей
- [ ] Налаштувати кросплатформний CI (Windows, macOS, Linux)
- [ ] Додати введення FLAC і MP3 через symphonia

Створіть їх усі на GitHub за допомогою `scripts/create_issues.sh` (потрібен CLI `gh`).
