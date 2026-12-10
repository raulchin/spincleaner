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

## 2026-12-02 — Fase 4: reproductor integrado

- Se empezó por el spike reproducible de [`PLAYBACK.md`](PLAYBACK.md).
  Rodio 0.23.0 y Symphonia 0.5.5 decodificaron muestras sintéticas de
  MP3, FLAC, WAV/PCM, OGG/Vorbis, M4A/AAC y AAC/ADTS. Los cinco últimos
  alcanzaron los tramos esperados en saltos hacia delante y atrás.
  En MP3 VBR el salto informó éxito pero no llegó al tramo de tono:
  se mantiene la reproducción y se desactiva la búsqueda para MP3.
- Prerrequisitos: Linux Mint 22.2, Rust/Cargo 1.99.1, Node 24.12.0,
  WebKitGTK 2.52.3, ALSA 1.2.11 (`libasound2-dev` ya instalado), CPAL 0.18.2
  y PipeWire 1.0.5. El grafo Linux mantiene Rust 1.94 como mínimo declarado.
  Licencias verificadas en los registros oficiales: Rodio MIT o Apache-2.0,
  Symphonia MPL-2.0, CPAL Apache-2.0. GStreamer 1.24.2 solo se usó para
  generar las muestras. La salida predeterminada consumió PCM silencioso.
- El reproductor Rust tiene un único propietario del audio, cola de ocho
  comandos y eventos por un canal Tauri local. Durante la reproducción
  publica la posición como máximo cada 125 ms, además de las transiciones.
  Lee desde un descriptor con búfer; no transfiere audio por IPC ni carga
  la canción completa en memoria. La barra fija ofrece play/pausa, detener,
  búsqueda cuando está disponible, volumen, duración y errores.
- El escáner entrega IDs de pistas verificadas; el backend conserva sus
  rutas y huellas de identidad. El frontend no puede abrir rutas. Cargar,
  reiniciar y buscar revalidan desde la raíz; cambiar de sesión de escaneo
  revoca el catálogo anterior. No se amplió la CSP; solo se añadieron tres
  permisos para el reproductor en la ventana local. El riesgo residual
  TOCTOU y los límites de E/S están documentados en `PLAYBACK.md`.
