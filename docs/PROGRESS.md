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
