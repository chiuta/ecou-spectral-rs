# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

ווערסיע: 0.1.0 · לעצטער אַפּדעיט: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> אַ נאַטיווער רעדאַקטאָר פֿון ספּעקטראָגראַמען אין Rust מיט פּלאַגינס פֿאַר רעדוצירן ראַש און דערקענען שטימע.

Trade-free: אָן נאָכשפּירן, אָן רעקלאַמעס, אָן קאָנטאָס, אַרבעט אָן אינטערנעץ.

## סטאַטוס

אַלפֿע: דער ריפּאָזיטאָרי האַלט די סטרוקטור, די דאַטן־סכעמע אָדער די ערשטע ביישפּילן און די גידן פֿאַר מיטאַרבעט. די ראַם אונטן איז דער פּלאַן, נישט וואָס אַרבעט הײַנט.

## געפּלאַנטע ראַם

- אַ WAV־לאָדער (hound), אַן STFT מיט אַ האַן־פֿענצטער (rustfft) געפּרוּווט אויף אַ סינוס־כוואַליע, און אַן אומגעקערטער STFT מיט overlap-add און פּערפֿעקטער רעקאָנסטרוקציע.
- רענדערן פֿון אַ ספּעקטראָגראַם אין PNG פֿון דער באַפֿעלן־שורה.
- פּלאַגינס: ראַש־רעדוצירן דורך ספּעקטראַלן אָפּרעכענען און אַ דעטעקטאָר פֿון שטימע־אַקטיוויטעט באַזירט אויף ענערגיע, מיטן ABI פֿון די פּלאַגינס (trait object אָדער WASM) באַשריבן אין `docs/plugins.md`.
- אַ סעלעקציע פֿון דער באַפֿעלן־שורה (`--select t0-t1,f0-f1 --delete`) פֿאַר צײַט־פֿרעקווענץ־געגנטן.
- FLAC און MP3 אַרײַנגאַנג דורך symphonia, און CI פֿאַר פֿאַרשידענע פּלאַטפֿאָרמס (Windows, macOS, Linux).

גאָרנישט פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַ גרײטע אויפֿגאַבע אין `ISSUES_GOOD_FIRST.md`.

## מיטאַרבעטן אין 5 מינוט

1. מאַכט אַ פֿאָרק פֿון דעם ריפּאָזיטאָרי.
2. קאָפּירט `data/plugins/example.json` אין `data/plugins/` און רעדאַקטירט עס.
3. לויפֿט `python scripts/validate.py`.
4. עפֿנט אַ pull request — מיטאַרבעט מיט דאַטן דאַרף נישט קיין פּראָגראַמירן.

## גוטע ערשטע אויפֿגאַבעס

זעט `ISSUES_GOOD_FIRST.md` פֿאַר גרײטע אויפֿגאַבעס.

## דערלויבעניש

קאָד: Apache-2.0. באַשטײַערטע דאַטן: גיט אָן דעם מקור; זיי ווערן אַרויסגעגעבן אונטער דער זעלבער דערלויבעניש סײַדן די טעקע זאָגט אַנדערש.

## שטיצע

אויב דאָס פּראָיעקט איז נוציק פֿאַר אײַך, קענט איר [מיר קויפֿן אַ קאַווע](https://buymeacoffee.com/echo.of.the.strings).

## מיטאַרבעטער

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

לייגט זיך צו מיט `@all-contributors please add @you for data` אין אײַער pull request.

## קוואַליטעט און זיכערקייט

טשעקס וואָס זענען געלאָפֿן לאָקאַל (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings און cargo test --workspace: אין אָרדענונג.
- `cargo audit`: נישט געלאָפֿן (נישט אינסטאַלירט אין דער טשעק־סבֿיבֿה); די אָפּהענגיקייטן ווערן נאָכגעפֿאָלגט דורך Dependabot.
- וועב־בלאַט (`index.html`): Lighthouse 12.8.2 ריזולטאַטן געמאָסטן 2026-12-18 אויף אַ לאָקאַלן סערווער, אָן קאָמפּרעסיע, מיט מאָביל־עמולאַציע און פֿאַרלאַנגזאַמטן 4G־נעץ: פּערפֿאָרמאַנס 97, צוטריטלעכקייט 100, בעסטע פּראַקטיקעס 100, SEO 92. דער דיאַלאָג „קוואַליטעט און זיכערקייט“ עפֿנט זיך מיט `index.html?calitate` אָדער `#calitate` און ווײַזט די ריזולטאַטן צוזאַמען מיט טשעקס וואָס ווערן געמאַכט גלײַך אין אײַער בראַוזער.
- באַריכטן וועגן שוואַכקייטן: זעט [SECURITY.md](SECURITY.yi.md) (alexio@trom.tf).
