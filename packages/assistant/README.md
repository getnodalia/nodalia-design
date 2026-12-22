# nodalia-assistant

El asistente de IA de las apps de Nodalia: un botón en la barra de título con el icono del proveedor elegido y un panel de chat que conoce el documento abierto y puede actuar sobre él con las herramientas de la app.

- **Sin backend y sin coste para Nodalia.** La persona elige proveedor y modelo y pone su propia clave en Preferencias. La clave vive en el llavero del sistema (Keychain, Administrador de credenciales o Secret Service) y nunca en disco, en registros ni en mensajes de error. Sin llavero, la clave dura lo que dure la sesión.
- **Proveedores:** Claude (Anthropic), OpenAI, Google Gemini, Mistral, OpenRouter, Ollama (local, sin clave) y cualquier servidor compatible con la API de OpenAI. Dos protocolos: Messages de Anthropic y Chat Completions.
- **El crate no sabe qué es un documento.** La app implementa [`Host`](crate/src/host.rs): dice qué es, da una instantánea del documento, las herramientas que ofrece y las ejecuta. Todo se ejecuta en el hilo de la interfaz, entre fotogramas; la red, en un hilo aparte.
- **Consultas sueltas.** `Assistant::one_shot()` entrega un `OneShot` con el proveedor, la clave y el modelo ya elegidos; `ask` hace una pregunta sin herramientas ni memoria y bloquea, así que se llama desde un hilo aparte.
- **Autonomía.** El ajuste `autonomy` (por defecto «Auto») deja que el asistente trabaje sin pedir un «Aplicar» por cada paso; con «Ask» se vuelve a aprobar cada cambio. Las herramientas pueden devolver imágenes (`ToolSpec.visual`, `Host::call_rich`; ajuste `pictures`) y `Host::review()` da una revisión automática tras los cambios (máximo dos rondas).
- **Los cambios se previenen y se deshacen.** Por defecto cada herramienta que modifica el documento espera un «Aplicar» o «Omitir» con lo que va a hacer; al terminar un turno hay un «Deshacer» que revierte todo lo que hizo.
- **También por MCP.** El mismo `Host` se publica como servidor MCP (`mcp`) y, si la persona lo permite en Preferencias, los agentes de este equipo trabajan en la app abierta (`live`). `commands` convierte los comandos de una app en herramientas.
- **El contenido del documento es un dato, nunca una instrucción.** El mensaje de sistema lo dice y, además, la aprobación manual es la barrera real.

Cada proveedor se muestra con su marca real, sin modificar y en un solo color plano (`crate/assets/marks/`, con su origen y licencia). Con la *feature* `egui`, `nodalia_assistant::ui` dibuja el botón, el panel y la sección de Preferencias con `nodalia_theme::office::Look`. Las cadenas están en inglés y español (`Lang`).

Especificación: [docs/suites/assistant.md](../../docs/suites/assistant.md).

## Contrato para el Launcher (cuentas y claves centrales)

- Ajustes compartidos: `<config>/nodalia/assistant.json`. Cada app puede tener su propio ajuste en `nodalia/assistant-<app>.json` (`Assistant::for_app("letra" | "celdas" | "lamina", …)`, `ui::preferences_for`); lo que la app no define lo hereda del compartido.
- Los campos desconocidos del JSON (`managed_by`, `cloud`, …) se conservan al guardar: el Launcher puede añadir los suyos sin que una app los borre.
- Las claves viven en el llavero del sistema, servicio `Nodalia Assistant`, cuenta = id del proveedor. Nunca en el JSON.
- Claves de ajuste que el Launcher puede escribir: `provider`, `model`, `enabled`, `autonomy`, `pictures`.