- Pasaron `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (32 aprobadas; tres omitidas por defecto). Las dos
  pruebas opcionales de esta fase pasaron al ejecutarlas por separado:
  los seis fixtures con la política de búsqueda de producción, y ALSA con
  silencio sintético, pausa, búsqueda, volumen, cambio de pista, fin,
  reinicio, parada y liberación de descriptores verificada en `/proc/self/fd`.
  Con ambos directorios de fixtures, `cargo test --locked -- --ignored`
  también pasó las tres opcionales, incluida la de metadatos de fase 3.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (13/13),
  `npm run build` y `git diff --check`. `npm audit --audit-level=moderate`
  no notificó vulnerabilidades. Compilación nativa con
  `npm run tauri -- build --debug --no-bundle -- --locked` aprobada.
- Prueba nativa X11/AT-SPI (Xephyr) con la aplicación integrada: WAV mostró
  duración y búsqueda y respondió a reproducción, pausa y parada; MP3
  reprodujo con búsqueda desactivada y un OGG inválido mostró el error de
  formato no compatible. Solo se usaron muestras sintéticas silenciosas.
- Sin música real ni instalaciones globales; no se validó audio en
  Windows/macOS. Fase 5 (papelera) pendiente de nueva solicitud.

## 2026-12-02 — Corrección visual de la fase 4

- Se reprodujo en la sesión Cinnamon/X11 de Linux Mint 22.2 con WebKitGTK
  2.52.3: el reproductor aparecía, pero la zona de biblioteca no se pintaba
  por completo. Desactivar DMABUF o la composición acelerada no corrigió
  la disposición original en las comprobaciones.
- `src/App.tsx` y `src/styles.css` devuelven el desplazamiento al documento
  y anclan el reproductor abajo con `position: sticky`. No se cambió la
  aceleración gráfica, los permisos, el escáner ni el motor de audio.
- Prueba visual nativa A/B, a 1080 × 680 y sin interacción con el puntero:
  tres arranques consecutivos del binario anterior dejaron el encabezado y
  la biblioteca sin pintar; tres arranques de la versión corregida
  mostraron ambos y el reproductor. A 480 × 420, AvPág reveló el selector
  sin desplazar la barra inferior.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (13/13),
  `npm run build`, `cargo fmt --check`, `cargo clippy --locked --all-targets
  -- -D warnings` y `cargo test --locked` (32 aprobadas, 3 opcionales
  omitidas por defecto).
- Pasó `npm run tauri -- build --debug --no-bundle -- --locked`. La prueba
  nativa en X11 con el ejecutable corregido confirmó el selector y los
  controles de audio con muestras sintéticas, incluida la advertencia
  para formatos no compatibles. No se avanzó a otra fase.

## 2026-12-02 — Fase 5: gestión segura mediante papelera

- Vista previa modal desde la tabla de exactos, con rutas completas y
  cantidad, cancelación, confirmación explícita y advertencia Rekordbox.
  Exclusión de coincidencias posibles, enlaces duros y rutas conocidas de
  bibliotecas DJ o exportaciones Pioneer. No se modifican bases de datos DJ.
- Tres permisos IPC locales (`trash_preview`, `trash_apply`, `trash_discard`)
  y ninguna ampliación de CSP. Plan vinculado a la sesión, de un solo uso y
  cinco minutos de vigencia. Antes de mover se detiene el reproductor con
  acuse, se bloquean reaperturas y se comprueba la identidad del objetivo
  y de una copia física no seleccionada. Se comparan todos los bytes por
  bloques de 64 KiB y se comprueba BLAKE3 contra el escaneo. Los fallos
  se informan por archivo y se actualizan los resultados vigentes.
- Linux Mint 22.2, Node 24.12.0/npm 11.6.2, Rust/Cargo 1.99.1, WebKitGTK
  2.52.3 y ALSA 1.2.11 comprobados. `busctl --user introspect` y
  `get-property` confirmaron la interfaz `org.freedesktop.portal.Trash`,
  versión 1, sin invocar `TrashFile`. No se instalaron paquetes globales.
- Dependencias verificadas: `trash` 5.4.0 (MIT; solo característica
  `portal` en Linux, con `zbus` 5.19.0 MIT), `uuid` 1.29.3 (MIT o Apache-2.0)
  para los identificadores de confirmación. `cargo fetch --target
  x86_64-unknown-linux-gnu` completado. `cargo metadata --locked --offline`
  con filtro Linux mantiene Rust 1.94 como mínimo máximo declarado.
- Pasaron `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (41 aprobadas; 3 opcionales de fases anteriores
  omitidas por defecto). Las pruebas de movimiento usaron solo adaptador
  simulado y `tempdir`: última copia, cambios, enlaces, rutas DJ, confirmación,
  fallos parciales y actualización. En compilaciones de pruebas, el adaptador
  del sistema está deshabilitado.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (17/17),
  `npm run build`, `npm audit --audit-level=moderate` (sin hallazgos) y
  `git diff --check`. `npm run tauri -- build --debug --no-bundle -- --locked`
  compiló el ejecutable. En X11/AT-SPI, se verificaron ruta y cantidad,
  advertencia DJ, foco inicial en Cancelar, confirmación deshabilitada
  hasta reconocer la advertencia y cancelación con los dos fixtures intactos.
- Límites TOCTOU, disponibilidad del portal y restauración documentados en
  [`TRASH.md`](TRASH.md). No se llamó a la papelera real, no se usó música
  real y no se hicieron commits. Fase 6 pendiente de nueva solicitud.

## 2026-12-02 — Reanudación y verificación de la fase 5

- Se contrastó el estado interrumpido con todos los puntos de la fase 5. La
  implementación ya cubría vista previa, confirmación explícita, adaptador de
  papelera, revalidación, preservación de una copia, fallos parciales y
  advertencias DJ; no se repitió código ni se hicieron cambios funcionales.
- Las pruebas específicas pasaron: Rust 8/8 y frontend 4/4. Las pruebas Rust
  usan exclusivamente `FakeTrash` y `tempdir`; el adaptador del sistema
  permanece deshabilitado en compilaciones de prueba.
