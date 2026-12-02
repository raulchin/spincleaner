# SpinCleaner

Aplicación de escritorio local para revisar duplicados musicales. La fase 2
permite seleccionar una carpeta y recorrerla en modo de solo lectura, con
progreso y cancelación. Todavía no detecta duplicados ni reproduce audio.

## Escanear una carpeta

En **Biblioteca**, elige si quieres incluir subcarpetas y pulsa **Seleccionar
carpeta**. Se muestran los archivos revisados, los candidatos por extensión,
su tamaño lógico y los avisos. No se lee el contenido de los archivos. Si
cancelas un escaneo, se conservan los resultados parciales.

Se omiten enlaces simbólicos. El total no incluye candidatos con enlaces
duros y no representa espacio recuperable. La interfaz muestra hasta 100
candidatos y 20 avisos por escaneo, sin truncar los conteos.

## Desarrollo en Linux Mint

- Node.js 24 LTS y npm. Con NVM y Node 24 ya instalado, ejecuta `nvm use` desde
  la raíz del proyecto. El Node 18 del sistema no es compatible.
- Rust estable desde 1.94 (requerido por el diálogo nativo), Cargo, `rustfmt`
  y `clippy`. Consulta `docs/PROGRESS.md` para la versión probada.
- Compilador C, `pkg-config`, GTK 3 y WebKitGTK 4.1 para la ventana nativa.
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

Para las fases y comandos del kit de OpenCode, consulta
[`docs/ROADMAP.md`](docs/ROADMAP.md) y [`.opencode/commands/`](.opencode/commands/).
No uses música real en pruebas; conserva copias de seguridad de tus bibliotecas.
