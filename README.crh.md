# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versiya: 0.1.0 · Soñki yañartuv: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Gürültüni azaltuv ve ses añlav plaginleri olğan, yerli Rust ile yazılğan spektrogramma redaktorı.

Trade-free: közetüv yoq, reklama yoq, hesaplar yoq, oflayn çalışa.

## Hal

Alfa: repozitoriyde yapı, malümat şeması yaki ilk misaller ve iştirak rehberleri bar. Aşağıdaki qapsam bir planıdır, bugün çalışqan şey degil.

## Planlaştırılğan qapsam

- WAV yükleyici (hound), sinus dalğası ile sınalğan Hann penceresi ile STFT (rustfft) ve üst-üste qoşuv usulı ile mükemmel yañıdan yapuv bergen tersine STFT.
- CLI vasıtasınen spektrogrammalarnıñ PNG olaraq çizilüvi.
- Plaginler: spektral çıqaruv ile gürültüni azaltuv ve enerjiye dayalı ses faaliyetini añlağıç; plagin ABI'si (trait object yaki WASM) `docs/plugins.md` dosyasında köstergen.
- Vaqıt–çoqluq bölgeleri içün CLI saylavı (`--select t0-t1,f0-f1 --delete`).
- symphonia vasıtasınen FLAC ve MP3 kirişi ve çoq platformalı CI (Windows, macOS, Linux).

Bunlarnıñ er birisi daa icra etilmedi: er bir mevzu `ISSUES_GOOD_FIRST.md` içinde azır bir vazifedir.

## 5 daqiqada iştirak etiñiz

1. Bu repozitoriyni fork etiñiz.
2. `data/plugins/example.json` dosyasını `data/plugins/` ağına köçiriñiz ve tarir etiñiz.
3. `python scripts/validate.py` komandasını çalıştırıñız.
4. Pull request açıñız — malümat iştiraki kodlamanı talap etmey.

## Yahşı ilk vazifeler

Azır vazifeler içün `ISSUES_GOOD_FIRST.md` dosyasına baqıñız.

## Lisenziya

Kod: MIT. İştirak etilgen malümat: menbasını kösteriñiz; dosya başqasını aytmasa, aynı lisenziya ile ayın.

## Destek

Bu proyekt faydalı olsa, [maña bir kofe alabilirsiñiz](https://buymeacoffee.com/echo.of.the.strings).

## İştirakçiler

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Pull request'ińizde `@all-contributors please add @you for data` yazıp kendinizni ekleñiz.
