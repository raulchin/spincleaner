# SpinCleaner

Aplicación de escritorio local para revisar duplicados musicales. La fase 1
incluye la ventana Tauri y la pantalla inicial; todavía no lee carpetas, no
reproduce audio y no modifica archivos.

## Desarrollo en Linux Mint

- Node.js 24 LTS y npm. Con NVM y Node 24 ya instalado, ejecuta `nvm use` desde
  la raíz del proyecto. El Node 18 del sistema no es compatible.
- Rust estable, Cargo, `rustfmt` y `clippy`. Las dependencias directas de Tauri
  declaran Rust 1.92 como mínimo; consulta `docs/PROGRESS.md` para la versión probada.
- Compilador C, `pkg-config`, GTK 3 y WebKitGTK 4.1 para la ventana nativa.
  Consulta los [prerrequisitos oficiales de Tauri 2](https://v2.tauri.app/start/prerequisites/#linux)
  y el [registro de esta máquina](docs/PROGRESS.md) antes de instalar paquetes del sistema.

```bash
npm ci
npm run tauri -- dev
```

`npm run dev` sirve solo el frontend en `http://127.0.0.1:1420`. En Linux,
`tauri dev` 2.13.0 puede descargar un plugin GStreamer de desarrollo aunque
SpinCleaner no use audio ni `asset://`. El ejecutable con el frontend integrado
no necesita ese servidor ni la descarga.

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

Para las fases y comandos del kit de OpenCode, consulta
[`docs/ROADMAP.md`](docs/ROADMAP.md) y [`.opencode/commands/`](.opencode/commands/).
No uses música real en pruebas; conserva copias de seguridad de tus bibliotecas.
