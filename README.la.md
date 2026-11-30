# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

Versio: 0.1.0 · Ultima renovatio: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Editor spectrogrammatum nativus in Rust, cum additamentis ad strepitum minuendum et vocem deprehendendam.

Trade-free: sine vestigatione, sine publicitate, sine rationibus, sine retiaculo operatur.

## Status

Alpha: repositorium structuram, schema datorum vel prima exempla et ductus conferendi continet. Ambitus infra scriptus est consilium, non id quod hodie operatur.

## Ambitus destinatus

- Onerator WAV (hound), STFT cum fenestra Hann (rustfft) ad undam sinusoidalem probata, et STFT inversa cum overlap-add et reconstructione perfecta.
- Spectrogrammatis in PNG ex CLI depictio.
- Additamenta: strepitus remotio per subtractionem spectralem et detector actionis vocalis ad energiam fundatus, cum ABI additamentorum (obiectum trait vel WASM) in `docs/plugins.md` definita.
- Selectio per CLI (`--select t0-t1,f0-f1 --delete`) pro regionibus temporis–frequentiae.
- Ingressus FLAC et MP3 per symphonia, et CI multiplatformis (Windows, macOS, Linux).

Nihil horum nondum perfectum est: unumquodque est opus paratum in `ISSUES_GOOD_FIRST.md`.

## Confer intra 5 minuta

1. Biffurca hoc repositorium (fork).
2. Exscribe `data/plugins/example.json` in `data/plugins/` et eum muta.
3. Exsequere `python scripts/validate.py`.
4. Aperi pull request — collationes datorum programmationem non requirunt.

## Prima opera bona

Vide `ISSUES_GOOD_FIRST.md` ad opera parata.

## Licentia

Codex: MIT. Data collata: fontem eorum indica; sub eadem licentia eduntur, nisi tabella aliter dicit.

## Auxilium

Si hoc propositum utile est, potes mihi [capulum emere](https://buymeacoffee.com/echo.of.the.strings).

## Collaboratores

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Te ipsum adde per `@all-contributors please add @you for data` in pull request tuo.
