# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar**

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

## Viszony az ECOGRAMA-hoz és az Ecoul Spectralhoz

Ugyanaz a terület, három projekt. Az [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) a működő, egyetlen HTML-fájlos spektrogramszerkesztő (idő–frekvencia kijelölés, törlés/izolálás, zajcsökkentés, WAV-exportálás). Az ECOGRAMA és az [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) két natív Rust-kezdemény átfedő hatókörrel (STFT, régiókijelölés, zajszűrés). Javaslat, amelyről a szerző még nem döntött: az ECOGRAMA a közös DSP-mag és szerkesztő; az ecou-spectral-rs csak a saját specifikus részeit tartja meg (bővítmények, például spektrális kivonásos zajszűrés és hangfelismerés, valamint az adatséma), és a saját STFT helyett az ECOGRAMA magjára épül. A döntésig kerüld a kettős munkát, és előbb nézd meg a másik tárat.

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
