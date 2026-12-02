# Progreso
Estado inicial: ninguna fase implementada. Registrar fecha, fase, cambios, pruebas, bloqueos y siguiente paso tras cada comando.

## 2026-12-02 — Fase 1: base

- Se añadió la aplicación al kit existente, sin reemplazar `AGENTS.md`, el
  roadmap ni los comandos y skills de `.opencode/`. Base Tauri 2, interfaz
  oscura React con TypeScript estricto, Vite y Tailwind. La pantalla explica
  el estado vacío; no hay selector, escaneo, reproducción ni gestión de archivos.
- Una sola ventana, sin permisos IPC, plugins, protocolo de archivos ni
  arrastre de archivos. CSP de producción restrictiva; el servidor de desarrollo
  escucha únicamente en `127.0.0.1:1420`. Empaquetado desactivado para esta fase.
- Linux Mint 22.2 x86_64 (Cinnamon/X11): GCC 13.3, GTK 3.24.41, WebKitGTK y
  JavaScriptCoreGTK 2.52.3, libsoup 3.4.4, OpenSSL 3.0.13, Rust/Cargo estable
  1.99.1, `rustfmt` y `clippy` instalados. El WebKitGTK cumple el mínimo 2.40
  de Tauri 2.13.0. Node del sistema 18.19.1 no es compatible; se usó Node
  24.12.0 mediante la instalación NVM existente, con npm 11.6.2.
