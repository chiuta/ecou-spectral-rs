# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versioni: 0.1.1 · Përditësuar së fundi: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Një redaktues spektrogramesh vendas në Rust, me shtojca për zvogëlimin e zhurmës dhe zbulimin e zërit.

Trade-free: pa gjurmim, pa reklama, pa llogari, funksionon pa internet.

Kontrolli për version të ri bëhet vetëm me dorë: `cargo run -- check-update` lidhet me api.github.com, i cili sheh adresën tuaj IP; nuk niset kurrë vetë dhe nuk shkarkon e nuk instalon asgjë (kërkon `curl`).

## Statusi

Alfa: depoja përmban strukturën, skemën e të dhënave ose shembujt e parë dhe udhëzuesit e kontributit. Qëllimi më poshtë është plani, jo ajo që funksionon sot.

## Qëllimi i planifikuar

- Një ngarkues WAV (hound), një STFT me dritare Hann (rustfft) e testuar mbi një sinusoidë, dhe një STFT e anasjellë me mbivendosje-mbledhje (overlap-add) dhe rindërtim të përsosur.
- Vizatimi i spektrogramit në PNG nga linja e komandës.
- Shtojca: heqja e zhurmës me zbritje spektrale dhe një zbulues i aktivitetit të zërit i bazuar te energjia, me ABI-n e shtojcave (trait object ose WASM) të përcaktuar në `docs/plugins.md`.
- Një përzgjedhje nga linja e komandës (`--select t0-t1,f0-f1 --delete`) për rajone kohë–frekuencë.
- Hyrje FLAC dhe MP3 përmes symphonia dhe CI shumëplatformësh (Windows, macOS, Linux).

Asnjë nga këto nuk është zbatuar ende: çdo pikë është një detyrë e gatshme te `ISSUES_GOOD_FIRST.md`.

## Kontribuo në 5 minuta

1. Bëj fork këtë depo.
2. Kopjo `data/plugins/example.json` te `data/plugins/` dhe redaktoje.
3. Ekzekuto `python scripts/validate.py`.
4. Hap një pull request — kontributet me të dhëna nuk kërkojnë programim.

## Detyra të mira për fillim

Shih `ISSUES_GOOD_FIRST.md` për detyra të gatshme.

## Licenca

Kodi: Apache-2.0. Të dhënat e kontribuara: trego burimin; ato publikohen nën të njëjtën licencë, përveç nëse skedari thotë ndryshe.

## Mbështetja

Nëse ky projekt të vlen, mund të [më qerasësh një kafe](https://buymeacoffee.com/echo.of.the.strings).

## Kontribuesit

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Shtoje veten me `@all-contributors please add @you for data` në pull request-in tënd.

## Cilësia dhe siguria

Kontrolle të ekzekutuara lokalisht (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings dhe cargo test --workspace: në rregull.
- `cargo audit`: nuk u ekzekutua (nuk është instaluar në mjedisin e verifikimit); varësitë ndiqen nga Dependabot.
- Faqja e internetit (`index.html`): pikët Lighthouse 12.8.2 të matura më 2026-12-18 në një server lokal, pa kompresim, me emulim të pajisjes mobile dhe rrjet 4G të ngadalësuar: performanca 97, qasshmëria 100, praktikat më të mira 100, SEO 92. Dialogu «Cilësia dhe siguria» hapet me `index.html?calitate` ose `#calitate` dhe i shfaq këto pikë së bashku me kontrolle të bëra drejtpërdrejt në shfletuesin tënd.
- Raportimi i cenueshmërive: shih [SECURITY.md](SECURITY.sq.md) (alexio@trom.tf).
