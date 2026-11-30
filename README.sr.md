# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0 · Последње ажурирање: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Изворни уређивач спектрограма написан у језику Rust са плагинима за смањење шума и откривање гласа.

Trade-free: без праћења, без реклама, без налога, ради ван мреже.

## Стање

Алфа: репозиторијум садржи структуру, шему података или прве примере и водиче за сараднике. Обим наведен у наставку је план, а не оно што данас ради.

## Планирани обим

- WAV учитавач (hound), STFT са Хановим прозором (rustfft) проверен на синусоиди и инверзни STFT са преклапањем и сабирањем и савршеном реконструкцијом.
- Исцртавање спектрограма у PNG из командне линије.
- Плагини: потискивање шума спектралним одузимањем и детектор гласовне активности заснован на енергији, са бинарним интерфејсом плагина (ABI; trait object или WASM) описаним у `docs/plugins.md`.
- Избор у командној линији (`--select t0-t1,f0-f1 --delete`) за временско-фреквенцијске области.
- FLAC и MP3 улаз преко symphonia и вишеплатформски CI (Windows, macOS, Linux).

Ништа од овога још није имплементирано: свака ставка је готов задатак у `ISSUES_GOOD_FIRST.md`.

## Придружите се за 5 минута

1. Направите fork овог репозиторијума.
2. Копирајте `data/plugins/example.json` у `data/plugins/` и уредите га.
3. Покрените `python scripts/validate.py`.
4. Отворите pull request — доприноси подацима не захтевају програмирање.

## Лаки први задаци

Готове задатке погледајте у `ISSUES_GOOD_FIRST.md`.

## Лиценца

Код: MIT. Достављени подаци: наведите њихов извор; објављују се под истом лиценцом осим ако датотека не каже другачије.

## Подршка

Ако је овај пројекат користан, можете [купити ми кафу](https://buymeacoffee.com/echo.of.the.strings).

## Сарадници

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Додајте себе тако што ћете у свом захтеву за повлачење (pull request) написати `@all-contributors please add @you for data`.
