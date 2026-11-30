# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версія: 0.1.0 · Останнє оновлення: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативний редактор спектрограм на Rust із плагінами для зменшення шуму та виявлення голосу.

Trade-free: без стеження, без реклами, без облікових записів, працює офлайн.

## Стан

Альфа: репозиторій містить структуру, схему даних або перші приклади та посібники для учасників. Наведений нижче обсяг робіт — це план, а не те, що працює сьогодні.

## Запланований обсяг

- Завантажувач WAV (hound), STFT із вікном Ганна (rustfft), перевірений на синусоїді, та обернений STFT із перекриттям і додаванням та ідеальним відновленням.
- Відображення спектрограм у PNG із командного рядка.
- Плагіни: придушення шуму спектральним відніманням і детектор голосової активності на основі енергії, з ABI плагінів (trait object або WASM), описаним у `docs/plugins.md`.
- Вибір у командному рядку (`--select t0-t1,f0-f1 --delete`) для часово-частотних областей.
- Вхід FLAC і MP3 через symphonia та кросплатформний CI (Windows, macOS, Linux).

Нічого з цього ще не реалізовано: кожен пункт — готове завдання в `ISSUES_GOOD_FIRST.md`.

## Долучайтеся за 5 хвилин

1. Зробіть форк цього репозиторію.
2. Скопіюйте `data/plugins/example.json` у `data/plugins/` і відредагуйте його.
3. Запустіть `python scripts/validate.py`.
4. Відкрийте pull request — внески даних не потребують програмування.

## Прості перші завдання

Готові завдання дивіться в `ISSUES_GOOD_FIRST.md`.

## Ліцензія

Код: MIT. Внесені дані: вкажіть їхнє джерело; вони поширюються за тією ж ліцензією, якщо файл не вказує інакше.

## Підтримка

Якщо цей проєкт корисний, ви можете [купити мені кави](https://buymeacoffee.com/echo.of.the.strings).

## Учасники

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додайте себе, написавши `@all-contributors please add @you for data` у вашому pull request.
