# SpinCleaner

Aplicación de escritorio local para revisar duplicados musicales. Detecta
duplicados exactos, muestra posibles coincidencias por metadatos
y permite escuchar pistas y enviar copias exactas a la papelera con confirmación.

## Escanear una carpeta

En **Biblioteca**, elige si quieres incluir subcarpetas y pulsa **Seleccionar
carpeta**. Se muestran los archivos revisados, los candidatos por extensión,
su tamaño lógico y los avisos. Si cancelas, se conservan los resultados de los
archivos ya procesados.

- **Duplicados exactos:** mismo tamaño y hash BLAKE3 de todo el archivo.
  La referencia sugerida es la primera ruta del grupo, no una valoración
  de calidad. El ahorro es una estimación que reserva una copia y no
  cuenta enlaces duros ni bytes no asignados de archivos dispersos.
- **Posibles coincidencias:** mismo artista y título normalizados, sin
  eliminar sufijos como `Remix` o `Live`. No prueban que dos pistas sean
  iguales y no suman ahorro.

Las tablas permiten filtrar por ruta, artista o título, ordenar los grupos,
marcar archivos para revisión y copiar rutas completas. Marcar un archivo
no ejecuta ninguna operación. Se omiten enlaces simbólicos y se avisa si
el análisis alcanza su límite de 25.000 rutas o 16 MiB de nombres de ruta.
La selección por sí sola no autoriza ningún movimiento.

## Escuchar una pista

Pulsa **Escuchar** en una tabla de coincidencias o en la muestra de archivos
del escaneo. La barra inferior controla la única pista activa: reproducción,
pausa, detener, volumen, duración y búsqueda cuando está disponible. En MP3
la búsqueda está desactivada. Consulta [la matriz probada en Linux](docs/PLAYBACK.md).

## Enviar copias exactas a la papelera

En Linux, selecciona archivos en **Duplicados exactos** y pulsa **Revisar
envío a la papelera**. Debes dejar una copia sin seleccionar por grupo.
SpinCleaner revalida las rutas y el contenido al confirmar. No se admiten
posibles coincidencias, enlaces duros ni rutas protegidas de bibliotecas DJ.
Para recuperar una copia, usa la papelera del sistema. Consulta los
[requisitos y límites de la operación](docs/TRASH.md).

## Desarrollo en Linux Mint

- Node.js 24 LTS y npm. Con NVM y Node 24 ya instalado, ejecuta `nvm use` desde
  la raíz del proyecto. El Node 18 del sistema no es compatible.
- Rust estable desde 1.94 (requerido por el diálogo nativo), Cargo, `rustfmt`
  y `clippy`. Consulta `docs/PROGRESS.md` para la versión probada.
- Compilador C, `pkg-config`, GTK 3 y WebKitGTK 4.1 para la ventana nativa.
  La salida de audio en Linux usa ALSA (`libasound2-dev` en Mint/Ubuntu).
  Consulta los [prerrequisitos oficiales de Tauri 2](https://v2.tauri.app/start/prerequisites/#linux)
  y el [registro de esta máquina](docs/PROGRESS.md) antes de instalar paquetes del sistema.

```bash
npm ci
npm run tauri -- dev
```

`npm run dev` sirve solo el frontend en `http://127.0.0.1:1420`. En Linux,
`tauri dev` 2.13.0 puede descargar un plugin GStreamer de desarrollo aunque
SpinCleaner no use audio ni `asset://`. El selector y el escaneo requieren
la aplicación nativa. El ejecutable con el frontend integrado no necesita
ese servidor ni la descarga.

```bash
npm run lint
npm run typecheck
npm test
npm run build
(cd src-tauri && cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked)
npm run tauri -- build --debug --no-bundle -- --locked
```

La última orden compila un ejecutable de depuración con los recursos integrados,
sin generar instaladores. Si npm y Cargo ya tienen todas las dependencias,
también se puede compilar y ejecutar ese binario sin red:

```bash
npm run build
(cd src-tauri && cargo build --locked --offline --features custom-protocol)
./src-tauri/target/debug/spincleaner
```

Para generar el paquete `.deb` de Linux Mint y repetir la prueba nativa con
archivos sintéticos, consulta [QA y empaquetado](docs/QA.md).

Para las fases y comandos del kit de OpenCode, consulta
[`docs/ROADMAP.md`](docs/ROADMAP.md) y [`.opencode/commands/`](.opencode/commands/).
No uses música real en pruebas; conserva copias de seguridad de tus bibliotecas.
