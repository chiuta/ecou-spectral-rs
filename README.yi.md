# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

ווערסיע: 0.1.0 · לעצטע דערנייערונג: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> אַ נאַטיווער ספּעקטראָגראַם־רעדאַקטאָר אין Rust מיט פּלאַגינס פֿאַר ליאַרעם־רעדוקציע און שטימע־דעטעקציע.

Trade-free: אָן נאָכפֿאָלגן, אָן רעקלאַמעס, אָן קאָנטאָס, ארבעט אָפֿלײַן.

## סטאַטוס

אַלפֿאַ: דער ריפּאָזיטאָריום האַלט די סטרוקטור, די דאַטן־סכעמע אָדער די ערשטע ביישפּילן און די גידן פֿאַר מיטארבעטער. דער אומפֿאַנג אונטן איז דער פּלאַן, נישט וואָס ארבעט הײַנט.

## פּלאַנירטער אומפֿאַנג

- אַ WAV־לאָדער (hound), אַן STFT מיט אַ האַן־פֿענצטער (rustfft) געטעסט מיט אַ סינוס־כוואַליע, און אַן ינווערסער STFT מיט overlap-add און פּערפֿעקטער רעקאָנסטרוקציע.
- רענדערן פֿון אַ ספּעקטראָגראַם אין PNG פֿון דער CLI.
- פּלאַגינס: ליאַרעם־רעדוקציע דורך ספּעקטראַלער אָפּצי און אַן ענערגיע־באַזירטער דעטעקטאָר פֿון שטימע־אַקטיוויטעט, מיט דער פּלאַגין־ABI (trait־אָביעקט אָדער WASM) באַשריבן אין `docs/plugins.md`.
- אַ CLI־אויסוואַל (`--select t0-t1,f0-f1 --delete`) פֿאַר צײַט–פֿרעקווענץ־געביטן.
- FLAC און MP3 אינפּוט דורך symphonia, און קראָס־פּלאַטפֿאָרמע CI (Windows, macOS, Linux).

גאָרנישט פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַ גרייטע אויפֿגאַבע אין `ISSUES_GOOD_FIRST.md`.

## מיטארבעט אין 5 מינוט

1. מאַך אַ fork פֿון דעם ריפּאָזיטאָריום.
2. קאָפּיר `data/plugins/example.json` אין `data/plugins/` און רעדאַקטיר עס.
3. לויף `python scripts/validate.py`.
4. עפֿן אַ pull request — דאַטן־ביישטײַערונגען דאַרפֿן נישט קיין פּראָגראַמירן.

## גוטע ערשטע אויפֿגאַבעס

זע `ISSUES_GOOD_FIRST.md` פֿאַר גרייטע אויפֿגאַבעס.

## ליצענץ

קאָד: MIT. באַיגעטראָגענע דאַטן: גיב אָן זייער מקור; זיי ווערן ארויסגעגעבן אונטער דער זעלבער ליצענץ, סײַדן דער טעקע זאָגט אַנדערש.

## שטיצע

אויב דער פּראָיעקט איז נוציק, קענסטו מיר [קויפֿן אַ קאַווע](https://buymeacoffee.com/echo.of.the.strings).

## מיטארבעטער

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

לייג זיך צו מיט `@all-contributors please add @you for data` אין דײַן pull request.
