#!/usr/bin/env python3
"""QA nativa sobre un ejecutable local, únicamente con WAV sintéticos."""

import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
from threading import Event, Thread
from time import monotonic, sleep
import wave

import pyatspi as atspi
from Xlib import X, XK, display
from Xlib.ext import xtest


FILE_COUNT = 30_000


def make_library(root):
    root.mkdir()
    for group in range(100):
        folder = root / f"group-{group:02d}"
        folder.mkdir()
        original = folder / "track-000.wav"
        with wave.open(str(original), "wb") as wav:
            wav.setparams((1, 2, 8000, 0, "NONE", "not compressed"))
            wav.writeframes(struct.pack("<h", group) * 800)
        payload = original.read_bytes()
        for copy in range(1, FILE_COUNT // 100):
            (folder / f"track-{copy:03d}.wav").write_bytes(payload)


def wait_for(probe, description, seconds=30):
    deadline = monotonic() + seconds
    while monotonic() < deadline:
        result = probe()
        if result:
            return result
        sleep(0.025)
    raise RuntimeError(f"No se observó: {description}")


def find(root, *, name=None, role=None, text=None, attribute=None):
    def matches(node):
        if role and node.getRoleName() != role:
            return False
        if name is not None and node.name != name:
            return False
        if attribute and attribute not in node.getAttributes():
            return False
        if text is None:
            return True
        if node.getRoleName() not in ("static", "text", "label", "paragraph", "status bar"):
            return False
        try:
            return text in node.queryText().getText(0, -1)
        except NotImplementedError:
            return False

    return atspi.findDescendant(root, matches)


def button(root, name):
    return wait_for(lambda: find(root, name=name, role="push button"), name)


def key(screen, *names):
    codes = [screen.keysym_to_keycode(XK.string_to_keysym(name)) for name in names]
    for code in codes:
        xtest.fake_input(screen, X.KeyPress, code)
    for code in reversed(codes):
        xtest.fake_input(screen, X.KeyRelease, code)
    screen.sync()


def press(screen, control, name="space"):
    if not control.queryComponent().grabFocus():
        raise RuntimeError(f"No se pudo enfocar: {control.name}")
    wait_for(lambda: focused(control), f"foco en {control.name}")
    start = monotonic()
    key(screen, name)
    return start


def focused(node):
    return node.getState().contains(atspi.STATE_FOCUSED)


def select_folder(screen, app, root):
    press(screen, button(app, "Seleccionar carpeta"))
    # GTK crea un diálogo nativo separado del documento WebKit.
    dialog = wait_for(lambda: find(app, role="file chooser"), "selector GTK")
    key(screen, "Control_L", "l")
    entry = wait_for(lambda: atspi.findDescendant(
        dialog, lambda node: node.getRoleName() in ("text", "entry") and focused(node)),
        "entrada de ruta de GTK")
    entry.queryEditableText().setTextContents(str(root))
    start = monotonic()
    key(screen, "Return")
    return start


def observe_sidebar(screen, app, current, expected):
    control = button(app, current)
    start = press(screen, control)
    wait_for(lambda: control.name == expected, expected)
    if not focused(control):
        raise RuntimeError("El control de la barra lateral perdió el foco")
    return (monotonic() - start) * 1000


def kib(pid, filename, field):
    with (Path("/proc") / str(pid) / filename).open() as source:
        return next(int(line.split()[1]) for line in source if line.startswith(field + ":"))


def process_tree(pid):
    yield pid
    children = set()
    for task in (Path("/proc") / str(pid) / "task").iterdir():
        try:
            children.update(map(int, (task / "children").read_text().split()))
        except FileNotFoundError:
            continue
    for child in children:
        try:
            yield from process_tree(child)
        except FileNotFoundError:
            continue


def sample_memory(pid, stop, peaks):
    while not stop.is_set():
        try:
            rss = kib(pid, "status", "VmRSS")
            pss = sum(kib(process, "smaps_rollup", "Pss") for process in process_tree(pid))
            peaks[0] = max(peaks[0], rss)
            peaks[1] = max(peaks[1], pss)
        except (FileNotFoundError, ProcessLookupError, StopIteration):
            pass  # Los procesos de WebKit pueden aparecer o terminar entre lecturas.
        stop.wait(0.2)


def run_scan(screen, app, root):
    start = select_folder(screen, app, root)
    wait_for(lambda: find(app, text="Escaneando…"), "estado de escaneo")
    progress = wait_for(lambda: find(app, role="progress bar"), "barra de progreso accesible")
    assert "Progreso del" in progress.name, progress.name
    sidebar_ms = observe_sidebar(screen, app, "Ocultar barra lateral", "Mostrar barra lateral")
    assert find(app, text="Escaneando…"), "El escaneo terminó antes de medir la respuesta"
    wait_for(lambda: find(app, text="Escaneo completado."), "escaneo completo", seconds=90)
    exact = wait_for(lambda: find(app, name="Duplicados exactos", role="landmark"),
                     "resultados de duplicados exactos")
    pagination = wait_for(lambda: next((child for child in exact
                                        if child.name == "Páginas: Duplicados exactos"), None),
                          "controles de paginación")
    page = wait_for(lambda: find(pagination, role="status bar", text="Página 1 de"),
                    "primera página")
    initial_page = page.queryText().getText(0, -1)
    print(f"Carpeta → primera página de resultados: {monotonic() - start:.3f} s ({initial_page})")
    print(f"Tecla → cambio accesible de la barra lateral durante el escaneo: {sidebar_ms:.1f} ms")
    wait_for(lambda: find(app, text="25.000 rutas indexadas y 5000 omitidas"),
             "25.000 rutas indexadas y 5.000 omitidas")
    start = press(screen, button(pagination, "Siguiente"))
    wait_for(lambda: find(pagination, role="status bar", text="Página 2 de"), "segunda página")
    print(f"Tecla → segunda página accesible: {(monotonic() - start) * 1000:.1f} ms")


def run_cancellation(screen, app, root):
    select_folder(screen, app, root)
    cancel = button(app, "Cancelar escaneo")
    start = press(screen, cancel)
    wait_for(lambda: find(app, text="Escaneo cancelado. Se muestran resultados parciales."),
             "cancelación con resultados parciales")
    assert not find(app, role="progress bar")
    print(f"Tecla → cancelación visible por AT-SPI: {(monotonic() - start) * 1000:.1f} ms")
    select = button(app, "Seleccionar carpeta")
    assert select.getState().contains(atspi.STATE_ENABLED)


def check_skip_link(screen, app):
    link = wait_for(lambda: find(app, name="Saltar al contenido", role="link"), "enlace de salto")
    press(screen, link, "Return")
    workspace = wait_for(lambda: find(app, role="landmark", attribute="xml-roles:main"),
                         "área de trabajo")
    wait_for(lambda: focused(workspace), "foco en el área de trabajo después del salto")
    key(screen, "Tab")
    selector = button(app, "Seleccionar carpeta")
    wait_for(lambda: focused(selector), "acceso al selector con Tab")


def main(executable):
    screen = display.Display()
    with tempfile.TemporaryDirectory(prefix="spincleaner-qa-") as scratch:
        root = Path(scratch) / "library"
        make_library(root)
        env = {**os.environ, "LANG": "C.UTF-8", "GTK_USE_PORTAL": "0",
               "XDG_CONFIG_HOME": str(Path(scratch) / "config"),
               "XDG_DATA_HOME": str(Path(scratch) / "data"),
               "XDG_CACHE_HOME": str(Path(scratch) / "cache")}
        with subprocess.Popen([executable], env=env) as process:
            stop, peaks = Event(), [0, 0]
            sampler = Thread(target=sample_memory, args=(process.pid, stop, peaks))
            sampler.start()
            try:
                desktop = atspi.Registry.getDesktop(0)
                app = wait_for(lambda: next((item for item in desktop
                                             if item.get_process_id() == process.pid), None),
                               "aplicación en AT-SPI")
                check_skip_link(screen, app)
                run_scan(screen, app, root)
                run_cancellation(screen, app, root)
                press(screen, button(app, "Cerrar"))
                if process.wait(timeout=10) != 0:
                    raise RuntimeError("El ejecutable no cerró limpiamente")
            finally:
                stop.set()
                sampler.join()
                if process.poll() is None:
                    process.kill()
            assert all(peaks), "No se obtuvieron muestras de memoria"
            print(f"Pico muestreado RSS principal: {peaks[0] / 1024:.1f} MiB")
            print(f"Pico muestreado PSS del árbol (incluye WebKit): {peaks[1] / 1024:.1f} MiB")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("Uso: /usr/bin/python3 scripts/linux-qa.py /ruta/al/binario")
    main(Path(sys.argv[1]).resolve(strict=True))
