# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0 · Последно ажурирање: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Природен уредник на спектрограми во Rust со приклучоци за намалување на шумот и откривање на глас.

Trade-free: без следење, без реклами, без сметки, работи без интернет.

## Статус

Алфа: складиштето ја содржи структурата, шемата на податоци или првите примери и водичите за придонесување. Опсегот подолу е планот, а не она што работи денес.

## Планиран опсег

- Вчитувач на WAV (hound), STFT со Ханово прозорец (rustfft) тестиран со синусен бран, и инверзна STFT со overlap-add и совршена реконструкција.
- Исцртување на спектрограм во PNG од CLI.
- Приклучоци: отстранување шум со спектрално одземање и детектор на гласовна активност врз основа на енергија, со ABI на приклучоците (trait објект или WASM) определен во `docs/plugins.md`.
- Избор преку CLI (`--select t0-t1,f0-f1 --delete`) за области време–фреквенција.
- Влез од FLAC и MP3 преку symphonia, и повеќеплатформски CI (Windows, macOS, Linux).

Ништо од ова сѐ уште не е имплементирано: секоја ставка е готова задача во `ISSUES_GOOD_FIRST.md`.

## Придонесете за 5 минути

1. Направете fork на ова складиште.
2. Копирајте го `data/plugins/example.json` во `data/plugins/` и уредете го.
3. Извршете `python scripts/validate.py`.
4. Отворете pull request — придонесите со податоци не бараат програмирање.

## Добри први задачи

Погледнете го `ISSUES_GOOD_FIRST.md` за готови задачи.

## Лиценца

Код: MIT. Придонесени податоци: наведете го нивниот извор; се објавуваат под истата лиценца, освен ако датотеката не вели поинаку.

## Поддршка

Ако овој проект ви е корисен, можете да ми [купите кафе](https://buymeacoffee.com/echo.of.the.strings).

## Придонесувачи

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додајте се со `@all-contributors please add @you for data` во вашиот pull request.
