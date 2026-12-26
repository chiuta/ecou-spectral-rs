# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versiya: 0.1.1 · Soñki yañartuv: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Rust ile yazılğan, gürültüni azaltuv ve ses añlav eklentilerine malik yerli spektrogram redaktorı.

Trade-free: közetüv yoq, reklama yoq, hesap yoq, internetsiz çalışa.

Yañı versiyanı teşkerüv tek elnen yapıla: `cargo run -- check-update` api.github.com ile bağlana, o siziñ IP adresiñizni köre; öz-özünden iç çalışmay, iç bir şey endirmey ve qurmay (`curl` kerek).

## Vaziyet

Alfa: repozitoriyde yapı, malümat şeması yaki ilk misaller ve iştirak rehberleri bar. Aşağıdaki çerçeve bir plandır, bügün çalışqan şey degil.

## Planlanğan çerçeve

- WAV yükleyici (hound), Hann penceresi ile STFT (rustfft; sinus dalğasında sınalğan) ve overlap-add ile mükemmel yañıdan qurulğan ters STFT.
- Spektrogramnı komanda satırından PNG olaraq çizüv.
- Eklentiler: spektral çıqarıv ile gürültüni azaltuv ve energiyağa esaslanğan ses faaliyeti detektorı; eklentiniñ ABI'si (trait object yaki WASM) `docs/plugins.md` faylında köstergen.
- Vaqıt–frekans bölgeleri içün komanda satırı seçimi (`--select t0-t1,f0-f1 --delete`).
- symphonia vastasınen FLAC ve MP3 kirişi ve platformalar arası CI (Windows, macOS, Linux).

Bulardan hiç biri daa amelge keçirilmegen: er bir madde `ISSUES_GOOD_FIRST.md` faylında azır bir vazifedir.

## 5 daqiqada iştirak etiñiz

1. Bu repozitoriyni fork etiñiz.
2. `data/plugins/example.json` faylını `data/plugins/` klasörine kopiyalañız ve tüzetiñiz.
3. `python scripts/validate.py` komandasını çalıştırıñız.
4. Pull request açıñız — malümat iştiraki içün programlav kerek degil.

## İlk adımlar içün yahşı vazifeler

Azır vazifeler içün `ISSUES_GOOD_FIRST.md` faylına baqıñız.

## Lisenziya

Kod: Apache-2.0. İştirak etilgen malümat: menbasını kösteriñiz; fayl başqa türlü demese, aynı lisenziya altında yayınlana.

## Destek

Bu proyekt sizge faydalı olsa, [maña bir qave alıp bere bilesiñiz](https://buymeacoffee.com/echo.of.the.strings).

## İştirakçiler

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Pull request'iñizde `@all-contributors please add @you for data` yazıp özüñizni ekleñiz.

## Keyfiyet ve emniyet

Yerinde çalıştırılğan teşkerüvler (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings ve cargo test --workspace: muvaffaqiyetli.
- `cargo audit`: çalıştırılmadı (teşkerüv muhitinde qurulmağan); bağlılıqlar Dependabot ile közetile.
- Web saifesi (`index.html`): Lighthouse 12.8.2 balları 2026-12-18 tarihinde yerli serverde, sıqıştırmasız, mobil emulyatsiya ve yavaşlatılğan 4G şebekesi ile ölçülgen: performans 97, erişilebilirlik 100, eñ yahşı tecribeler 100, SEO 92. «Keyfiyet ve emniyet» diyalogı `index.html?calitate` yaki `#calitate` ile açıla ve bu ballarnı, doğrudan öz brauzeriñizde yapılğan teşkerüvler ile beraber köstere.
- Zayıflıqlar aqqında haber bermek içün [SECURITY.md](SECURITY.crh.md) faylına baqıñız (alexio@trom.tf).
