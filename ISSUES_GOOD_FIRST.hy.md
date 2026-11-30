# Լավ առաջին խնդիրներ

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Փոխարինել `main.rs`-ի տեղապահը WAV բեռնիչով (hound crate)
- [ ] Իրականացնել STFT Hann պատուհանով (rustfft) և միավորային թեստ անել սինուսոիդի դեմ
- [ ] Իրականացնել հակադարձ STFT overlap-add-ով և ստուգել կատարյալ վերակառուցումը
- [ ] Ավելացնել սպեկտրալ հանումով աղմկաչեզոքացման plugin
- [ ] Ավելացնել պարզ էներգիայի վրա հիմնված ձայնային ակտիվության դետեկտորի plugin
- [ ] CLI-ից սպեկտրոգրամը ցուցադրել PNG-ով (image crate)
- [ ] docs/plugins.md-ում սահմանել plugin ABI-ն (trait object ընդդեմ WASM)
- [ ] Ավելացնել CLI `--select t0-t1,f0-f1 --delete` ժամանակ-հաճախականություն տիրույթների համար
- [ ] Կարգավորել հարթակների միջև CI (Windows, macOS, Linux)
- [ ] Ավելացնել FLAC և MP3 մուտք symphonia-ի միջոցով

Ստեղծեք դրանք բոլորը GitHub-ում `scripts/create_issues.sh`-ով (պահանջում է `gh` CLI)։
