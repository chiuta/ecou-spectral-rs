# Good first issues

**English** · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Replace the placeholder `main.rs` with a WAV loader (hound crate)
- [ ] Implement STFT with a Hann window (rustfft) and unit-test it against a sine wave
- [ ] Implement inverse STFT with overlap-add and check perfect reconstruction
- [ ] Add a spectral-subtraction denoise plugin
- [ ] Add a simple energy-based voice-activity detector plugin
- [ ] Render the spectrogram to PNG (image crate) from the CLI
- [ ] Define the plugin ABI (trait object vs. WASM) in docs/plugins.md
- [ ] Add a CLI `--select t0-t1,f0-f1 --delete` for time-frequency regions
- [ ] Set up cross-platform CI (Windows, macOS, Linux)
- [ ] Add FLAC and MP3 input via symphonia

Create them all on GitHub with `scripts/create_issues.sh` (needs the `gh` CLI).
