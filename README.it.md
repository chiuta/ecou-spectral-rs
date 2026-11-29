# Ecou Spectral (Rust)

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versione: 0.1.0 · Ultimo aggiornamento: 2026-11-22

🌐 https://ecou-spectral-rs.chiuta.ro

> Editor nativo di spettrogrammi in Rust, con plugin per riduzione del rumore e rilevamento vocale.

Trade-free: nessun tracciamento, nessuna pubblicità, nessun account, funziona offline.

## Stato

Alpha: il repository contiene la struttura, lo schema dati o i primi esempi e le guide al contributo. L’ambito qui sotto è il piano, non ciò che funziona oggi.

## Ambito previsto

- Un caricatore WAV (hound), una STFT con finestra di Hann (rustfft) testata su un’onda sinusoidale e una STFT inversa con overlap-add e ricostruzione perfetta.
- Rendering dello spettrogramma in PNG dalla riga di comando.
- Plugin: riduzione del rumore per sottrazione spettrale e un rilevatore di attività vocale basato sull’energia, con l’ABI dei plugin (trait object o WASM) specificata in `docs/plugins.md`.
- Una selezione da CLI (`--select t0-t1,f0-f1 --delete`) per regioni tempo–frequenza.
- Ingresso FLAC e MP3 tramite symphonia e CI multipiattaforma (Windows, macOS, Linux).

Nulla di tutto ciò è ancora implementato: ogni voce è un compito pronto in `ISSUES_GOOD_FIRST.md`.

## Relazione con ECOGRAMA ed Ecoul Spectral

Stesso ambito, tre progetti. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) è l’editor di spettrogrammi funzionante in un solo file HTML (selezione tempo–frequenza, rimozione/isolamento, riduzione del rumore, esportazione WAV). ECOGRAMA e [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) sono due inizi nativi in Rust con ambiti sovrapposti (STFT, selezione di regioni, riduzione del rumore). Proposta, non ancora decisa dall’autore: ECOGRAMA è il nucleo DSP e l’editor comuni; ecou-spectral-rs conserva solo ciò che gli è proprio (plug-in come la riduzione del rumore per sottrazione spettrale e il rilevamento della voce, più lo schema dei dati) e dipende dal nucleo ECOGRAMA invece di scrivere una propria STFT. Fino alla decisione, evita il lavoro doppio e controlla prima l’altro repository.

## Contribuisci in 5 minuti

1. Fai il fork di questo repository.
2. Copia `data/plugins/example.json` in `data/plugins/` e modificalo.
3. Esegui `python scripts/validate.py`.
4. Apri una pull request: per i dati non serve programmare.

## Buone prime attività

Vedi `ISSUES_GOOD_FIRST.md` per attività già pronte.

## Licenza

Codice: MIT. Dati contribuiti: indica la fonte; sono pubblicati con la stessa licenza salvo diversa indicazione.

## Supporto

Se il progetto ti è utile, puoi [offrirmi un caffè](https://buymeacoffee.com/echo.of.the.strings).
