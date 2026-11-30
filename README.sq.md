# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0 · Përditësimi i fundit: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Një redaktues spektrogramesh natyral në Rust me shtojca për reduktimin e zhurmës dhe zbulimin e zërit.

Trade-free: pa gjurmim, pa reklama, pa llogari, punon pa internet.

## Gjendja

Alfa: depoja përmban strukturën, skemën e të dhënave ose shembujt e parë dhe udhëzuesit e kontributit. Fushëveprimi më poshtë është plani, jo ajo që funksionon sot.

## Fushëveprimi i planifikuar

- Një ngarkues WAV (hound), një STFT me dritare Hann (rustfft) i testuar me një valë sinusoidale, dhe një STFT i anasjellë me overlap-add dhe rindërtim të përsosur.
- Vizatimi i spektrogramit në PNG nga CLI.
- Shtojca: heqje e zhurmës me zbritje spektrale dhe një detektor i aktivitetit të zërit i bazuar te energjia, me ABI-n e shtojcave (objekt trait ose WASM) të përcaktuar në `docs/plugins.md`.
- Një përzgjedhje në CLI (`--select t0-t1,f0-f1 --delete`) për rajone kohë–frekuencë.
- Hyrje FLAC dhe MP3 përmes symphonia, dhe CI ndërplatformësh (Windows, macOS, Linux).

Asgjë nga kjo nuk është zbatuar ende: çdo pikë është një detyrë e gatshme te `ISSUES_GOOD_FIRST.md`.

## Kontribuo për 5 minuta

1. Bëj fork këtë depo.
2. Kopjo `data/plugins/example.json` te `data/plugins/` dhe redaktoje.
3. Ekzekuto `python scripts/validate.py`.
4. Hap një pull request — kontributet me të dhëna nuk kërkojnë programim.

## Detyra të mira për fillim

Shih `ISSUES_GOOD_FIRST.md` për detyra të gatshme.

## Licenca

Kodi: MIT. Të dhënat e kontribuara: tregoni burimin e tyre; ato publikohen me të njëjtën licencë, përveç nëse skedari thotë ndryshe.

## Mbështetje

Nëse ky projekt të vlen, mund të [më qerasësh një kafe](https://buymeacoffee.com/echo.of.the.strings).

## Kontribuesit

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Shtoje veten me `@all-contributors please add @you for data` në pull request-in tënd.
