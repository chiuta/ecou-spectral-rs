# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версия: 0.1.1 · Последнее обновление: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативный редактор спектрограмм на Rust с плагинами для шумоподавления и обнаружения голоса.

Trade-free: без слежки, без рекламы, без учётных записей, работает офлайн.

Проверка новой версии выполняется только вручную: `cargo run -- check-update` обращается к api.github.com, который видит ваш IP-адрес; сама она никогда не запускается, ничего не скачивает и не устанавливает (нужен `curl`).

## Статус

Альфа: репозиторий содержит структуру, схему данных или первые примеры и руководства по участию. Описанный ниже объём — это план, а не то, что работает сегодня.

## Планируемый объём

- Загрузчик WAV (hound), STFT с окном Ханна (rustfft), проверенное на синусоиде, и обратное STFT с перекрытием и сложением (overlap-add) и идеальным восстановлением.
- Отрисовка спектрограммы в PNG из командной строки.
- Плагины: шумоподавление методом спектрального вычитания и детектор голосовой активности на основе энергии; ABI плагинов (trait object или WASM) описан в `docs/plugins.md`.
- Выбор в командной строке (`--select t0-t1,f0-f1 --delete`) для частотно-временных областей.
- Ввод FLAC и MP3 через symphonia и кроссплатформенный CI (Windows, macOS, Linux).

Ничего из этого ещё не реализовано: каждый пункт — готовая задача в `ISSUES_GOOD_FIRST.md`.

## Внесите вклад за 5 минут

1. Сделайте форк этого репозитория.
2. Скопируйте `data/plugins/example.json` в `data/plugins/` и отредактируйте его.
3. Запустите `python scripts/validate.py`.
4. Откройте pull request — для вклада в данные программирование не нужно.

## Простые задачи для начала

Готовые задачи смотрите в `ISSUES_GOOD_FIRST.md`.

## Лицензия

Код: Apache-2.0. Добавленные данные: укажите источник; они выпускаются под той же лицензией, если файл не говорит иного.

## Поддержка

Если этот проект вам полезен, вы можете [угостить меня кофе](https://buymeacoffee.com/echo.of.the.strings).

## Участники

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Добавьте себя с помощью `@all-contributors please add @you for data` в своём pull request.

## Качество и безопасность

Проверки, выполненные локально (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings и cargo test --workspace: успешно.
- `cargo audit`: не запускался (не установлен в среде проверки); зависимости отслеживает Dependabot.
- Веб-страница (`index.html`): оценки Lighthouse 12.8.2, измеренные 2026-12-18 на локальном сервере без сжатия, с эмуляцией мобильного устройства и замедленной сетью 4G: производительность 97, доступность 100, лучшие практики 100, SEO 92. Диалог «Качество и безопасность» открывается с помощью `index.html?calitate` или `#calitate` и показывает эти оценки вместе с проверками, выполненными прямо в вашем браузере.
- Сообщения об уязвимостях: см. [SECURITY.md](SECURITY.ru.md) (alexio@trom.tf).
