# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Έκδοση: 0.1.0 · Τελευταία ενημέρωση: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Ένας εγγενής επεξεργαστής φασματογραφημάτων σε Rust με πρόσθετα για μείωση θορύβου και ανίχνευση φωνής.

Χωρίς εμπορική εκμετάλλευση (trade-free): χωρίς παρακολούθηση, χωρίς διαφημίσεις, χωρίς λογαριασμούς, λειτουργεί χωρίς σύνδεση.

## Κατάσταση

Άλφα: το αποθετήριο περιέχει τη δομή, το σχήμα δεδομένων ή τα πρώτα παραδείγματα και τους οδηγούς συνεισφοράς. Το παρακάτω πεδίο εφαρμογής είναι το σχέδιο, όχι αυτό που λειτουργεί σήμερα.

## Προγραμματισμένο πεδίο εφαρμογής

- Ένας φορτωτής WAV (hound), ένας STFT με παράθυρο Hann (rustfft) δοκιμασμένος με ημιτονικό κύμα, και ένας αντίστροφος STFT με επικάλυψη-πρόσθεση (overlap-add) και τέλεια ανακατασκευή.
- Απόδοση φασματογραφήματος σε PNG από το CLI.
- Πρόσθετα: αποθορυβοποίηση με φασματική αφαίρεση και ανιχνευτής φωνητικής δραστηριότητας βάσει ενέργειας, με το ABI των πρόσθετων (αντικείμενο trait ή WASM) καθορισμένο στο `docs/plugins.md`.
- Μια επιλογή μέσω CLI (`--select t0-t1,f0-f1 --delete`) για περιοχές χρόνου–συχνότητας.
- Είσοδος FLAC και MP3 μέσω symphonia, και CI για πολλές πλατφόρμες (Windows, macOS, Linux).

Τίποτα από αυτά δεν έχει υλοποιηθεί ακόμη: κάθε στοιχείο είναι μια έτοιμη εργασία στο `ISSUES_GOOD_FIRST.md`.

## Συνεισφέρετε σε 5 λεπτά

1. Κάντε fork αυτό το αποθετήριο.
2. Αντιγράψτε το `data/plugins/example.json` στο `data/plugins/` και επεξεργαστείτε το.
3. Εκτελέστε `python scripts/validate.py`.
4. Ανοίξτε ένα pull request — οι συνεισφορές δεδομένων δεν απαιτούν προγραμματισμό.

## Καλές πρώτες εργασίες

Δείτε το `ISSUES_GOOD_FIRST.md` για έτοιμες εργασίες.

## Άδεια χρήσης

Κώδικας: MIT. Δεδομένα που συνεισφέρονται: αναφέρετε την πηγή τους· διατίθενται με την ίδια άδεια, εκτός αν το αρχείο ορίζει διαφορετικά.

## Υποστήριξη

Αν αυτό το έργο σας φανεί χρήσιμο, μπορείτε να μου [κεράσετε έναν καφέ](https://buymeacoffee.com/echo.of.the.strings).

## Συνεισφέροντες

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Προσθέστε τον εαυτό σας με `@all-contributors please add @you for data` στο pull request σας.