- La validación completa pasó con `cargo fmt --check`, `cargo clippy --locked
  --all-targets -- -D warnings`, `cargo test --locked` (41 aprobadas y 3
  opcionales omitidas), `npm run lint`, `npm run typecheck`, `npm test`
  (17/17), `npm run build` y `git diff --check`. Se usó Node 24.12.0 de la
  instalación NVM existente; el primer intento específico con Node 18.19.1
  del sistema no pudo iniciar Vitest por incompatibilidad de versión.
- No se llamó a la papelera real ni se usó música real. La fase 5 queda
  verificada; la fase 6 no se inició.

## 2026-12-02 — Mejora visual de controles

- Los botones de copiar ruta y cargar una pista muestran iconos SVG locales
  de copiar y reproducir. La barra del reproductor usa iconos de reproducir,
  pausa y detener, sin cambiar sus acciones ni el motor de audio.
- Las ayudas `Copiar`, `Reproducir`, `Pausar` y `Detener` aparecen al pasar
  el puntero o enfocar con teclado y cuentan con `title` como respaldo. Los
  botones conservan nombres accesibles que incluyen la ruta cuando corresponde;
  los SVG son decorativos y no reciben foco.
- No se añadieron dependencias, permisos ni IPC. Pasaron las pruebas focalizadas
  (6/6), `npm run lint`, `npm run typecheck`, `npm test` (17/17), `npm run
  build`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D
  warnings` y `cargo test --locked` (41 aprobadas y 3 opcionales omitidas).
  `npm run tauri -- build --debug --no-bundle -- --locked` compiló el
  ejecutable integrado. No se usaron archivos de música ni audio real y no
  se inició la fase 6.

## 2026-12-02 — Tabla de coincidencias compacta

- Las filas de duplicados y posibles coincidencias se muestran en una sola
  línea: ruta, avisos, artista, título, propiedades e iconos ya no introducen
  saltos internos. Las acciones de copiar y reproducir quedan una junto a otra.
- La tabla usa tipografía de `0.875rem` (14 px con el tamaño raíz estándar).
  Las rutas completas no se recortan; cuando el contenido excede el ancho se
  conserva el desplazamiento horizontal de la región de tabla.
- Pasaron las pruebas focalizadas (7/7), `npm run lint`, `npm run typecheck`,
  `npm test` (17/17), `npm run build`, `cargo fmt --check`, `cargo clippy
  --locked --all-targets -- -D warnings` y `cargo test --locked` (41
  aprobadas y 3 opcionales omitidas). No se usó música real ni se inició la
  fase 6.

## 2026-12-02 — Barra lateral plegable

- Se añadió un botón para ocultar y mostrar la marca de la barra lateral. Al
  plegarla permanece una franja estrecha con el control para poder restaurarla;
  el contenido principal y el reproductor no cambian.
- El estado es local a la interfaz y no se persiste. El botón admite teclado,
  muestra ayuda contextual, expone `aria-expanded` y cambia su nombre accesible
  entre `Ocultar barra lateral` y `Mostrar barra lateral`.
- Pasaron la prueba focalizada (4/4), `npm run lint`, `npm run typecheck`,
  `npm test` (18/18), `npm run build`, `cargo fmt --check`, `cargo clippy
  --locked --all-targets -- -D warnings` y `cargo test --locked` (41
  aprobadas y 3 opcionales omitidas). No se usó música real ni se inició la
  fase 6.

## 2026-12-02 — Espaciado del área de trabajo

- Se eliminó el centrado con ancho máximo que ampliaba el hueco entre la barra
  lateral y el contenido. El espacio de trabajo ocupa ahora el ancho disponible
  con un margen adaptable mínimo de 16 a 24 px.
- Al plegar la barra lateral desaparece completamente su columna. El botón se
  trasladó a la esquina superior derecha del área de la aplicación, próximo a
  la barra superior de referencia, conservando las decoraciones nativas de la
  ventana y sin añadir permisos Tauri.
- En Chromium a 951 px de ancho se midieron unos 19 px entre la barra abierta
  y el contenido; plegada, la barra midió 0 px y el contenido mantuvo unos
  19 px desde el borde. La alternancia no produjo errores de consola.
- Pasaron la prueba focalizada (4/4), `npm run lint`, `npm run typecheck`,
  `npm test` (18/18), `npm run build`, `cargo fmt --check`, `cargo clippy
  --locked --all-targets -- -D warnings` y `cargo test --locked` (41
  aprobadas y 3 opcionales omitidas). No se usó música real ni se inició la
  fase 6.

## 2026-12-02 — Control lateral en la barra de título

- Tras aprobar el reemplazo de la decoración nativa, se colocó el icono del
  lateral en la misma fila que minimizar, maximizar/restaurar y cerrar. La
  región de título admite arrastre y doble clic. En la vista web se conserva
  el control lateral sin mostrar botones de ventana que no se pueden usar.
- Tauri 2.13 usa cinco permisos de ventana explícitos, limitados a `main`
  local. Se verificaron los comandos de arrastre y doble clic en el código
  de la versión instalada; no se habilitó `core:window:default`, no se cambió
  la CSP y no se añadieron dependencias.
- En Linux Mint 22.2, con Xephyr/X11 y Metacity, el ejecutable integrado
  mostró una sola cabecera. Se verificaron por clic el plegado y la
  restauración del lateral, minimizar, maximizar/restaurar y cerrar. También
  se verificaron el doble clic, el arrastre y el redimensionado desde una
  esquina. La instancia de prueba cerró con código 0.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (20/20),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (41 aprobadas, 3 opcionales omitidas). No se usó
  música real ni se probaron Windows/macOS. No se inició la fase 6.

## 2026-12-02 — Abrir la carpeta de una coincidencia

- Se añadió una lupa junto a Reproducir en las dos tablas. Abre la carpeta
  contenedora en el gestor predeterminado de Linux, sin abrir la pista.
  `file_open_location` se autoriza solo en `main` local y recibe únicamente
  los IDs de escaneo y archivo; no se amplió la CSP.
- Rust revalida la raíz y la identidad de la pista sin seguir enlaces. Se
  reutiliza GIO 0.22.11 (MIT, ya en el grafo) para abrir la carpeta con la
  aplicación asociada a `inode/directory`. El gestor recibe una ruta: otro
  proceso todavía podría alterarla entre la validación y la apertura (TOCTOU).
- Prueba nativa X11/AT-SPI con duplicados sintéticos y un gestor de prueba:
  GIO entregó únicamente la ruta de la subcarpeta con espacios y `#`; la pista
  quedó intacta. Las pruebas automatizadas también cubren identificadores
  caducados, archivos sustituidos y directorios reemplazados por enlaces.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (21/21),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (44 aprobadas y 3 opcionales omitidas). No se usó
  música real, no se llamó a la papelera y no se inició la fase 6.

