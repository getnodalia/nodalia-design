# Suite de ingeniería: auditoría de diciembre de 2026

Estado medido el 2026-12-09 sobre los repositorios, no sobre capturas: todavía no se han
ejecutado las aplicaciones para esta ronda (se anota abajo qué falta comprobar a ojo). Es la base
del rediseño de Engineering; cada fila dice dónde está la prueba y qué se hace con ella.

## Hallazgos

| # | Hallazgo | Evidencia | Acción |
| --- | --- | --- | --- |
| 1 | Cinco revisiones distintas de `nodalia-theme` en seis apps. Cada app ve una suite distinta. | Torno, Forja y Vortia `a44fa27`; Ábaco `439be6c`; Circuito `46c7017`; Código `8bb4b7d`. | Subir todas a la misma revisión cuando se publique cada pieza compartida (fase 2/4). |
| 2 | Tres implementaciones de gráficos científicos, ninguna compartida. | Circuito `plotview.rs` (309) y `plot.rs` (510); Ábaco `figure.rs` (786); Vortia `residuals.rs` (337), `convergence.rs`. Ninguna usa `egui_plot`. | `engineering::chart` (hecho: ejes con prefijos SI, log, zoom, desplazamiento, cursor, decimación). Adoptar en Circuito, Vortia y Ábaco 2D. |
| 3 | Espacios de trabajo reimplementados por app. | Torno `workspace.rs` (1972 líneas), Circuito `workspace.rs` (921), Forja `apps/forja/src/workspace.rs` (403). Sin guardado ni restablecimiento común. | `engineering::workspace` (hecho: modelo, guardar como, restablecer, texto versionado tolerante). Migrar Circuito primero. |
| 4 | Sin vocabulario de color con significado fijo. | Cada app elige sus rojos y verdes para errores, resultados y selección. | `engineering::semantic::Meaning` (hecho), con glifo para no depender solo del color. |
| 5 | Densidad fija. | `layout` son constantes; ninguna app ofrece compacto/cómodo. | `engineering::density::Density` (hecho): escala y persistencia; falta cablear las medidas de `layout`. |
| 6 | Navegación 3D por app. | Torno `navigation.rs` (4852 líneas) concentra gestos y perfiles; Vortia dibuja el suyo (`space3d.rs`). | Extraer contrato y perfiles de ratón a un módulo común (fase 2, siguiente). |
| 7 | Inspector, tabla y selector de unidades: no hay versión común. | `properties`/`property` cubren la rejilla, pero cada app escribe su campo con unidades (Circuito `inspector.rs`, Torno `design_properties.rs`). | Campo de magnitud con unidades sobre `nodalia-units` (fase 2, siguiente). |
| 8 | Nexo no está clonado en este entorno. | `ls nexo` falla; no figura entre los repositorios del proyecto. | Pedirlo al coordinador antes de la fase 4. |

## Qué no se ha hecho todavía

- Recorrido visual de las aplicaciones en claro y oscuro (se hará con Xvfb por app).
- Medidas de rendimiento antes y después (arranque, memoria, apertura de documentos, vista).
- Investigación comparada de productos externos: se hace con documentación pública y sin copiar
  interfaces; se registrará aparte, con fuentes.
- Estudios de usabilidad con personas: no existen y no se inventan. Lo que haya serán
  evaluaciones de experto y pruebas automáticas, y así se rotulará.
