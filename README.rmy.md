# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versija: 0.1.1 · Agorutno nevjaripen: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Nativno editori vaš spektrogrami ande Rust, pluginenca vaš redukcija e šumoski thaj vaš detekcija e glasoski.

Trade-free: bi urmarimos, bi reklamengo, bi konto, kerel buti bi internet.

Nevi versija rodel pes numaj vastesa: `cargo run -- check-update` phandel pes le api.github.com-esa, savo dikhel tiri IP-adresa; nikana na startol korkoro, thaj khanči na lel tele thaj na instalisarel (trubul `curl`).

## Statuso

Alfa: ando repozitorijumo si e struktura, e shema e datengi vaj e prve misala thaj e ghidurja vaš e kontribucije. O obimo tele si o plano, na so kerel buti adjes.

## Planime obimo

- Jekh WAV loaderi (hound), jekh STFT e Hann prozoresa (rustfft) probime pe jekh sinusoida, thaj jekh pale STFT e overlap-add thaj perfektno rekonstrukcija.
- Spektrogrami ande PNG katar o CLI.
- Plugini: redukcija e šumoski prin spektralno subtrakcija thaj jekh detektori e glasoski (voice activity) pe bazo e energija, e plugin ABI-sa (trait object vaj WASM) ramome ande `docs/plugins.md`.
- Jekh CLI alosaripen (`--select t0-t1,f0-f1 --delete`) vaš e regiji vaxt–frekvencija.
- FLAC thaj MP3 input prin symphonia, thaj CI vaš sa e platformi (Windows, macOS, Linux).

Khanči katar kava naj akana kerdo: sako punkto si jekh taska pregatime ande `ISSUES_GOOD_FIRST.md`.

## Ker kontribucija ande 5 minutura

1. Ker jekh fork katar kava repozitorijumo.
2. Kopirisar `data/plugins/example.json` ande `data/plugins/` thaj redaktisar les.
3. Startosar `python scripts/validate.py`.
4. Putar jekh pull request — vaš e datengi kontribucije naj trubul programipen.

## Lašhe prve taske

Dikh `ISSUES_GOOD_FIRST.md` vaš e pregatime taske.

## Licenca

Kodo: Apache-2.0. E datura so si dine: ramo o izvori; si publikime tel e ista licenca, te naj aver ramome ando fajlo.

## Podrška

Te kava projekto si tuke kuč, šaj [ćines mange jekh kafa](https://buymeacoffee.com/echo.of.the.strings).

## Kontributorja

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Ćhuv tut korkoro e `@all-contributors please add @you for data` ande tiro pull request.

## Kvaliteta thaj sigurnost

Kontroli kerde lokalno (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings thaj cargo test --workspace: ok.
- `cargo audit`: na startime (naj instalime ando kontrolako ambijento); e dependencije si urmarime katar o Dependabot.
- Web pagina (`index.html`): Lighthouse 12.8.2 skori mesurime ando 2026-12-18 pe jekh lokalno server, bi kompresija, e mobilno emulacijasa thaj e spori 4G mreža: performansa 97, dostupnost 100, lašhe praktike 100, SEO 92. O dijalogo „Kvaliteta thaj sigurnost” putrel pes e `index.html?calitate` vaj `#calitate` thaj sikavel kala skori khetane e kontrolenca kerde direkt ando tiro brauzero.
- Te phenes jekh vulnerabilitet: dikh [SECURITY.md](SECURITY.rmy.md) (alexio@trom.tf).
