# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versión: 0.1.0 · Última actualización: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Editor nativo de espectrogramas en Rust, con plugins de reducción de ruido y detección de voz.

Trade-free: sin rastreo, sin anuncios, sin cuentas, funciona sin conexión.

## Estado

Alfa: el repositorio contiene la estructura, el esquema de datos o los primeros ejemplos y las guías de contribución. El alcance de abajo es el plan, no lo que funciona hoy.

## Alcance previsto

- Un cargador WAV (hound), una STFT con ventana de Hann (rustfft) probada con una onda sinusoidal y una STFT inversa con overlap-add y reconstrucción perfecta.
- Renderizado del espectrograma a PNG desde la línea de comandos.
- Plugins: reducción de ruido por sustracción espectral y un detector de actividad de voz basado en energía, con la ABI de los plugins (objeto-trait o WASM) especificada en `docs/plugins.md`.
- Una selección desde la CLI (`--select t0-t1,f0-f1 --delete`) para regiones tiempo–frecuencia.
- Entrada FLAC y MP3 mediante symphonia y CI multiplataforma (Windows, macOS, Linux).

Nada de esto está implementado todavía: cada punto es una tarea preparada en `ISSUES_GOOD_FIRST.md`.

## Relación con ECOGRAMA y Ecoul Spectral

Mismo ámbito, tres proyectos. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) es el editor de espectrogramas funcional en un solo archivo HTML (selección tiempo–frecuencia, eliminar/aislar, reducción de ruido, exportación WAV). ECOGRAMA y [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) son dos comienzos nativos en Rust con ámbitos que se solapan (STFT, selección de regiones, reducción de ruido). Propuesta, aún sin decidir por el autor: ECOGRAMA es el núcleo DSP y el editor comunes; ecou-spectral-rs conserva solo lo específico (plug-ins como la reducción de ruido por sustracción espectral y la detección de voz, y el esquema de datos) y depende del núcleo de ECOGRAMA en lugar de escribir su propia STFT. Hasta entonces, evita el trabajo duplicado y revisa primero el otro repositorio.

## Contribuye en 5 minutos

1. Haz un fork de este repositorio.
2. Copia `data/plugins/example.json` en `data/plugins/` y edítalo.
3. Ejecuta `python scripts/validate.py`.
4. Abre un pull request: para los datos no hace falta programar.

## Buenas primeras tareas

Consulta `ISSUES_GOOD_FIRST.md` para tareas ya preparadas.

## Licencia

Código: MIT. Datos aportados: indica la fuente; se publican con la misma licencia salvo que el archivo diga otra cosa.

## Apoyo

Si el proyecto te resulta útil, puedes [invitarme a un café](https://buymeacoffee.com/echo.of.the.strings).
