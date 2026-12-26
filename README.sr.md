# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Верзија: 0.1.1 · Последње ажурирање: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Нативни уређивач спектрограма у Rust-у са плагинима за смањење шума и откривање гласа.

Trade-free: без праћења, без реклама, без налога, ради офлајн.

Провера нове верзије је само ручна: `cargo run -- check-update` контактира api.github.com, који види вашу IP адресу; никада се не покреће сама и ништа не преузима нити инсталира (потребан је `curl`).

## Статус

Алфа: репозиторијум садржи структуру, шему података или прве примере и водиче за допринос. Обим наведен испод је план, а не оно што данас ради.

## Планирани обим

- WAV учитавач (hound), STFT са Хановим прозором (rustfft) тестиран на синусоиди и инверзни STFT са преклапањем и сабирањем (overlap-add) и савршеном реконструкцијом.
- Исцртавање спектрограма у PNG из командне линије.
- Плагини: уклањање шума спектралним одузимањем и детектор гласовне активности заснован на енергији, са ABI-јем плагина (trait object или WASM) описаним у `docs/plugins.md`.
- Избор у командној линији (`--select t0-t1,f0-f1 --delete`) за временско-фреквентне области.
- Улаз FLAC и MP3 преко symphonia и вишеплатформски CI (Windows, macOS, Linux).

Ништа од овога још није имплементирано: свака ставка је готов задатак у `ISSUES_GOOD_FIRST.md`.

## Допринесите за 5 минута

1. Направите форк овог репозиторијума.
2. Копирајте `data/plugins/example.json` у `data/plugins/` и уредите га.
3. Покрените `python scripts/validate.py`.
4. Отворите pull request — за доприносе подацима није потребно програмирање.

## Лаки задаци за почетак

Готове задатке погледајте у `ISSUES_GOOD_FIRST.md`.

## Лиценца

Код: Apache-2.0. Достављени подаци: наведите извор; објављују се под истом лиценцом осим ако датотека не каже другачије.

## Подршка

Ако вам је овај пројекат користан, можете да [ме частите кафом](https://buymeacoffee.com/echo.of.the.strings).

## Сарадници

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додајте себе помоћу `@all-contributors please add @you for data` у свом pull request-у.

## Квалитет и безбедност

Провере извршене локално (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings и cargo test --workspace: успешно.
- `cargo audit`: није покренут (није инсталиран у окружењу за проверу); зависности прати Dependabot.
- Веб страница (`index.html`): Lighthouse 12.8.2 резултати измерени 2026-12-18 на локалном серверу, без компресије, са емулацијом мобилног уређаја и успореном 4G мрежом: перформансе 97, приступачност 100, најбоље праксе 100, SEO 92. Дијалог „Квалитет и безбедност” отвара се помоћу `index.html?calitate` или `#calitate` и приказује ове резултате заједно са проверама обављеним управо у вашем прегледачу.
- Пријављивање рањивости: погледајте [SECURITY.md](SECURITY.sr.md) (alexio@trom.tf).
