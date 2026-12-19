# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Έκδοση: 0.1.0 · Τελευταία ενημέρωση: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Ένας εγγενής επεξεργαστής φασματογραφημάτων σε Rust με πρόσθετα για μείωση θορύβου και ανίχνευση φωνής.

Trade-free: χωρίς παρακολούθηση, χωρίς διαφημίσεις, χωρίς λογαριασμούς, λειτουργεί χωρίς σύνδεση.

## Κατάσταση

Άλφα: το αποθετήριο περιέχει τη δομή, το σχήμα δεδομένων ή τα πρώτα παραδείγματα και τους οδηγούς συνεισφοράς. Το παρακάτω πεδίο εφαρμογής είναι το σχέδιο, όχι ό,τι λειτουργεί σήμερα.

## Προγραμματισμένο πεδίο εφαρμογής

- Ένας φορτωτής WAV (hound), ένας STFT με παράθυρο Hann (rustfft) δοκιμασμένος σε ημιτονοειδές κύμα, και ένας αντίστροφος STFT με επικάλυψη-πρόσθεση (overlap-add) και τέλεια ανακατασκευή.
- Απόδοση φασματογραφήματος σε PNG από τη γραμμή εντολών.
- Πρόσθετα: αποθορυβοποίηση με φασματική αφαίρεση και ανιχνευτής φωνητικής δραστηριότητας βασισμένος στην ενέργεια, με το ABI των πρόσθετων (trait object ή WASM) καθορισμένο στο `docs/plugins.md`.
- Επιλογή από τη γραμμή εντολών (`--select t0-t1,f0-f1 --delete`) για περιοχές χρόνου–συχνότητας.
- Είσοδος FLAC και MP3 μέσω symphonia και CI πολλαπλών πλατφορμών (Windows, macOS, Linux).

Τίποτα από αυτά δεν έχει υλοποιηθεί ακόμη: κάθε στοιχείο είναι έτοιμη εργασία στο `ISSUES_GOOD_FIRST.md`.

## Συνεισφέρετε σε 5 λεπτά

1. Κάντε fork αυτό το αποθετήριο.
2. Αντιγράψτε το `data/plugins/example.json` στο `data/plugins/` και επεξεργαστείτε το.
3. Εκτελέστε `python scripts/validate.py`.
4. Ανοίξτε ένα pull request — οι συνεισφορές δεδομένων δεν απαιτούν προγραμματισμό.

## Καλές πρώτες εργασίες

Δείτε το `ISSUES_GOOD_FIRST.md` για έτοιμες εργασίες.

## Άδεια

Κώδικας: Apache-2.0. Δεδομένα που συνεισφέρονται: αναφέρετε την πηγή· διατίθενται με την ίδια άδεια, εκτός αν το αρχείο ορίζει διαφορετικά.

## Υποστήριξη

Αν αυτό το έργο σάς φανεί χρήσιμο, μπορείτε να [μου κεράσετε έναν καφέ](https://buymeacoffee.com/echo.of.the.strings).

## Συντελεστές

<!-- ALL-CONTRIBUTORS-LIST:START -->
<!-- ALL-CONTRIBUTORS-LIST:END -->

Προσθέστε τον εαυτό σας με `@all-contributors please add @you for data` στο pull request σας.

## Ποιότητα και ασφάλεια

Έλεγχοι που εκτελέστηκαν τοπικά (2026-12-18):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings και cargo test --workspace: επιτυχία.
- `cargo audit`: δεν εκτελέστηκε (δεν είναι εγκατεστημένο στο περιβάλλον ελέγχου)· οι εξαρτήσεις παρακολουθούνται μέσω Dependabot.
- Ιστοσελίδα (`index.html`): βαθμολογίες Lighthouse 12.8.2 που μετρήθηκαν στις 2026-12-18 σε τοπικό διακομιστή, χωρίς συμπίεση, με προσομοίωση κινητής συσκευής και επιβραδυμένο δίκτυο 4G: απόδοση 97, προσβασιμότητα 100, βέλτιστες πρακτικές 100, SEO 92. Το παράθυρο διαλόγου «Ποιότητα και ασφάλεια» ανοίγει με `index.html?calitate` ή `#calitate` και δείχνει αυτές τις βαθμολογίες μαζί με ελέγχους που γίνονται απευθείας στο πρόγραμμα περιήγησής σας.
- Αναφορά ευπαθειών: δείτε το [SECURITY.md](SECURITY.el.md) (alexio@trom.tf).
