---
name: music-duplicate-detection
description: Escaneo de música, hashing, metadatos y coincidencias acústicas.
---
# music-duplicate-detection
Recorre sin seguir enlaces por defecto; tolera errores y archivos que cambian. Agrupa por tamaño, calcula BLAKE3 completo por bloques solo en candidatos, conserva grupos estables. Identifica hardlinks. Usa Lofty para metadatos; campos opcionales. Coincidencias por tags separadas; conserva calificadores DJ. Para huellas acústicas verifica duración, umbral y falsos positivos con fixtures, nunca autorices borrado por similitud. Mide rendimiento y memoria.
Lee AGENTS.md y respeta sus restricciones.
