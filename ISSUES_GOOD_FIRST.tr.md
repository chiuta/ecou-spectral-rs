# İlk katkı için uygun sorunlar

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Yer tutucu `main.rs` dosyasını bir WAV yükleyiciyle (hound kasası) değiştirin
- [ ] Hann pencereli STFT uygulayın ve bir sinüs dalgasına karşı birim testi yazın
- [ ] Örtüşme-toplamlı ters STFT uygulayın ve mükemmel yeniden oluşumu denetleyin
- [ ] Spektral çıkarma ile gürültü azaltan bir eklenti ekleyin
- [ ] Basit, enerji tabanlı bir ses etkinliği algılayıcı eklentisi ekleyin
- [ ] Spektrogramı CLI'dan PNG olarak (image kasası) çizdirin
- [ ] docs/plugins.md içinde eklenti ABI'sini (trait nesnesi ya da WASM) tanımlayın
- [ ] Zaman-frekans bölgeleri için bir CLI `--select t0-t1,f0-f1 --delete` ekleyin
- [ ] Çapraz platform CI kurun (Windows, macOS, Linux)
- [ ] symphonia ile FLAC ve MP3 girdisi ekleyin

Hepsini `scripts/create_issues.sh` ile GitHub'da oluşturun (`gh` CLI gerekir).
