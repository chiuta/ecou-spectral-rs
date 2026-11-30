# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзия: 0.1.0 · Остатня актуалізація: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативный редактор спектрограмох в Rust з плаґінами про зменшіня шуму и выявліня голосу.

Trade-free: без слідованя, без реклам, без конт, робить офлайн.

## Статус

Алфа: репозіторий містит структуру, схему дат або перши приклады и проводникы про участників. Нижше описаный розсяг є плян, не то, цо робить днесь.

## Плановане розсяг

- Загрузователь WAV (hound), STFT з Ганновым окном (rustfft), перевірена на синусоїді, и обратна STFT з overlap-add и досконалов реконструкціов.
- Вырендероване спектрограмы до PNG з CLI.
- Плаґіны: одшумліня спектральным одчитаньом и детектор голосовой активности на основі енергії, з ABI плаґінів (trait-обєкт або WASM) описаным у `docs/plugins.md`.
- Выбер через CLI (`--select t0-t1,f0-f1 --delete`) про области час–частота.
- Вступ FLAC и MP3 через symphonia, и мултіплатформове CI (Windows, macOS, Linux).

Нич з того ся еще не реалізовало: кажды пункт є готова задача в `ISSUES_GOOD_FIRST.md`.

## Приспівайте за 5 хвилин

1. Зробте fork того репозіторія.
2. Скопіруйте `data/plugins/example.json` до `data/plugins/` и одредагуйте го.
3. Запустіть `python scripts/validate.py`.
4. Отворте pull request — приспівок дат не требує програмованя.

## Добры першы задачі

Позрите `ISSUES_GOOD_FIRST.md` про готовы задачі.

## Ліценція

Код: MIT. Приспіты дат: подайте їх жрідло; выдавають ся під тов самов ліценціов, кідь файл не повіст інакше.

## Підтримка

Кідь є тот проект придатный, можете ми [купити каву](https://buymeacoffee.com/echo.of.the.strings).

## Участникы

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додайте ся через `@all-contributors please add @you for data` у своім pull request.
