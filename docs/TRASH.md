# Papelera y protección de archivos

En Linux, marca manualmente los archivos que quieres enviar desde
**Duplicados exactos** y pulsa **Revisar envío a la papelera**. El diálogo
muestra el número y las rutas completas; para confirmar hay que reconocer
la advertencia sobre referencias en Rekordbox y otras bibliotecas DJ.
No hay selección automática. Las posibles coincidencias no autorizan
operaciones. Se admiten de 1 a 100 archivos distintos de un escaneo completo
y se reserva al menos una copia no seleccionada por grupo.

La vista previa está vinculada a la sesión de escaneo, vence en cinco minutos,
es de un solo uso y se descarta al cancelar. El frontend solo envía IDs y el
identificador de la vista previa, no rutas. Al ejecutar no se permiten un
escaneo nuevo ni reaperturas de audio; se espera el acuse del reproductor
después de que suelte el descriptor.

Antes de cada movimiento se reabre la raíz autorizada sin seguir enlaces.
Se valida la identidad (dispositivo e inodo en Linux), el tamaño y los
metadatos habituales; se comparan todos los bytes con otra copia física
no seleccionada y se coteja BLAKE3 con el hash del escaneo. Después de soltar
los descriptores de comparación se revalidan ambos archivos justo antes
de pedir el movimiento. Los archivos con enlaces duros, las rutas con
representación ambigua y las rutas reconocibles de bibliotecas DJ, de
exportación Pioneer y de papelera están protegidos. No se consultan ni
modifican bases de datos DJ: no hay forma de detectar las referencias a
una pista situada fuera de las carpetas conocidas.

## Dependencia del sistema y recuperación

- Se llama exclusivamente al portal `org.freedesktop.portal.Trash` mediante
  `trash` 5.4.0 (MIT), con la característica `portal` y sin la implementación
  `freedesktop` directa. El adaptador funciona solo en Linux; si el portal, los
  permisos o el volumen no permiten la operación, se informa el fallo.
  SpinCleaner no borra permanentemente ni usa una alternativa de borrado.
- Los archivos se procesan de uno en uno, sin revertir automáticamente
  los movimientos anteriores. Se notifica el resultado de cada ruta.
  Los movimientos confirmados desaparecen de los resultados de la sesión;
  las entradas cambiadas o con resultado incierto se retiran de la sesión
  para no volver a actuar sobre ellas. La vista recalcula los grupos y
  la estimación usando las rutas restantes. Vuelve a escanear después de
  restaurar un archivo o si necesitas reagrupar resultados de metadatos.
- Para deshacer un movimiento, usa **Restaurar** en la papelera del gestor
  de archivos. La disponibilidad depende del sistema y del volumen; no
  vacíes la papelera si necesitas conservar la opción de restaurar.
- Riesgo TOCTOU residual: `trash` recibe una ruta y vuelve a abrirla para
  entregar un descriptor al portal. No hay una transacción atómica que
  una todas las revalidaciones con esa apertura y el movimiento. Un
  programa externo todavía puede cambiar la ruta o la copia conservada
  en ese intervalo. Evita operar mientras sincronizadores o bibliotecas
  DJ están modificando la carpeta.

## Pruebas

El adaptador simulado usa solo carpetas `tempdir`: simula el movimiento
con un renombrado local o devuelve un fallo. Las pruebas del frontend
simulan IPC. La comprobación nativa solo abre y cancela la vista previa;
no pulsa la confirmación. No se prueba el movimiento real sin autorización
específica.
