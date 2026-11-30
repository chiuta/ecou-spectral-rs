# Подходящи първи задачи

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · **Български** · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Заменете заместващия `main.rs` със зареждане на WAV (пакетът hound)
- [ ] Реализирайте STFT с прозорец на Хан (rustfft) и го тествайте с модулен тест срещу синусоида
- [ ] Реализирайте обратен STFT със застъпване и събиране и проверете съвършеното възстановяване
- [ ] Добавете приставка за премахване на шум чрез спектрално изваждане
- [ ] Добавете проста приставка за откриване на гласова активност, базирана на енергия
- [ ] Изобразете спектрограмата в PNG (пакетът image) от командния ред
- [ ] Определете ABI на приставките (обект на trait или WASM) в docs/plugins.md
- [ ] Добавете в командния ред `--select t0-t1,f0-f1 --delete` за области във времето и честотата
- [ ] Настройте CI за много платформи (Windows, macOS, Linux)
- [ ] Добавете вход FLAC и MP3 чрез symphonia

Създайте ги всички в GitHub с `scripts/create_issues.sh` (изисква `gh` CLI).
