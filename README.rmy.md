# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0 · Palutno nevipe: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Nativo editori le spektrogramengo ande Rust, le plaginurya vash te phagel o shukhipe thaj te arakhel o glaso.

Trade-free: bi tracking, bi reklame, bi akaunturya, kerel buti offline.

## Stare

Alfa: o repozitori si la struktura, i skema le datumengiri vaj le arkhe misalyi thaj le ghidurya vash le kontribuitorya. O skop telal si o plano, na so kerel adaleske.

## Planuime skop

- Loader WAV (hound), STFT le prozoresa Hann (rustfft) testime pe sinusoida, thaj STFT pale kerdo le overlap-add thaj perfekto rekonstruktsia.
- Rendering le spektrogramengo ande PNG andar o CLI.
- Plaginurya: denoising le spektralo subtraktsiasa thaj detektori le glasosko pe energia, le ABI le plaginengo (trait object vaj WASM) kerdo ando `docs/plugins.md`.
- Selektsia CLI (`--select t0-t1,f0-f1 --delete`) vash le regiunya vriama–frekventsa.
- Input FLAC thaj MP3 prekal symphonia thaj CI pe but platformi (Windows, macOS, Linux).

Ni jekh kathar adava nai kerdo ankamaj: sa jekh si kerdi buti ando `ISSUES_GOOD_FIRST.md`.

## Kontribuisar ande 5 minutuya

1. Kher fork le kale repozitoriesko.
2. Kopiisar o `data/plugins/example.json` ando `data/plugins/` thaj redaktisar les.
3. Duminc o `python scripts/validate.py`.
4. Putar pull request — le kontributsiye le datumengere na kamen programimo.

## Lashe arkhe buti

Dikh o `ISSUES_GOOD_FIRST.md` vash kerde buti.

## Licenca

Kodo: MIT. Kontribuime datumi: phen lengo sursa; si dine tel i ekh licenca, ge kana o fisiero na phenel aver.

## Sprizinipe

Te si lashi kado proiekto, shaj [kines mange kafa](https://buymeacoffee.com/echo.of.the.strings).

## Kontribuitorya

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Thov tut korkoro le `@all-contributors please add @you for data` ando pull request.
