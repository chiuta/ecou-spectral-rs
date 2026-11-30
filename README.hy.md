# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Տարբերակ՝ 0.1.0 · Վերջին թարմացում՝ 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Rust-ով գրված բնիկ սպեկտրոգրամների խմբագրիչ՝ աղմուկի նվազեցման և ձայնի հայտնաբերման պլագինների հետ։

Trade-free՝ առանց հետևման, առանց գովազդի, առանց հաշիվների, աշխատում է օֆլայն։

## Կարգավիճակ

Ալֆա՝ պահոցը պարունակում է կառուցվածքը, տվյալների սխեման կամ առաջին օրինակները և ներդրման ուղեցույցները։ Ստորև նշված շրջանակը ծրագիրն է, ոչ թե այն, ինչ աշխատում է այսօր։

## Նախատեսվող շրջանակ

- WAV բեռնիչ (hound), Հաննի պատուհանով STFT (rustfft)՝ ստուգված սինուսոիդով, և հակադարձ STFT՝ overlap-add-ով և կատարյալ վերակառուցմամբ։
- Սպեկտրոգրամի արտապատկերում PNG-ի CLI-ից։
- Պլագիններ՝ աղմուկի մաքրում սպեկտրալ հանումով և էներգիայի վրա հիմնված ձայնային ակտիվության դետեկտոր, պլագինների ABI-ն (trait օբյեկտ կամ WASM) նկարագրված է `docs/plugins.md`-ում։
- CLI ընտրություն (`--select t0-t1,f0-f1 --delete`) ժամանակ–հաճախականություն տիրույթների համար։
- FLAC և MP3 մուտք symphonia-ով, և բազմահարթակ CI (Windows, macOS, Linux)։

Սրանցից ոչինչ դեռ իրականացված չէ. յուրաքանչյուր կետ պատրաստի առաջադրանք է `ISSUES_GOOD_FIRST.md`-ում։

## Ներդրում արեք 5 րոպեում

1. Fork արեք այս պահոցը։
2. Պատճենեք `data/plugins/example.json`-ը `data/plugins/`-ի մեջ և խմբագրեք այն։
3. Գործարկեք `python scripts/validate.py`։
4. Բացեք pull request — տվյալների ներդրումները ծրագրավորում չեն պահանջում։

## Լավ առաջին առաջադրանքներ

Պատրաստի առաջադրանքների համար տե՛ս `ISSUES_GOOD_FIRST.md`։

## Արտոնագիր

Կոդ՝ MIT։ Ներդրված տվյալներ՝ նշեք դրանց աղբյուրը. դրանք հրապարակվում են նույն արտոնագրով, եթե ֆայլում այլ բան նշված չէ։

## Աջակցություն

Եթե այս նախագիծը օգտակար է, կարող եք [սուրճ հյուրասիրել ինձ](https://buymeacoffee.com/echo.of.the.strings)։

## Ներդրողներ

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Ավելացրեք ձեզ՝ ձեր pull request-ում գրելով `@all-contributors please add @you for data`։
