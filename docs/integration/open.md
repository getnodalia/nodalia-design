# Abrir archivos desde el gestor de archivos

Hacer doble clic en un documento en Finder, el Explorador de Windows o el gestor de archivos de Linux abre la app que lo trata. Cada sistema decide cuál mirando lo que el paquete de la app instala; el crate `nodalia-open` (`packages/open`) es la otra mitad, la de dentro de la app: no dibuja nada y no depende de ningún toolkit, así que lo usan por igual las apps de egui y las de Rust sin toolkit. Las apps GTK usan `GApplication` (`HANDLES_OPEN`), que hace lo mismo.

## Qué hace cada sistema

| Sistema | Cómo llega el archivo | Qué hace el crate |
| --- | --- | --- |
| Windows | Argumento de la línea de órdenes (`"%1"` del verbo `open` del MSI) | `files_from_args`; si la app ya corre, la nueva instancia le entrega los archivos y sale |
| Linux | Argumento (`%F` o `%U` en `Exec=` del `.desktop`), a veces como URL `file://` | Lo mismo; las URL `file://` se convierten en rutas |
| macOS | **Ninguno.** LaunchServices envía a la app el evento Apple `aevt`/`odoc`, también en el arranque en frío | Registra un manejador de `NSAppleEventManager` sin tocar el delegado de winit y deja las rutas en la cola |

Sin ese manejador, en macOS la app contesta «no puede abrir archivos de este formato» aunque el `Info.plist` la declare propietaria del tipo.

## Cómo se usa

Al principio de `main`, en el hilo principal y antes de crear el bucle de eventos:

```rust
use nodalia_open::{Config, Launch};

let opener = match Config::new("dev.danielmiguelt.Forja").start(std::env::args_os().skip(1)) {
    Launch::Forwarded => return std::process::ExitCode::SUCCESS, // la app que ya corría los abrió
    Launch::Run(opener) => opener,
};
let first = opener.initial_files().to_vec(); // los de la línea de órdenes, como hasta ahora
```

Cuando existe la ventana, `opener.set_wake(move || ctx.request_repaint())`, y en cada fotograma `for path in opener.take_files() { app.open(path) }`. Si la app pide confirmación antes de salir en macOS (documentos sin guardar), `Config::handle_quit(true)` entrega también el evento de salir del Dock como `Request::Quit` (`opener.drain()`); sin esa opción AppKit sigue cerrando como siempre.

- `Config::hand_over(false)` para las ejecuciones de automatización (`--control`), `--new-instance` y similares: abren sus archivos en una app propia y no reciben los de otras.
- Un lanzamiento con cualquier opción (`--control 7979`, `--screenshot x.png`) nunca se entrega a otra instancia, solo uno que no pasa más que rutas.
- Al abrir, la app decide qué hacer con cada ruta (otro documento, una pestaña, traer al frente el que ya la tiene) igual que con Archivo › Abrir.

## Cómo se entrega a la app que ya corre

La app que corre escucha en un puerto de `127.0.0.1` y escribe el puerto y dos cadenas aleatorias en `instance.json` (`$XDG_RUNTIME_DIR/<id>/` en Linux, `%LOCALAPPDATA%\<id>\` en Windows; solo legible por su dueño). La instancia nueva se conecta; la que corre le dice la primera cadena, que solo conoce quien pudo leer el archivo, y solo entonces la nueva envía la segunda (el token) y las rutas absolutas en una línea JSON. La que corre comprueba el token, se queda con las rutas que son archivos existentes (a lo sumo 256), responde y las pone en la cola. Un archivo de extremo viejo, un puerto ocupado por otro proceso, una respuesta equivocada o el silencio hacen que la instancia nueva arranque como app propia, nunca que falle. Nada de lo recibido se ejecuta. En macOS no se usa: LaunchServices ya entrega los documentos a la app que corre.

## Los archivos que declara el paquete

El crate no decide qué tipos abre una app; eso lo declara su paquete, y cada sistema lo lee de un sitio distinto:

- **Linux**: `MimeType=` del `.desktop` (con `%F` o `%U` en `Exec`) y, para los tipos propios, un `*.mime.xml` de shared-mime-info.
- **macOS**: `CFBundleDocumentTypes` (qué abre) y `UTExportedTypeDeclarations`/`UTImportedTypeDeclarations` (qué es el tipo) del `Info.plist`.
- **Windows**: un `ProgId` por tipo con su verbo `open` en el MSI y la extensión en `OpenWithProgids`.

Regla común: el tipo propio de la app (`.torno`, `.toma`, `.pulso`…) lo declara con rango de propietario; los formatos corrientes de otros programas (`.docx`, `.png`, `.pdf`, `.dxf`…) se registran como «puede abrirlo», sin quitarle a nadie el programa predeterminado.

## Verificación

`cargo test` en `packages/open/crate` prueba la lectura de argumentos, la cola y la entrega entre dos lanzamientos reales (también con un impostor en el puerto, un token equivocado, mensajes basura y un extremo viejo). El CI lo ejecuta en Linux y Windows, y comprueba en Linux que el manejador de macOS compila y pasa clippy. **Lo que no se ha probado aquí es el evento Apple en un Finder real**: el manejador sigue el de `fmv-macos-events` (MIT OR Apache-2.0, de los autores de FastMarkdownViewer), que ya usaban diez apps, pero no se ha ejecutado en una Mac.
