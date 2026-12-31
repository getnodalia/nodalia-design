# nodalia-cloud

[Servidor propio, cuenta web opcional, cliente de carpeta y Docker Compose](server/README.md). En alfa, con pruebas locales de protocolo. Las apps pueden usar `device::working_copy` para respetar la elección por app, `device::link_device` para guardar una clave en el llavero y `device::CREATE_ACCOUNT` para el alta voluntaria. El servicio público sigue pendiente.

Archivos en la nube de cada persona, para todas las apps de Nodalia: se conecta una nube una vez y Letra, Celdas, Lámina, Papel y el resto ven los mismos archivos desde cualquier equipo.

- **Modo de nube propia.** Los archivos viajan solo entre el equipo de la persona y su propia nube.
- **Nubes:** un servidor WebDAV (Nextcloud, ownCloud, un NAS) o una carpeta que otro programa ya sincroniza (iCloud Drive, Dropbox, OneDrive, Syncthing). Cada una implementa [`Backend`](crate/src/backend.rs); las apps no saben cuál hay debajo.
- **Cuentas compartidas por la suite.** [`Accounts`](crate/src/account.rs) vive en `…/nodalia/cloud.json`, que el Launcher y cada app leen y escriben, así que no hay protocolo entre ellos y funciona sin el Launcher. El archivo no guarda ningún secreto: las contraseñas están en el llavero del sistema bajo el servicio «Nodalia Cloud» (`nodalia-secrets` en macOS, `keyring` en Linux y Windows). Una app puede elegir otra nube, o ninguna, en `…/nodalia/apps/<app>.json`.
- **Copia de trabajo local.** [`Mirror`](crate/src/mirror.rs) abre y guarda sobre un archivo en la caché: `open` solo descarga si la marca (ETag) del archivo cambió, `save` encola la subida y `flush` envía lo pendiente al volver la conexión. La cola y el último listado de cada carpeta sobreviven a un reinicio, y varias apps abiertas a la vez con la misma cuenta los comparten sin pisarse.
- **Nadie pierde trabajo.** Una subida lleva `If-Match` con la marca con la que se abrió el archivo. Si otra persona guardó antes, no se sobrescribe nada: la versión local sube al lado como `Nombre (conflicto Ana 2026-12-16).xlsx` y la caché toma la versión de la nube.
- **Lo que llega del servidor es hostil.** Un [`CloudPath`](crate/src/path.rs) nunca sale de la carpeta de la cuenta ni de la caché (sin `..`, barras invertidas ni caracteres de control), los listados y sus respuestas XML tienen tope, no se siguen redirecciones y la contraseña solo viaja por `https://` o, sin cifrar, a este equipo o a esta red (`address_safety`).

Todas las llamadas que tocan la nube o el llavero pueden bloquear: se hacen desde un hilo aparte.

## Qué no hace todavía

- La interfaz compartida (explorador de archivos y sección de Preferencias) y el hilo de sincronización en segundo plano.
- Compartir desde la app, bloqueo y presencia; S3; cifrado en reposo; coedición en tiempo real.
- No se ha probado contra un servidor Nextcloud, ownCloud ni un NAS reales: las pruebas usan un servidor WebDAV en memoria escrito para ellas.
