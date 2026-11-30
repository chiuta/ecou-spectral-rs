# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzió: 0.1.0 · Utolsó frissítés: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Natív Rust spektrogramszerkesztő zajcsökkentő és hangdetektáló bővítményekkel.

Trade-free: nincs követés, nincs reklám, nincs fiók, offline is működik.

## Állapot

Alfa: a tároló a szerkezetet, az adatsémát vagy az első példákat és a közreműködési útmutatókat tartalmazza. Az alábbi terjedelem a terv, nem a ma működő állapot.

## Tervezett terjedelem

- WAV-betöltő (hound), Hann-ablakos STFT (rustfft) szinuszhullámmal tesztelve, és inverz STFT overlap-add eljárással, tökéletes rekonstrukcióval.
- A spektrogram PNG-be renderelése parancssorból.
- Bővítmények: spektrális kivonásos zajcsökkentés és energiaalapú beszédaktivitás-érzékelő, a bővítmények ABI-ja (trait objektum vagy WASM) a `docs/plugins.md` fájlban.
- CLI-kijelölés (`--select t0-t1,f0-f1 --delete`) idő–frekvencia tartományokhoz.
- FLAC és MP3 bemenet a symphonia-val, és többplatformos CI (Windows, macOS, Linux).

Ezek közül még semmi sincs megvalósítva: minden pont kész feladat az `ISSUES_GOOD_FIRST.md` fájlban.

## Járulj hozzá 5 perc alatt

1. Forkold ezt a tárolót.
2. Másold a `data/plugins/example.json` fájlt a `data/plugins/` mappába, és szerkeszd.
3. Futtasd: `python scripts/validate.py`.
4. Nyiss egy pull requestet – adatokhoz nem kell programozni.

## Jó első feladatok

Kész feladatok: `ISSUES_GOOD_FIRST.md`.

## Licenc

Kód: MIT. A beküldött adatoknál add meg a forrást; azonos licenc alatt jelennek meg, ha a fájl mást nem mond.

## Támogatás

Ha hasznos a projekt, [meghívhatsz egy kávéra](https://buymeacoffee.com/echo.of.the.strings).
