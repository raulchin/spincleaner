# Roadmap
1. Base: scaffold Tauri 2 + React TS, layout oscuro, configuración mínima, scripts y pruebas. No sobrescribir proyecto existente.
2. Scanner: selector, sesión autorizada, recorrido, progreso, cancelar, tamaños y errores; pruebas con tempdir.
3. Duplicados: agrupación por tamaño/hash, hardlinks, metadata, posibles coincidencias separadas, estadísticas y tabla filtrable. Pruebas de archivos iguales renombrados, mismo tamaño distinto contenido, tags faltantes y versiones DJ.
4. Audio: spike de codecs y seek en Linux; motor Rust, hilo/actor de reproducción, eventos de estado, controles y pruebas. Mostrar formatos no soportados.
5. Gestión segura: vista previa de operaciones, confirmación, papelera, revalidación, bloqueo de última copia, fallos parciales, advertencia Rekordbox. Probar con adaptador simulado, nunca papelera real sin autorización.
6. QA y empaquetado: fixture grande, latencia UI y memoria medidas, cancelación, accesibilidad, revisión de permisos, builds Linux; Windows/macOS solo validar en entornos nativos disponibles.
7. Opcional: huella acústica Chromaprint local, comparación de codificaciones, export CSV e historial según necesidad. No tratar coincidencia acústica como autorización de borrado.
