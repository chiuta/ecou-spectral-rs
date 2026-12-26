# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Верзија: 0.1.1 · Последно ажурирање: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Природен уредувач на спектрограми во Rust со приклучоци за намалување на шум и откривање на глас.

Trade-free: без следење, без реклами, без сметки, работи офлајн.

Проверката за нова верзија е само рачна: `cargo run -- check-update` се поврзува со api.github.com, кој ја гледа вашата IP адреса; никогаш не се стартува сама и не презема ниту инсталира ништо (потребен е `curl`).

## Статус

Алфа: репозиториумот ја содржи структурата, шемата на податоците или првите примери и водичите за придонес. Опсегот подолу е план, а не она што работи денес.

## Планиран опсег

- WAV вчитувач (hound), STFT со Ханов прозорец (rustfft) тестиран на синусоида и инверзен STFT со преклопување и собирање (overlap-add) и совршена реконструкција.
- Исцртување на спектрограм во PNG од командната линија.
- Приклучоци: отстранување шум со спектрално одземање и детектор на гласовна активност заснован на енергија, со ABI на приклучоците (trait object или WASM) определен во `docs/plugins.md`.
- Избор од командната линија (`--select t0-t1,f0-f1 --delete`) за временско-фреквентни области.
- Влез FLAC и MP3 преку symphonia и меѓуплатформски CI (Windows, macOS, Linux).

Ништо од ова сѐ уште не е имплементирано: секоја ставка е готова задача во `ISSUES_GOOD_FIRST.md`.

## Придонесете за 5 минути

1. Направете fork на овој репозиториум.
2. Копирајте го `data/plugins/example.json` во `data/plugins/` и уредете го.
3. Извршете `python scripts/validate.py`.
4. Отворете pull request — придонесите со податоци не бараат програмирање.

## Лесни први задачи

Готови задачи погледнете во `ISSUES_GOOD_FIRST.md`.

## Лиценца

Код: Apache-2.0. Придонесени податоци: наведете го изворот; се објавуваат под иста лиценца, освен ако датотеката не каже поинаку.

## Поддршка

Ако овој проект ви е корисен, можете да [ми купите кафе](https://buymeacoffee.com/echo.of.the.strings).

## Придонесувачи

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додајте се себеси со `@all-contributors please add @you for data` во вашиот pull request.

## Квалитет и безбедност

Проверки извршени локално (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings и cargo test --workspace: успешно.
- `cargo audit`: не е извршен (не е инсталиран во околината за проверка); зависностите ги следи Dependabot.
- Веб-страница (`index.html`): резултати од Lighthouse 12.8.2 измерени на 2026-12-18 на локален сервер, без компресија, со емулација на мобилен уред и забавена 4G мрежа: перформанси 97, пристапност 100, најдобри практики 100, SEO 92. Дијалогот „Квалитет и безбедност“ се отвора со `index.html?calitate` или `#calitate` и ги прикажува овие резултати заедно со проверки направени директно во вашиот прелистувач.
- Пријавување на ранливости: видете [SECURITY.md](SECURITY.mk.md) (alexio@trom.tf).
