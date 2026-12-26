# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina** · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versio: 0.1.1 · Ultima renovatio: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Editor spectrogrammatum nativus in Rust, cum additamentis ad strepitum minuendum et vocem deprehendendam.

Trade-free: sine vestigatione, sine publicitate, sine rationibus, sine rete operatur.

Nova versio tantum manu quaeritur: `cargo run -- check-update` cum api.github.com coniungitur, quod inscriptionem IP tuam videt; numquam sponte currit nec quicquam deducit aut instituit (`curl` requirit).

## Status

Alpha: repositorium structuram, schema datorum vel prima exempla et ductus ad conferendum continet. Ambitus infra descriptus consilium est, non id quod hodie operatur.

## Ambitus propositus

- Onerator WAV (hound), STFT cum fenestra Hann (rustfft) in unda sinusoidali probata, et STFT inversa cum overlap-add et reconstructione perfecta.
- Spectrogramma in PNG ex linea mandatorum reddere.
- Additamenta: strepitus remotio per subtractionem spectralem et detector actionis vocalis in energia fundatus, cum ABI additamentorum (trait object vel WASM) in `docs/plugins.md` definita.
- Selectio in linea mandatorum (`--select t0-t1,f0-f1 --delete`) pro regionibus temporis–frequentiae.
- Input FLAC et MP3 per symphonia, et CI pro pluribus suggestis (Windows, macOS, Linux).

Nihil horum nondum perfectum est: quaeque res est munus paratum in `ISSUES_GOOD_FIRST.md`.

## Confer intra 5 minuta

1. Fac fork huius repositorii.
2. Exscribe `data/plugins/example.json` in `data/plugins/` et eum muta.
3. Exsequere `python scripts/validate.py`.
4. Aperi pull request — collationes datorum programmationem non requirunt.

## Prima munera bona

Vide `ISSUES_GOOD_FIRST.md` pro muneribus paratis.

## Licentia

Codex: Apache-2.0. Data collata: fontem indica; sub eadem licentia eduntur, nisi fasciculus aliter dicit.

## Auxilium

Si hoc propositum tibi utile est, potes mihi [coffeam emere](https://buymeacoffee.com/echo.of.the.strings).

## Collatores

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Adde te ipsum per `@all-contributors please add @you for data` in tuo pull request.

## Qualitas et securitas

Probationes localiter factae (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings et cargo test --workspace: bene.
- `cargo audit`: non actum (in ambitu probationis non installatum); dependentiae a Dependabot observantur.
- Pagina interretialis (`index.html`): puncta Lighthouse 12.8.2 die 2026-12-18 in servo locali mensa, sine compressione, cum aemulatione machinae mobilis et rete 4G retardato: effectus 97, accessibilitas 100, optimae consuetudines 100, SEO 92. Dialogus «Qualitas et securitas» aperitur per `index.html?calitate` vel `#calitate` et haec puncta ostendit una cum probationibus in ipso tuo navigatore factis.
- Vulnerabilitates nuntiare: vide [SECURITY.md](SECURITY.la.md) (alexio@trom.tf).
