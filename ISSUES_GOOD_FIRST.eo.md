# Bonaj unuaj problemoj

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · **Esperanto** · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Anstataŭigi la lokokupilan `main.rs` per WAV-ŝargilo (kesto hound)
- [ ] Realigi STFT kun Hann-fenestro (rustfft) kaj unuotesti ĝin kontraŭ sinusa ondo
- [ ] Realigi inversan STFT kun overlap-add kaj kontroli perfektan rekonstruon
- [ ] Aldoni kromprogramon de spektra subtraho por bruo-forigo
- [ ] Aldoni simplan kromprogramon de voĉa aktiveco-detektilo bazita sur energio
- [ ] Bildigi la spektrogramon kiel PNG (kesto image) el la CLI
- [ ] Difini la ABI de kromprogramoj (trajta objekto kontraŭ WASM) en docs/plugins.md
- [ ] Aldoni CLI `--select t0-t1,f0-f1 --delete` por tempo-frekvencaj regionoj
- [ ] Starigi plursistemajn CI (Windows, macOS, Linukso)
- [ ] Aldoni enigon de FLAC kaj MP3 per symphonia

Kreu ilin ĉiujn en GitHub per `scripts/create_issues.sh` (bezonas la CLI `gh`).
