# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версія: 0.1.1 · Останнє оновлення: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативний редактор спектрограм на Rust із плагінами для зменшення шуму та виявлення голосу.

Trade-free: без відстеження, без реклами, без облікових записів, працює офлайн.

Перевірка нової версії — лише вручну: `cargo run -- check-update` звертається до api.github.com, який бачить вашу IP-адресу; вона ніколи не запускається сама, нічого не завантажує й не встановлює (потрібен `curl`).

## Статус

Альфа: репозиторій містить структуру, схему даних або перші приклади та посібники для внесків. Наведений нижче обсяг — це план, а не те, що працює сьогодні.

## Запланований обсяг

- Завантажувач WAV (hound), STFT із вікном Ганна (rustfft), перевірене на синусоїді, та обернене STFT із перекриттям і додаванням (overlap-add) і досконалим відновленням.
- Відтворення спектрограми у PNG з командного рядка.
- Плагіни: шумозаглушення методом спектрального віднімання та детектор голосової активності на основі енергії, зі специфікацією ABI плагінів (trait object або WASM) у `docs/plugins.md`.
- Вибір у командному рядку (`--select t0-t1,f0-f1 --delete`) для часово-частотних ділянок.
- Вхід FLAC і MP3 через symphonia та кросплатформний CI (Windows, macOS, Linux).

Нічого з цього ще не реалізовано: кожен пункт — це готове завдання в `ISSUES_GOOD_FIRST.md`.

## Зробіть внесок за 5 хвилин

1. Створіть форк цього репозиторію.
2. Скопіюйте `data/plugins/example.json` до `data/plugins/` і відредагуйте його.
3. Запустіть `python scripts/validate.py`.
4. Відкрийте pull request — для внесків у дані програмування не потрібне.

## Прості завдання для початку

Готові завдання дивіться в `ISSUES_GOOD_FIRST.md`.

## Ліцензія

Код: Apache-2.0. Внесені дані: вкажіть джерело; вони випускаються за тією самою ліцензією, якщо файл не зазначає іншого.

## Підтримка

Якщо цей проєкт вам корисний, ви можете [купити мені каву](https://buymeacoffee.com/echo.of.the.strings).

## Учасники

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додайте себе за допомогою `@all-contributors please add @you for data` у своєму pull request.

## Якість і безпека

Перевірки, виконані локально (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings і cargo test --workspace: успішно.
- `cargo audit`: не запускався (не встановлений у середовищі перевірки); залежності відстежує Dependabot.
- Вебсторінка (`index.html`): оцінки Lighthouse 12.8.2, виміряні 2026-12-18 на локальному сервері без стиснення, з емуляцією мобільного пристрою та уповільненою мережею 4G: продуктивність 97, доступність 100, найкращі практики 100, SEO 92. Діалог «Якість і безпека» відкривається через `index.html?calitate` або `#calitate` і показує ці оцінки разом із перевірками, виконаними просто у вашому браузері.
- Повідомлення про вразливості: див. [SECURITY.md](SECURITY.uk.md) (alexio@trom.tf).
