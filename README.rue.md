# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Верзія: 0.1.1 · Послїдня актуалізація: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативный редактор спектрограм у Rust з плаґінами про зменшіня шуму і детекцію голосу.

Trade-free: без слїдованя, без рекламы, без акаунтів, робить офлайн.

Перевірка новой верзії є лем ручна: `cargo run -- check-update` ся обертать на api.github.com, котрый видить вашу IP-адресу; сама ся нигда не спущать, ничого не стягує і не інсталує (треба `curl`).

## Статус

Альфа: репозиторій містить структуру, схему даных або перши приклады і порадникы про внесок. Обсяг нижше є плян, а не то, цо робить днесь.

## Планованый обсяг

- Загрузник WAV (hound), STFT з окном Гана (rustfft), перевірена на синусоїдї, і обратна STFT з overlap-add і досконалым відновлїньом.
- Рендеринг спектрограмы до PNG з командного рядка.
- Плаґіны: зменшіня шуму спектральным одчітаньом і детектор голосовой активности на основі енергії, з ABI плаґінів (trait object або WASM), описаным у `docs/plugins.md`.
- Выбор у командным рядку (`--select t0-t1,f0-f1 --delete`) про области часу–частоты.
- Вступ FLAC і MP3 через symphonia і кросплатформовый CI (Windows, macOS, Linux).

Ніч з того ищі не є реалізоване: кажда точка є готова задача в `ISSUES_GOOD_FIRST.md`.

## Прилучте ся за 5 минут

1. Зробте fork того репозиторія.
2. Скопіруйте `data/plugins/example.json` до `data/plugins/` і одредагуйте го.
3. Запустіте `python scripts/validate.py`.
4. Отворте pull request — про внесок даных не треба програмованя.

## Добры першы задачі

Готовы задачі найдете в `ISSUES_GOOD_FIRST.md`.

## Ліцінція

Код: Apache-2.0. Внесены даны: подайте жерело; выдавають ся під тов самов ліцінціов, кідь файл не повідать інакше.

## Підпора

Кідь є тот проєкт про вас ужитечный, можете [купити мі каву](https://buymeacoffee.com/echo.of.the.strings).

## Участникы

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додайте ся помочов `@all-contributors please add @you for data` у вашім pull request.

## Якость і безпечность

Проверкы выконаны локално (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings і cargo test --workspace: успішно.
- `cargo audit`: не запущено (не є інсталованый у середовіщу проверкы); залежности слїдує Dependabot.
- Веб-сторінка (`index.html`): оцінкы Lighthouse 12.8.2, змеряны 2026-12-18 на локалнім серверї, без компресії, з емуляціов мобілного пристроя і спомаленов 4G-мережов: продуктивность 97, доступность 100, найлепшы практикы 100, SEO 92. Діалог «Якость і безпечность» ся отворять з `index.html?calitate` або `#calitate` і показує тоты оцінкы разом з проверками, выконаныма просто у вашім бравзері.
- Звіт о уразливостях: див. [SECURITY.md](SECURITY.rue.md) (alexio@trom.tf).
