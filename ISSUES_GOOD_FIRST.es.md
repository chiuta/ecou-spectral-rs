# Buenas primeras tareas

[English](ISSUES_GOOD_FIRST.md) · [Română](ISSUES_GOOD_FIRST.ro.md) · [Français](ISSUES_GOOD_FIRST.fr.md) · [Italiano](ISSUES_GOOD_FIRST.it.md) · **Español** · [Português](ISSUES_GOOD_FIRST.pt.md) · [Deutsch](ISSUES_GOOD_FIRST.de.md) · [Magyar](ISSUES_GOOD_FIRST.hu.md) · [Українська](ISSUES_GOOD_FIRST.uk.md) · [Romani čhib](ISSUES_GOOD_FIRST.rmy.md) · [Türkçe](ISSUES_GOOD_FIRST.tr.md) · [Qırımtatarca](ISSUES_GOOD_FIRST.crh.md) · [Русский](ISSUES_GOOD_FIRST.ru.md) · [Српски](ISSUES_GOOD_FIRST.sr.md) · [Slovenčina](ISSUES_GOOD_FIRST.sk.md) · [Български](ISSUES_GOOD_FIRST.bg.md) · [Hrvatski](ISSUES_GOOD_FIRST.hr.md) · [Ελληνικά](ISSUES_GOOD_FIRST.el.md) · [ייִדיש](ISSUES_GOOD_FIRST.yi.md) · [Čeština](ISSUES_GOOD_FIRST.cs.md) · [Polski](ISSUES_GOOD_FIRST.pl.md) · [Հայերեն](ISSUES_GOOD_FIRST.hy.md) · [Русиньскый язык](ISSUES_GOOD_FIRST.rue.md) · [Shqip](ISSUES_GOOD_FIRST.sq.md) · [Македонски](ISSUES_GOOD_FIRST.mk.md) · [Esperanto](ISSUES_GOOD_FIRST.eo.md) · [Latina](ISSUES_GOOD_FIRST.la.md)

- [ ] Sustituir el `main.rs` provisional por un cargador WAV (crate hound)
- [ ] Implementar la STFT con ventana de Hann (rustfft) y probarla con una onda sinusoidal
- [ ] Implementar la STFT inversa con overlap-add y comprobar la reconstrucción perfecta
- [ ] Añadir un plugin de reducción de ruido por sustracción espectral
- [ ] Añadir un plugin sencillo de detección de actividad de voz basado en energía
- [ ] Renderizar el espectrograma a PNG (crate image) desde la línea de comandos
- [ ] Definir la ABI de los plugins (objeto-trait o WASM) en docs/plugins.md
- [ ] Añadir en la CLI `--select t0-t1,f0-f1 --delete` para regiones tiempo–frecuencia
- [ ] Configurar una CI multiplataforma (Windows, macOS, Linux)
- [ ] Añadir entrada FLAC y MP3 mediante symphonia

Créalas todas en GitHub con `scripts/create_issues.sh` (requiere la CLI `gh`).