- Comparación con los [prerrequisitos de Tauri](https://v2.tauri.app/start/prerequisites/#linux):
  faltan `libxdo-dev`, `libayatana-appindicator3-dev` y `librsvg2-dev` (este
  último también lo señala `tauri info`). No se instalaron paquetes globales.
  Tampoco está `patchelf`; no se probó AppImage ni ningún otro instalador.
- Versiones y licencias contrastadas con los registros oficiales de npm y Cargo:
  Tauri/CLI 2.13.0 y `tauri-build` 2.8.0 (MIT o Apache-2.0); React 19.3.1,
  Vite 8.4.1, Tailwind 4.3.5 y Vitest 5.1.2 (MIT); TypeScript 6.0.3
  (Apache-2.0). `package-lock.json` y `Cargo.lock` fijan la resolución.
  `cargo metadata --locked --offline --filter-platform x86_64-unknown-linux-gnu`
  informa Rust 1.92 como máximo de los mínimos declarados del grafo Linux.
- Frontend: `npm ci --no-audit --no-fund`, `npm run lint`, `npm run typecheck`,
  `npm test` (3/3) y `npm run build` pasaron. `npm audit --audit-level=moderate`
  no encontró vulnerabilidades. En Chromium se verificaron el árbol accesible,
  el foco visible y el enlace al contenido, sin avisos de consola; Lighthouse
  obtuvo 100/100 en accesibilidad (comprobación automática, no auditoría completa).
- Rust: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (2/2) pasaron. `npm run tauri -- build --debug
  --no-bundle -- --locked` compiló `src-tauri/target/debug/spincleaner` con el
  frontend integrado; los paquetes ausentes no bloquearon esa compilación.
- En X11, AT-SPI confirmó la ventana nativa, los encabezados y el enlace
  de salto tanto en el ejecutable con recursos integrados (sin servidor Vite)
  como con `npm run tauri -- dev --no-watch -- --locked`. El CLI de desarrollo
  descargó y validó su plugin GStreamer en el entorno temporal de la prueba;
  esa descarga no forma parte de la ejecución del binario con recursos integrados.
  También pasaron `cargo build --locked --offline --features custom-protocol`
  y la apertura de ese ejecutable.
- `cargo generate-lockfile` finalizó. Se interrumpió `cargo fetch --locked`
  para todas las plataformas tras varios reintentos de red; no se validaron
  Windows ni macOS.
- Siguiente paso, solo tras una nueva solicitud: fase 2, selector y escaneo
  cancelable con archivos sintéticos.

## 2026-12-02 — Fase 2: escaneo de solo lectura

- Selector nativo GTK en Linux, una sesión activa, subcarpetas opcionales,
  progreso indeterminado con contadores y cancelación cooperativa. Solo
  MP3, FLAC, WAV, OGG, M4A y AAC como candidatos por extensión; se cuentan
  archivos regulares y se consulta el tamaño, sin leer sus contenidos.
  El tamaño lógico excluye todas las entradas de archivos con enlaces
  duros en Unix; no mide ahorro. En plataformas sin ese cómputo se indica
  que el total no está disponible.
- Recorrido en un trabajador bloqueante, sin seguir enlaces simbólicos.
  Una pila de hasta 64 subdirectorios abiertos limita el recorrido;
  al alcanzar el límite se registra un aviso. Se conservan 100 candidatos
  y 20 avisos de muestra, con conteos globales. Publicación por lotes como
  máximo cada 200 ms; la interfaz consulta cada 250 ms, con una sola
  solicitud de progreso en curso. No se promete interrumpir una llamada
  de E/S bloqueada; se cancela entre pasos del recorrido.
- El frontend no envía rutas. Rust valida la raíz elegida en el selector
  y abre sus componentes sin seguir enlaces. El recorrido usa descriptores
  y metadatos sin seguir symlinks, relativos al descriptor del padre.
  Riesgo TOCTOU residual: un directorio ya abierto puede renombrarse o
  moverse mientras se recorre; las rutas mostradas son informativas y los
  tamaños pueden quedar obsoletos. No se usa el resultado como autorización
  futura de escritura. Solo `scan_start`, `scan_status` y `scan_cancel`
  están autorizados en la ventana local; sin permiso de plugin de archivos,
  sin IPC remoto ni protocolo de archivos.
- Prerrequisitos comprobados: Linux Mint 22.2 x86_64, GTK 3.24.41,
  WebKitGTK 2.52.3, GIO 2.80.0, Node 24.12.0, npm 11.6.2 y Rust/Cargo
  1.99.1. `cargo metadata --locked --offline --filter-platform
  x86_64-unknown-linux-gnu` confirma 1.94 como mínimo máximo declarado.
  Registros oficiales: `tauri-plugin-dialog` 2.9.0 y `@tauri-apps/api`
  2.13.0 (Apache-2.0 o MIT); `cap-std` y `cap-fs-ext` 4.0.3 (Apache-2.0
  con excepción LLVM, Apache-2.0 o MIT); `serde` 1.0.229 y `tempfile` 3.27.0
  (MIT o Apache-2.0). `cargo fetch --target x86_64-unknown-linux-gnu` y
  `npm install --no-audit --no-fund` resolvieron las dependencias locales.
- Pruebas en Rust con `tempdir`: extensiones, tamaños, recursión, enlaces,
  cambios de rutas, permisos denegados, límites, sesión y progreso/cancelación.
  En frontend: estado inicial, cierre del selector, progreso, cancelación,
  recuperación de errores y resultados parciales.
- Pasaron `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (16/16). Pasaron `npm ci --no-audit --no-fund`,
  `npm run lint`, `npm run typecheck`, `npm test` (7/7) y `npm run build`.
  `npm audit --audit-level=moderate` no notificó vulnerabilidades;
  `git diff --check` no notificó errores de formato.
- `npm run tauri -- build --debug --no-bundle -- --locked` pasó. La prueba
  nativa X11/AT-SPI con el ejecutable integrado confirmó que cerrar el
  selector no inicia una sesión; el escaneo pequeño revisó 3 archivos,
  encontró 2 candidatos (8 bytes) y omitió 1 enlace; se canceló la sesión
  grande de 75.000 archivos sintéticos y se mostraron resultados parciales
  (26.087 candidatos en la última ejecución).
- Sin instalaciones globales, sin música real y sin instaladores. No se
  instalaron los paquetes de sistema ausentes de la fase 1: no bloquearon
  el escáner Linux. No se validaron Windows/macOS. Fase 3 (duplicados)
  pendiente de nueva solicitud.

## 2026-12-02 — Fase 3: duplicados y posibles coincidencias

- Se mantuvo la sesión de escaneo de solo lectura y sus permisos IPC. Tras
  recorrer la carpeta, se agrupan archivos físicos por tamaño y se calcula
  BLAKE3 completo en bloques de 64 KiB solo en tamaños repetidos. En Unix
  las rutas con el mismo dispositivo e inodo se representan una sola vez.
  No se abren archivos desde una ruta enviada por la interfaz.
- Lofty lee título, artista, duración, bitrate, frecuencia y canales, con
  valores faltantes explícitos, sin carátulas y con límites de lectura.
  Las coincidencias por etiquetas requieren artista y título; se aplica
  normalización canónica Unicode, comparación sin distinción de mayúsculas
  y colapso de espacios. Se conservan `Remix`, `Live`, `Extended`, `Intro`
  y `Radio Edit`. Un grupo posible muestra solo una ruta por contenido
  exacto conocido y no aporta ahorro.
- Tablas TanStack separadas y paginadas (25 filas), con filtro por ruta,
  artista o título, orden por grupo, selección individual sin acciones
  destructivas, rutas completas y copia explícita. La referencia de los
  exactos es la primera ruta en orden estable, no la de mayor bitrate.
  No se copian automáticamente rutas que no se puedan representar en UTF-8.
- El ahorro reserva una copia por grupo y excluye las entradas con enlaces
  duros; el tamaño lógico se limita por los bloques asignados en Unix.
  Es una estimación: no detecta extents compartidos, compresión del sistema
  de archivos ni otros efectos de una operación futura.
- Un trabajador y un archivo abierto para análisis a la vez. El índice
  admite hasta 25.000 rutas o 16 MiB de nombres; se informan las omisiones.
  Lofty tiene un presupuesto de 16 MiB leídos y 100.000 búsquedas por archivo,
  4 MiB por asignación comprobada por la librería y 1 KiB por etiqueta
  conservada. La cancelación es cooperativa; no fuerza el cierre de E/S
  bloqueante y conserva el resultado de los archivos ya procesados.
- Revalidación justo antes de leer: recorrido desde el descriptor autorizado
  sin seguir enlaces, comprobación de identidad y metadatos antes y después de
  leer, y reapertura del directorio padre para comprobar la entrada. En Unix
  se usa apertura no bloqueante para reducir el riesgo ante sustituciones por
  FIFO. Riesgo residual TOCTOU: un directorio abierto puede moverse, un archivo
  puede cambiar tras la validación y las comprobaciones no son una instantánea
  atómica. Nunca reutilizar estos resultados para autorizar una escritura.
- Dependencias y licencias verificadas en los registros oficiales: BLAKE3
  1.8.9 (CC0-1.0 o Apache-2.0 con/sin excepción LLVM), Lofty 0.25.5 y libc
  0.2.191 (MIT o Apache-2.0), `unicode-normalization` 0.1.26 ((MIT o Apache-2.0)
  y Unicode-3.0), `caseless` 0.2.2 y `@tanstack/react-table` 8.21.3 (MIT).
  Lofty se compiló con sus características normales: la variante sin
  compresión ID3v2 de 0.25.5 falla al compilar; no se modificó la dependencia.
  El grafo Linux sigue declarando Rust 1.94 como mínimo máximo. Se verificó
  con Linux Mint 22.2, Rust/Cargo 1.99.1, Node 24.12.0, GTK 3.24.41 y
  WebKitGTK 2.52.3; sin instalar paquetes globales.
- Pasaron `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (27 aprobadas; una comprobación externa omitida por
  defecto). `npm ci --no-audit --no-fund`, `npm run lint`, `npm run typecheck`,
  `npm test` (10/10), `npm run build` y `git diff --check` pasaron; `npm audit
  --audit-level=moderate` no notificó vulnerabilidades.
- La prueba externa `SPINCLEANER_AUDIO_FIXTURES=<dir> cargo test --locked
  reads_linux_format_fixtures -- --ignored --nocapture` pasó con muestras
  sintéticas de GStreamer en `originals/` y copias separadas en `pairs/`:
  MP3, FLAC, WAV, OGG/Vorbis, M4A/AAC y AAC/ADTS. Lofty devolvió frecuencia
  y canales para las seis (el bitrate puede faltar). No se probó reproducción.
- La compilación `npm run tauri -- build --debug --no-bundle -- --locked`
  pasó. En la prueba nativa X11/AT-SPI (Xephyr), una carpeta sintética
  produjo tablas separadas; la versión Remix no se agrupó y el grupo con
  enlaces duros no sumó ahorro. Se comprobó la copia por teclado de una ruta
  completa al portapapeles aislado de la prueba.
- Prueba nativa de volumen con 30.000 archivos vacíos: 25.000 indexados
  y hasheados, 5.000 omitidos con aviso y tabla paginada. Observación de
  depuración: 6,40 s desde confirmar la carpeta hasta mostrar el resultado y
  202,7 MiB de pico RSS del proceso principal (sin procesos WebKit). Mide
  ese fixture y ese equipo; no es un benchmark sobre bibliotecas reales.
- No se probó Windows ni macOS; los paquetes de sistema ausentes desde la
  fase 1 no bloquearon Linux. No se usó música real, no se hicieron commits
  y no se generaron instaladores. Fase 4 (audio) pendiente de nueva solicitud.
