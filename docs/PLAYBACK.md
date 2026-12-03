# Reproductor: compatibilidad de Linux Mint

El spike usa Rodio 0.23.0 (MIT o Apache-2.0), Symphonia **0.5.5** (MPL-2.0)
y CPAL 0.18.2 (Apache-2.0). No se habilitan grabación, dithering ni backends
extra de CPAL. El backend ALSA 1.2.11 abrió el dispositivo predeterminado
de Linux Mint 22.2, gestionado por PipeWire 1.0.5, y consumió PCM silencioso.

| Muestra sintética | Decodificación lineal | Búsqueda en Linux | Duración indicada |
| --- | --- | --- | ---: |
| MP3 mono VBR | Sí | **Desactivada**: el salto devolvió éxito sin llegar al tono esperado | 4,127 s |
| FLAC mono | Sí | Avance y retroceso comprobados | 4,000 s |
| WAV PCM mono 16 bit | Sí | Avance y retroceso comprobados | 4,000 s |
| OGG/Vorbis mono | Sí | Avance y retroceso comprobados | 4,013 s |
| M4A/AAC-LC mono | Sí | Avance y retroceso comprobados | 4,023 s |
| AAC-LC/ADTS mono | Sí | Avance y retroceso comprobados | 3,994 s |

Todas las muestras son de 44,1 kHz y alternan silencio y tono. El spike
comprueba muestras PCM, no solo el valor de retorno de `seek`. Se solicita
2,0 s y 3,5 s hacia delante, luego 1,5 s y 0,2 s hacia atrás. En MP3 también
se probó el modo aproximado y no resolvió el caso VBR, por lo que no se
expone la búsqueda de ese formato. Estos resultados no garantizan todas
las variantes (p. ej. OGG/Opus y M4A/ALAC no están habilitadas), precisión
al nivel de muestras ni compatibilidad en Windows/macOS. La posición y la
duración pueden ser aproximadas según el contenedor y el búfer del dispositivo.

## Repetir las pruebas

La generación necesita Python 3 y GStreamer con `wavparse`, `lamemp3enc`,
`flacenc`, `vorbisenc`, `oggmux`, `avenc_aac`, `aacparse` y `mp4mux`.
GStreamer solo genera fixtures; no es una nueva dependencia en ejecución.
La opción `--output` y la prueba ALSA solo envían silencio al dispositivo
predeterminado. No pases una biblioteca real al programa de prueba.

```bash
fixtures=$(bash scripts/audio-fixtures.sh)
cd src-tauri
cargo run --locked --example audio_spike -- "$fixtures" --output
SPINCLEANER_PLAYBACK_FIXTURES="$fixtures" cargo test --locked \
  opens_codec_fixtures_with_the_production_seek_policy -- --ignored
cargo test --locked linux_audio_controls_switch_and_release_file_handles -- --ignored
```

## Límites de seguridad

Rust conserva la raíz autorizada y el catálogo del escaneo; la interfaz
envía IDs, nunca rutas. Al cargar, reiniciar o buscar se comprueba la
raíz, la identidad del archivo y sus metadatos, sin seguir enlaces. Cada
pista activa usa un descriptor y un único dispositivo de salida. Detener,
cambiar de pista, finalizar o revocar el catálogo al confirmar un escaneo
nuevo libera el descriptor. El cierre es cooperativo frente a E/S bloqueada.
Existe un riesgo TOCTOU residual: un archivo ya abierto puede cambiar o
moverse. Esta validación es solo para lectura y no autoriza escrituras
ni permite inferir que un archivo esté listo para mover a la papelera.
