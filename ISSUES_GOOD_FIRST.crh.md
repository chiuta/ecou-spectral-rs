# Yahşı ilk issue'ler

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · **Qırımtatarca** · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Yer tutuvcı `main.rs`'ni WAV yükleyici ile almaştır (hound crate)
- [ ] Hann penceresi ile STFT icra et (rustfft) ve onı sinus dalğasına qarşı birim sına
- [ ] Overlap-add ile ters STFT icra et ve mükemmel keri qurulışnı tekşer
- [ ] Spektral çıqarma ile gürültü bastıruv plugin'ini qoş
- [ ] Adiy enerji-esaslı ses-faaliyeti tanıycı plugin'ini qoş
- [ ] CLI'den spektrogramnı PNG'ke bas (image crate)
- [ ] Plugin ABI'ni (trait object yaki WASM) docs/plugins.md içinde tanıt
- [ ] Zaman-tezlik bölgeleri içün CLI `--select t0-t1,f0-f1 --delete` qoş
- [ ] Çoq platformalı CI qur (Windows, macOS, Linux)
- [ ] symphonia vasıtasınen FLAC ve MP3 kirdisini qoş

Olarnıñ barısını GitHub'ta `scripts/create_issues.sh` ile yarat (`gh` CLI kerek).
