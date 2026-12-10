# QA y empaquetado en Linux Mint

## Paquete local

Con los [requisitos de desarrollo](../README.md#desarrollo-en-linux-mint)
instalados y las dependencias de npm y Cargo disponibles:

```bash
npm run tauri -- build -- --locked --offline
```

En Linux, Tauri aplica `src-tauri/tauri.linux.conf.json` y genera el
ejecutable de producción y el `.deb` bajo `src-tauri/target/release/`.
El paquete declara GTK, WebKitGTK, ALSA y glibc 2.39 como mínimo (Linux Mint
22). La papelera requiere además un
[portal de sesión funcional](TRASH.md#dependencia-del-sistema-y-recuperación).
El paquete se construye para el sistema anfitrión. No se garantiza
compatibilidad con distribuciones anteriores a la usada para compilar:
consulta las [limitaciones de Tauri para Debian](https://v2.tauri.app/distribute/debian/#limitations).

`--offline` se aplica a Cargo. El empaquetador Tauri CLI 2.13.0 incluye
[`gst-plugin-tauri` 0.0.2](https://github.com/tauri-apps/tauri-gstreamer-plugin/tree/gst-plugin-tauri-v0.0.2)
(MIT o Apache-2.0) y puede descargarlo si no está en su caché. El ejecutable
no habilita `protocol-asset`, por lo que Tauri no registra ese plugin
para SpinCleaner. El audio integrado usa Rodio.

Para comprobar un paquete sin instalarlo:

```bash
pkg=src-tauri/target/release/bundle/deb/SpinCleaner_0.1.0_amd64.deb
dpkg-deb --info "$pkg"
dpkg-deb --contents "$pkg"
scratch=$(mktemp -d "${TMPDIR:-/tmp/opencode}/spincleaner-package.XXXXXX")
dpkg-deb --extract "$pkg" "$scratch"
desktop-file-validate "$scratch/usr/share/applications/SpinCleaner.desktop"
ldd "$scratch/usr/bin/spincleaner"
apt-get -s install "$PWD/$pkg"
```

## Prueba nativa repetible

Usa `/usr/bin/python3` con `python3-pyatspi` y `python3-xlib`, Xephyr
desde una sesión gráfica X11, Metacity y `dbus-run-session`. Son herramientas
de QA; el paquete no depende de ellas. Con el display `:98` libre, ejecuta
desde la raíz (con `scratch` de la extracción anterior):

```bash
(
  runtime=$(mktemp -d "${TMPDIR:-/tmp/opencode}/spincleaner-session.XXXXXX")
  Xephyr :98 -screen 1200x800 -nolisten tcp &
  xephyr=$!
  trap 'kill "$xephyr"; rmdir "$runtime" 2>/dev/null || true' EXIT
  export DISPLAY=:98
  for attempt in {1..20}; do
    if xset q >/dev/null 2>&1; then break; fi
    sleep 0.1
  done
  GSETTINGS_BACKEND=memory GIO_USE_VFS=local XDG_RUNTIME_DIR="$runtime" dbus-run-session -- bash -ec '
    gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
      --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled "<true>"
    metacity --sm-disable &
    wm=$!
    trap "kill $wm" EXIT
    NO_AT_BRIDGE=0 /usr/bin/python3 scripts/linux-qa.py "$1"
  ' _ "$scratch/usr/bin/spincleaner"
)
```

El script crea 30.000 WAV cortos (100 grupos sintéticos), abre la carpeta
con el selector nativo y comprueba el límite de 25.000 rutas. Verifica
nombres accesibles, foco, teclado, paginación y cancelación. Mide el tiempo
hasta resultados, la respuesta de la barra lateral durante el escaneo y la
paginación, y el tiempo hasta observar la cancelación. Son tiempos observados
en el árbol AT-SPI, con sondeo cada 25 ms, no tiempos de pintado. Muestra el
pico muestreado de RSS del proceso principal y de PSS sumado para su árbol
de procesos (incluido WebKit), con un intervalo de 200 ms entre muestras.

El fixture mide este recorrido y el límite de rutas; no representa el coste
de decodificar ni hashear una biblioteca real. La prueba no mueve archivos a
la papelera ni sustituye una evaluación completa con lector de pantalla.
Consulta [el registro de progreso](PROGRESS.md) para resultados por entorno.