## 2026-12-02 — Desplazamiento vertical bajo la barra de título

- La barra vertical pertenecía al documento completo, por lo que empezaba a
  la altura de Cerrar aunque la cabecera estuviera anclada. En `src/styles.css`
  se acotó el desplazamiento a la fila central del layout: la cabecera y el
  reproductor quedan fuera de esa región.
- Prueba nativa con WebKitGTK 2.52.3 en Xephyr/X11, con 32 archivos sintéticos:
  a 1080 × 680 el selector se pintó antes de interactuar; a 1080 × 680 y
  480 × 420, la rueda, AvPág tras el enlace de salto y el arrastre de la
  barra debajo de la cabecera desplazaron la biblioteca sin mover Cerrar
  ni el reproductor.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (21/21),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (44 aprobadas y 3 opcionales omitidas). Sin cambios
  de backend o permisos, sin música real ni avance a la fase 6.

## 2026-12-02 — Seleccionar la pista en el explorador

- La lupa solicita a `org.freedesktop.FileManager1.ShowItems`, por el D-Bus
  local de sesión mediante GIO, que seleccione la pista. Se conserva
  `file_open_location` con los mismos IDs, la revalidación sin seguir enlaces
  y el trabajador bloqueante. No se añadieron dependencias ni permisos.
- Sin D-Bus, servicio o método compatible, se abre solo la carpeta mediante
  el gestor predeterminado. El límite de espera de `ShowItems` es de 2 s;
  ante una espera agotada no se abre otra ventana, porque el gestor pudo
  haber atendido la primera petición. Persiste el riesgo TOCTOU al pasar una
  ruta al gestor después de verificarla.
