# Primae quaestiones bonae

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · **Latina**

- [ ] `main.rs` locum tenens cum oneratore WAV reponere (crate hound)
- [ ] STFT cum fenestra Hann (rustfft) implere et contra undam sinus probatione unitatis probare
- [ ] STFT inversam cum overlap-add implere et reconstructionem perfectam inspicere
- [ ] Plugin denoise per subtractionem spectralem addere
- [ ] Plugin simplex detectoris activitatis vocis ex energia addere
- [ ] Spectrogramma in PNG (crate image) ex CLI reddere
- [ ] ABI pluginorum (trait object vs. WASM) in docs/plugins.md definire
- [ ] CLI `--select t0-t1,f0-f1 --delete` pro regionibus temporis-frequentiae addere
- [ ] CI cross-platform (Windows, macOS, Linux) instituere
- [ ] Input FLAC et MP3 per symphonia addere

Omnes in GitHub crea cum `scripts/create_issues.sh` (CLI `gh` requirit).
