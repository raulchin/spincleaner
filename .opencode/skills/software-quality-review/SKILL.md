---
name: software-quality-review
description: Revisión senior de seguridad, pruebas, rendimiento y mantenibilidad.
---
# software-quality-review
Revisa diff e impacto; KISS, DRY, errores tipados, funciones preferiblemente <25 líneas y archivos lógicos <250; justifica excepciones. Tests sintéticos, sin música real. Ejecuta checks Rust y frontend disponibles, revisa dependencias/licencias, permisos, rutas, cancelación y memoria. Reporta hallazgos por severidad con archivo y línea, pruebas reales y pendientes. No modificar código en revisión salvo pedido explícito.
Lee AGENTS.md y respeta sus restricciones.