- En Linux Mint, Xephyr/X11 y una sesión D-Bus aislada, Nemo 6.4.5 informó
  por AT-SPI que solo `b.wav` estaba seleccionado al pulsar su lupa, aunque
  `a.wav` también estaba en la subcarpeta con espacios y `#`. Ambas pistas
  sintéticas quedaron intactas. Otra prueba nativa sin D-Bus confirmó que
  el gestor simulado recibió solo la carpeta.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (21/21),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (47 aprobadas y 3 opcionales omitidas). No se
  abrió música real ni se inició la fase 6.

## 2026-12-02 — Deslizador de volumen

- El reproductor muestra una barra horizontal nativa en lugar del
  desplegable, sin porcentaje visible. Admite arrastre y teclado; el mínimo
  se anuncia como `Silencio`. No cambian el motor, el IPC ni los permisos.
- La interfaz conserva el nivel elegido mientras espera la confirmación y
  acumula como máximo un ajuste pendiente. Cambiar de pista tiene prioridad
  sobre ese ajuste; si el comando falla se vuelve al nivel confirmado.
- En WebKitGTK/X11 aislado, con WAV sintético silencioso, se comprobó el
  ajuste por flecha, Inicio, Fin y arrastre. Las pruebas con IPC simulado
  verificaron que solo se envía el último nivel pendiente y que el control
  se recupera tras un error.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (23/23),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (47 aprobadas y 3 opcionales omitidas). No se usó
  música real ni se inició la fase 6.

## 2026-12-02 — Indicador de reproducción en cada pista

- El botón de una pista muestra Pausar solo cuando Rust confirma que está
  reproduciéndose. Se identifica por escaneo y archivo. Pulsar esa fila pausa
  o reanuda la sesión actual sin recargar la canción; otra pista conserva la
  acción de cargar y reproducir. No cambian el motor, el IPC ni los permisos.
- Las pruebas de frontend verificaron la identidad de la pista y la vuelta
  al icono Reproducir al cambiar, parar, terminar o fallar. En WebKitGTK/X11
  aislado, con dos WAV sintéticos silenciosos y salida ALSA nula, se verificó
  en la tabla de exactos el cambio de icono accesible, pausa, reanudación,
  cambio de pista y parada.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (25/25),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (47 aprobadas y 3 opcionales omitidas). No se usó
  música real ni se inició la fase 6.

## 2026-12-02 — Barra de progreso del escaneo

- La búsqueda inicial muestra un tramo azul indeterminado, animado solo
  cuando no se ha solicitado reducir el movimiento. Durante el análisis,
  el relleno usa los contadores reales. Se distingue la preparación de
  resultados del escaneo completado, que conserva la barra llena.
- En WebKitGTK/X11 aislado, con 194 archivos sintéticos, se midió un tramo
  azul parcial durante el análisis y se confirmó el relleno al terminar.
  Las pruebas de interfaz cubren también cancelación y error sin marcar la
  sesión como completada.
