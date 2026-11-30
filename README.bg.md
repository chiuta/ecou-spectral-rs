# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0 · Последна актуализация: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативен редактор на спектрограми на Rust с плъгини за намаляване на шума и откриване на глас.

Trade-free: без проследяване, без реклами, без акаунти, работи офлайн.

## Състояние

Алфа: хранилището съдържа структурата, схемата на данните или първите примери и ръководствата за участници. Обхватът по-долу е план, а не това, което работи днес.

## Планиран обхват

- Зареждащ модул за WAV (hound), STFT с прозорец на Хан (rustfft), тестван със синусоида, и обратен STFT с припокриване и събиране и съвършено възстановяване.
- Изобразяване на спектрограми в PNG от командния ред.
- Плъгини: потискане на шума чрез спектрално изваждане и детектор на гласова активност, базиран на енергия, с ABI на плъгините (trait object или WASM), описан в `docs/plugins.md`.
- Избор от командния ред (`--select t0-t1,f0-f1 --delete`) за времево-честотни области.
- Вход FLAC и MP3 чрез symphonia и междуплатформен CI (Windows, macOS, Linux).

Нищо от това още не е реализирано: всяка точка е готова задача в `ISSUES_GOOD_FIRST.md`.

## Включете се за 5 минути

1. Направете fork на това хранилище.
2. Копирайте `data/plugins/example.json` в `data/plugins/` и го редактирайте.
3. Изпълнете `python scripts/validate.py`.
4. Отворете pull request — приносите с данни не изискват програмиране.

## Добри първи задачи

Вижте `ISSUES_GOOD_FIRST.md` за готови задачи.

## Лиценз

Код: MIT. Предоставени данни: посочете източника им; те се публикуват под същия лиценз, освен ако файлът не казва друго.

## Подкрепа

Ако този проект е полезен, можете да [ми купите кафе](https://buymeacoffee.com/echo.of.the.strings).

## Участници

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Добавете себе си, като напишете `@all-contributors please add @you for data` в своя pull request.
