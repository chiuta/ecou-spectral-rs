# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versión: 0.1.1 · Última actualización: 2026-12-26

🌐 https://ecou-spectral-rs.chiuta.ro

> Editor nativo de espectrogramas en Rust, con plugins de reducción de ruido y detección de voz.

Trade-free: sin rastreo, sin anuncios, sin cuentas, funciona sin conexión.

La comprobación de versiones nuevas es solo manual: `cargo run -- check-update` contacta con api.github.com, que ve tu dirección IP; nunca se ejecuta por sí sola y no descarga ni instala nada (necesita `curl`).

## Estado

Alfa: el repositorio contiene la estructura, el esquema de datos o los primeros ejemplos y las guías de contribución. El alcance de abajo es el plan, no lo que funciona hoy.

## Alcance previsto

- Un cargador WAV (hound), una STFT con ventana de Hann (rustfft) probada con una onda sinusoidal y una STFT inversa con overlap-add y reconstrucción perfecta.
- Renderizado del espectrograma a PNG desde la línea de comandos.
- Plugins: reducción de ruido por sustracción espectral y un detector de actividad de voz basado en energía, con la ABI de los plugins (objeto-trait o WASM) especificada en `docs/plugins.md`.
- Una selección desde la CLI (`--select t0-t1,f0-f1 --delete`) para regiones tiempo–frecuencia.
- Entrada FLAC y MP3 mediante symphonia y CI multiplataforma (Windows, macOS, Linux).

Nada de esto está implementado todavía: cada punto es una tarea preparada en `ISSUES_GOOD_FIRST.md`.

## Contribuye en 5 minutos

1. Haz un fork de este repositorio.
2. Copia `data/plugins/example.json` en `data/plugins/` y edítalo.
3. Ejecuta `python scripts/validate.py`.
4. Abre un pull request: para los datos no hace falta programar.

## Buenas primeras tareas

Consulta `ISSUES_GOOD_FIRST.md` para tareas ya preparadas.

<!-- fff:quality:start -->
## Calidad y seguridad

**Lighthouse** (2026-12-18; v12.8.2; emulación móvil, servidor local sin compresión): rendimiento 97 · accesibilidad 100 · prácticas recomendadas 100 · SEO 92.

Las puntuaciones se midieron en un servidor local sin compresión; en otros servidores los resultados pueden variar.

**Página de calidad en vivo:** añada `?calitate` a la dirección de la página (o `#calitate` tras ella) para ver los círculos de puntuación, las comprobaciones de rendimiento medidas en su propio navegador y las comprobaciones de seguridad (HTTPS, Content-Security-Policy, cookies, hosts de terceros y más).

- **Content-Security-Policy:** la página declara una política estricta para los scripts, que no permite ni `unsafe-inline` ni `unsafe-eval`.
- **Sin conexiones externas declaradas:** la página no declara ningún host de salida (egress: none).
- **Notificación de vulnerabilidades:** véase `SECURITY.md`.
- **Actualizaciones de dependencias:** Dependabot está activado (`.github/dependabot.yml`).

Los detalles de las últimas comprobaciones (formato, linting, pruebas, auditoría de dependencias) están en el README principal.
<!-- fff:quality:end -->

## Licencia

Código: Apache-2.0. Datos aportados: indica la fuente; se publican con la misma licencia salvo que el archivo diga otra cosa.

## Apoyo

Si el proyecto te resulta útil, puedes [invitarme a un café](https://buymeacoffee.com/echo.of.the.strings).