- Pasaron `npm run lint`, `npm run typecheck`, `npm test` (27/27),
  `npm run build`, `npm run tauri -- build --debug --no-bundle -- --locked`,
  `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
  y `cargo test --locked` (47 aprobadas, 3 opcionales omitidas). Sin cambios
  de backend ni permisos, sin música real ni avance a la fase 6.

## 2026-12-10 — Fase 6: QA y empaquetado

- Verificada la fase 5 con la suite actual, incluido el adaptador simulado
  de papelera. La configuración específica de Linux activa el paquete
  Debian, con dependencias explícitas de ALSA y glibc 2.39 además de las
  bibliotecas GTK/WebKitGTK que añade Tauri. El procedimiento y la prueba
  nativa quedan en [`QA.md`](QA.md).
- Entorno: Linux Mint 22.2 x86_64, Intel Core Ultra 7 155H, glibc 2.39,
  GTK 3.24.41, WebKitGTK 2.52.3, ALSA 1.2.11, Rust/Cargo 1.99.1 y
  Node 24.12.0/npm 11.6.2 de NVM. `cargo metadata --locked --offline`
  con filtro Linux confirma Rust 1.94 como mínimo máximo declarado.
  Faltan `libxdo-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` y
  `patchelf`. El portal de papelera de la sesión anuncia versión 1.
  No se añadieron crates ni paquetes npm. Tauri, CLI y `tauri-build`
  mantienen licencia Apache-2.0 o MIT. Para QA se usaron las herramientas
  del sistema `python3-pyatspi` 2.46.1 (LGPL-2) y `python3-xlib` 0.33
  (LGPL-2.1+); no se incluyen en el paquete.
- Revisión de permisos: los diez comandos Rust registrados tienen
  permisos explícitos en el manifiesto; la única capacidad es para
  `main` local, con cinco permisos concretos de ventana. No se concede
  IPC remoto, protocolo de archivos ni acceso de plugin al sistema
  de archivos. La CSP restringe recursos por defecto y conexiones al IPC.
  El selector autoriza la raíz en Rust; las otras operaciones de archivo
  reciben IDs y revalidan identidad y ámbito. Se mantienen los límites
  TOCTOU documentados en [`TRASH.md`](TRASH.md) y [`PLAYBACK.md`](PLAYBACK.md).
- Pasaron `cargo fmt --check`, `cargo clippy --locked --offline
  --all-targets -- -D warnings`, `cargo test --locked --offline`
  (47 aprobadas) y `cargo test --locked --offline -- --ignored`
  (3/3, con los seis formatos sintéticos, duplicados preparados y salida
  ALSA nula). Pasaron `npm run lint`, `npm run typecheck`, `npm test` (27/27)
  y `npm audit --audit-level=moderate` (sin hallazgos). También pasó
  `cargo build --locked --offline --features custom-protocol`.
- AT-SPI expuso los botones de paginación pero omitía el número de página.
  Se convirtió el contador en un estado accesible de actualización
  no intrusiva y se amplió la prueba frontend de paginación.
- Pasó `npm run tauri -- build --debug -- --locked --offline`; ejecutó
  `npm run build` y generó el `.deb` de depuración (69,44 MiB). El binario
  extraído pasó la prueba nativa de 30.000 WAV en Xephyr/AT-SPI.
  Tauri CLI 2.13.0 empaqueta `libgsttauriasset.so` 0.0.2 (MIT o Apache-2.0);
  el SHA-256 del archivo coincidió con el fijado por el bundler. La función
  `protocol-asset` está ausente del grafo de Cargo; el runtime no usa el
  plugin empaquetado.
- Pasó `npm run tauri -- build -- --locked --offline` con la configuración
  final. Paquete de producción: `src-tauri/target/release/bundle/deb/SpinCleaner_0.1.0_amd64.deb`
  (5,38 MiB). `dpkg-deb` verificó metadatos y contenido, las cuatro sumas
  internas coincidieron, `desktop-file-validate` pasó y `ldd` resolvió todas
  las bibliotecas del binario. `readelf` informó `GLIBC_2.39` como versión
  máxima requerida. `apt-get -s install` resolvió el paquete sin instalar
  ni eliminar otros paquetes. SHA-256 del artefacto:
  `3391cf8a9ca75817ab63f8b389e10dc69ebaccd952f8309901d180db3b5430ca`.
- Prueba nativa del binario **de producción** extraído, con Xephyr/X11 y
  AT-SPI: se verificaron el enlace de salto, el foco del área principal,
  el acceso al selector con Tab, el progreso con nombre accesible y la
  paginación por teclado. Se analizaron 25.000 de los 30.000 WAV sintéticos,
  con aviso por las 5.000 rutas omitidas. Una segunda sesión se canceló,
  mostró resultados parciales y volvió a habilitar el selector.
  Primera página: **2,654 s** desde confirmar la carpeta. Respuesta a
  teclado: **30,2 ms** para plegar la barra lateral mientras escaneaba,
  **137,9 ms** para la segunda página y **650,7 ms** hasta mostrar
  la cancelación. Pico muestreado: **207,5 MiB RSS** del proceso principal
  y **511,3 MiB PSS** del árbol con WebKit. Son observaciones de una
  ejecución; la latencia se mide en AT-SPI y no en el pintado de pantalla.
- Sin publicación, instalación del `.deb`, commits ni uso de la papelera
  real o de música real. AppImage y RPM no se generaron; Windows y macOS
  no se validaron por falta de entornos nativos. La fase 7 no se inició.
