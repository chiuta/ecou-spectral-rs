# Задачи для начинающих

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · **Русский** · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Заменить временный `main.rs` загрузчиком WAV (крейт hound)
- [ ] Реализовать STFT с окном Ханна (rustfft) и проверить её модульным тестом на синусоиде
- [ ] Реализовать обратное STFT с перекрытием и сложением и проверить идеальное восстановление
- [ ] Добавить плагин шумоподавления спектральным вычитанием
- [ ] Добавить простой плагин обнаружения речевой активности по энергии
- [ ] Выводить спектрограмму в PNG (крейт image) из командной строки
- [ ] Определить ABI плагинов (трейт-объект или WASM) в docs/plugins.md
- [ ] Добавить в командную строку `--select t0-t1,f0-f1 --delete` для частотно-временных областей
- [ ] Настроить кроссплатформенный CI (Windows, macOS, Linux)
- [ ] Добавить ввод FLAC и MP3 через symphonia

Создайте их все на GitHub с помощью `scripts/create_issues.sh` (нужен `gh` CLI).
