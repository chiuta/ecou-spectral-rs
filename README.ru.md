# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0 · Последнее обновление: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативный редактор спектрограмм на Rust с плагинами для подавления шума и обнаружения голоса.

Trade-free: без слежки, без рекламы, без учётных записей, работает офлайн.

## Состояние

Альфа: репозиторий содержит структуру, схему данных или первые примеры и руководства для участников. Приведённый ниже объём работ — это план, а не то, что работает сегодня.

## Планируемый объём

- Загрузчик WAV (hound), STFT с окном Ханна (rustfft), проверенный на синусоиде, и обратный STFT с перекрытием и сложением и идеальным восстановлением.
- Отрисовка спектрограмм в PNG из командной строки.
- Плагины: шумоподавление спектральным вычитанием и детектор голосовой активности на основе энергии, с ABI плагинов (trait object или WASM), описанным в `docs/plugins.md`.
- Выбор в командной строке (`--select t0-t1,f0-f1 --delete`) для частотно-временных областей.
- Ввод FLAC и MP3 через symphonia и кроссплатформенный CI (Windows, macOS, Linux).

Ничего из этого ещё не реализовано: каждый пункт — готовая задача в `ISSUES_GOOD_FIRST.md`.

## Присоединяйтесь за 5 минут

1. Сделайте форк этого репозитория.
2. Скопируйте `data/plugins/example.json` в `data/plugins/` и отредактируйте его.
3. Запустите `python scripts/validate.py`.
4. Откройте pull request — вклад данными не требует программирования.

## Простые первые задачи

Готовые задачи смотрите в `ISSUES_GOOD_FIRST.md`.

## Лицензия

Код: MIT. Предоставленные данные: укажите их источник; они распространяются под той же лицензией, если файл не указывает иное.

## Поддержка

Если этот проект полезен, вы можете [купить мне кофе](https://buymeacoffee.com/echo.of.the.strings).

## Участники

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Добавьте себя, написав `@all-contributors please add @you for data` в вашем pull request.
