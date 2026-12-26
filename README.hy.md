# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Տարբերակ՝ 0.1.1 · Վերջին թարմացում՝ 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Rust-ով գրված բնիկ սպեկտրոգրամների խմբագիր՝ աղմուկի նվազեցման և ձայնի հայտնաբերման պլագիններով։

Trade-free՝ առանց հետևման, առանց գովազդի, առանց հաշիվների, աշխատում է օֆլայն։

Նոր տարբերակի ստուգումը միայն ձեռքով է՝ `cargo run -- check-update` հրամանը կապվում է api.github.com-ի հետ, որը տեսնում է ձեր IP հասցեն. այն երբեք ինքնուրույն չի գործարկվում, ոչինչ չի ներբեռնում և չի տեղադրում (պահանջում է `curl`)։

## Կարգավիճակ

Ալֆա՝ պահոցը պարունակում է կառուցվածքը, տվյալների սխեման կամ առաջին օրինակները և մասնակցության ուղեցույցները։ Ստորև նշված շրջանակը պլանն է, ոչ թե այն, ինչ այսօր աշխատում է։

## Նախատեսված շրջանակ

- WAV բեռնիչ (hound), Հանի պատուհանով STFT (rustfft)՝ փորձարկված սինուսոիդի վրա, և հակադարձ STFT՝ overlap-add մեթոդով և կատարյալ վերականգնմամբ։
- Սպեկտրոգրամի արտապատկերում PNG ձևաչափով հրամանի տողից։
- Պլագիններ՝ սպեկտրալ հանման եղանակով աղմուկի մաքրում և էներգիայի վրա հիմնված ձայնային ակտիվության դետեկտոր, ընդ որում պլագինների ABI-ն (trait object կամ WASM) նկարագրված է `docs/plugins.md`-ում։
- Հրամանի տողի ընտրություն (`--select t0-t1,f0-f1 --delete`)՝ ժամանակ–հաճախականություն տիրույթների համար։
- FLAC և MP3 մուտք symphonia-ի միջոցով և բազմահարթակ CI (Windows, macOS, Linux)։

Սրանցից ոչինչ դեռ իրականացված չէ՝ յուրաքանչյուր կետ պատրաստի առաջադրանք է `ISSUES_GOOD_FIRST.md`-ում։

## Ներդրում արեք 5 րոպեում

1. Ֆորկ արեք այս պահոցը։
2. Պատճենեք `data/plugins/example.json`-ը `data/plugins/`-ի մեջ և խմբագրեք այն։
3. Գործարկեք `python scripts/validate.py`։
4. Բացեք pull request՝ տվյալների ներդրումները ծրագրավորում չեն պահանջում։

## Լավ առաջին առաջադրանքներ

Պատրաստի առաջադրանքների համար տե՛ս `ISSUES_GOOD_FIRST.md`-ը։

## Արտոնագիր

Կոդ՝ Apache-2.0։ Ներդրված տվյալներ՝ նշեք աղբյուրը. դրանք թողարկվում են նույն արտոնագրով, եթե ֆայլը այլ բան չի նշում։

## Աջակցություն

Եթե այս նախագիծը օգտակար է ձեզ, կարող եք [սուրճ հյուրասիրել ինձ](https://buymeacoffee.com/echo.of.the.strings)։

## Ներդրողներ

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Ավելացրեք ինքներդ ձեզ՝ ձեր pull request-ում գրելով `@all-contributors please add @you for data`։

## Որակ և անվտանգություն

Տեղում կատարված ստուգումներ (2026-12-18)՝

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings և cargo test --workspace՝ հաջող։
- `cargo audit`՝ չի գործարկվել (տեղադրված չէ ստուգման միջավայրում). կախվածությունները հետևվում են Dependabot-ի միջոցով։
- Վեբ էջ (`index.html`)՝ Lighthouse 12.8.2-ի գնահատականներ, չափված 2026-12-18-ին տեղական սերվերի վրա՝ առանց սեղմման, շարժական սարքի էմուլյացիայով և դանդաղեցված 4G ցանցով. արդյունավետություն 97, մատչելիություն 100, լավագույն փորձ 100, SEO 92։ «Որակ և անվտանգություն» երկխոսությունը բացվում է `index.html?calitate` կամ `#calitate` հասցեով և ցույց է տալիս այս գնահատականները՝ ուղղակի ձեր դիտարկիչում կատարված ստուգումների հետ միասին։
- Խոցելիությունների մասին հաղորդում՝ տե՛ս [SECURITY.md](SECURITY.hy.md) (alexio@trom.tf)։
