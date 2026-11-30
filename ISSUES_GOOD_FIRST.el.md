# Πρώτα εύκολα issues

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · [Español](ISSUES_GOOD_FIRST.es.md) · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · **Ελληνικά** · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Αντικαταστήστε το προσωρινό `main.rs` με έναν φορτωτή WAV (crate hound)
- [ ] Υλοποιήστε STFT με παράθυρο Hann (rustfft) και δοκιμάστε το με unit test απέναντι σε ημιτονοειδές κύμα
- [ ] Υλοποιήστε αντίστροφο STFT με overlap-add και ελέγξτε την τέλεια ανακατασκευή
- [ ] Προσθέστε ένα πρόσθετο αποθορυβοποίησης με φασματική αφαίρεση
- [ ] Προσθέστε ένα απλό πρόσθετο ανίχνευσης φωνητικής δραστηριότητας βάσει ενέργειας
- [ ] Αποδώστε το φασματογράφημα σε PNG (crate image) από το CLI
- [ ] Ορίστε το ABI των πρόσθετων (trait object ή WASM) στο docs/plugins.md
- [ ] Προσθέστε στο CLI ένα `--select t0-t1,f0-f1 --delete` για περιοχές χρόνου-συχνότητας
- [ ] Στήστε CI πολλαπλών πλατφορμών (Windows, macOS, Linux)
- [ ] Προσθέστε είσοδο FLAC και MP3 μέσω symphonia

Δημιουργήστε τα όλα στο GitHub με το `scripts/create_issues.sh` (χρειάζεται το CLI `gh`).
