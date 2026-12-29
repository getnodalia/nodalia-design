# Nodalia Cloud · alfa local

Servidor propio para archivos de cualquier aplicación, con gestión web opcional. Funciona con Python 3.11 o posterior y SQLite. No necesita cuenta de Nodalia, DNS de Nodalia, Stripe ni servicios de terceros. La construcción del contenedor necesita una imagen base de Python. El servidor no envía telemetría.

## Prueba local con Docker Compose

Desde esta carpeta (`packages/cloud/server`):

```sh
docker compose up -d --build
```

Abre [Crear cuenta](http://127.0.0.1:8787/cuenta/#crear) en el mismo equipo. Guarda la contraseña en tu gestor. No hay recuperación por correo. El registro crea un espacio privado de 2 GB decimales. En la cuenta, genera una clave por equipo y copia el usuario de dispositivo y la clave. En Nodalia Launcher, entra en Cuentas, añade un servidor WebDAV y usa `http://127.0.0.1:8787/dav/` y esos dos datos. Se puede revocar el dispositivo sin cambiar la contraseña de la web. Las credenciales de otro servidor se introducen únicamente en el equipo. La dirección que decidas guardar en la web es una referencia, no activa sincronización ni traslada archivos.

El volumen `files` conserva la base al ejecutar `docker compose down`. Haz copias y prueba la restauración antes de usar datos importantes. Para una copia consistente, detén el servicio y copia el volumen entero, con sus archivos auxiliares de SQLite. No uses `down -v` para actualizar. La base está en `/app/data/cloud.sqlite`, bajo UID 10001. La imagen no incluye claves ni los datos del directorio de trabajo.

## Sin formulario ni cuenta comercial

Para cerrar el registro quita `--registration` del comando en Compose y recrea el contenedor. Los usuarios existentes conservan su acceso. Otra opción es arrancar directamente con `python3 server.py serve` en la interfaz local. Desde la misma carpeta, el administrador puede aprovisionar credenciales WebDAV sin crear perfiles web. Con Compose, usa estos ejemplos con nombres nuevos:

```sh
docker compose exec cloud python server.py create laboratorio --gb 20
docker compose exec cloud python server.py invite ana laboratorio
docker compose exec cloud python server.py invite visitante laboratorio --read-only
docker compose exec cloud python server.py quota laboratorio --gb 50
docker compose exec cloud python server.py revoke visitante
```

Cada alta imprime una clave aleatoria una sola vez. Evita redirigirla a historiales, registros o chats. La invitación da acceso al espacio completo. Usa un espacio separado por equipo o proyecto. La revocación afecta a las peticiones siguientes. El cambio de cuota conserva los archivos. El límite se comprueba de nuevo en la transacción que guarda cada escritura.

## Trabajar desde varias aplicaciones

- En Nodalix, la propuesta en Ajustes y Archivador usa el montaje de rclone en `~/Nube/<nombre>`. Introduce la URL WebDAV y las credenciales de dispositivo. El fichero de configuración del montaje es privado para el usuario, con la clave ofuscada de forma reversible por rclone. El montaje requiere FUSE. No uses el cliente de carpeta sobre el montaje.
- En otros equipos puedes usar el cliente independiente `sync.py` con una carpeta vacía dedicada. Genera una clave propia por equipo y sustituye USUARIO por el identificador de dispositivo que muestra la web. El programa solicita la clave sin mostrarla. Omite `--watch` para una sola pasada.

```sh
python3 sync.py http://127.0.0.1:8787 USUARIO "$HOME/Nodalia Cloud" --watch
```

Guarda tus documentos desde cualquier app en esa carpeta. Puedes elegirla como carpeta sincronizada del Launcher. El cliente compara versiones cada 30 segundos y mantiene el estado en `.nodalia`. No cambies ese directorio de equipo. La primera conexión requiere una carpeta vacía. No uses la carpeta de inicio ni el directorio de datos del servidor.

El panel web permite buscar por nombre en la carpeta actual, descargar y añadir archivos de hasta 64 MB. Puedes previsualizar y editar TXT y Markdown UTF-8 de hasta 1 MB con Ctrl+S o ⌘S. Cuando cambia la versión se conserva el texto en el editor para que puedas copiarlo. Los archivos de oficina se editan en las aplicaciones. El menú del avatar reúne la cuenta, la vinculación de aplicaciones y la nube propia. La comparativa de planes solo aparece si se habilita el entorno de pruebas de Stripe. Sus importes son ilustrativos y el importe del pago de prueba lo determina Stripe. Para archivos mayores usa WebDAV. El cliente conserva ambas versiones en un conflicto. No propaga borrados automáticamente, informa de ausencias para revisión y omite archivos ocultos, temporales y nombres no portables. No sincroniza permisos, enlaces ni metadatos especiales. No combines ediciones en paralelo sobre una base de datos viva, un perfil de navegador ni un proyecto abierto con escrituras relacionadas. Las transacciones son por archivo. Usa archivos de prueba. La colaboración se hace por versiones. No se combinan cambios en tiempo real. rclone y otros clientes que no usan precondiciones pueden sobrescribir cambios.

## Abrir y guardar copias desde las aplicaciones

En las ramas de escritorio de Letra, Celdas y Lámina que incluyen el selector, vincula una cuenta WebDAV en Preferencias o en el Launcher. Elige la cuenta que vas a usar en esa aplicación. Los controles de copia solo se muestran con una cuenta WebDAV seleccionada.

En Archivo → Abrir, despliega «Abrir una copia», comprueba el servidor y navega por sus carpetas. Elige un documento y, al terminar la descarga, confirma la apertura. La copia se abre sin una ruta de escritura local. En Archivo → Guardar como, despliega «Guardar una copia», elige una carpeta y escribe un nombre nuevo. Se envía una copia del documento actual en DOCX, XLSX o PPTX según la aplicación. La operación conserva la ruta de guardado y el estado de cambios del documento de origen. Guardar o pulsar Ctrl+S no actualiza la copia remota.

El límite de esta vía es de 64 MB por archivo. Para formatos distintos, proyectos mayores o sincronización continua usa una carpeta. Se solicita al servidor que rechace la escritura si el destino ya existe mediante `If-None-Match: *`. Si usas otro servidor comprueba que respeta esta condición. No hay fusión de cambios. Las copias abiertas desde la nube que requieran contraseña deben descargarse y abrirse desde el disco.

## Límites del piloto

El servicio escucha por defecto solo en el equipo anfitrión. No expongas directamente el servidor Python a Internet. Para pruebas privadas entre equipos usa un proxy HTTPS de confianza que conserve Host, Authorization, Destination y los métodos WebDAV, con límites por IP, tiempos y tamaño. Define CLOUD_ORIGIN con el origen exacto sin barra final (por ejemplo `https://nube.ejemplo.es`). En redes compartidas cierra el registro tras crear las cuentas. Falta limitar altas y reintentos por usuario y origen, recuperar cuentas, auditar el servicio y verificar el despliegue. Los archivos no se cifran de extremo a extremo. Utiliza almacenamiento cifrado en el anfitrión. Reserva espacio para la copia temporal, la base y su diario. El límite lógico de cada cuenta no limita el volumen físico. Un proceso por volumen.

El modo de prueba de facturación está desactivado. Solo el operador de una instancia de pruebas debe configurar STRIPE_TEST_KEY, STRIPE_TEST_PLUS y STRIPE_TEST_PRO en el servidor, con claves de prueba y precios recurrentes de una cuenta aislada. El cliente no elige importes ni cuotas. Al volver del pago o abrir el panel se consulta la suscripción en Stripe. Esto no sustituye los webhooks ni la conciliación periódica necesarios antes de vender. No se admiten claves de producción. El alojamiento privado no necesita activar estas funciones.

## Verificación

```sh
python3 -m unittest -v
node --check app.js
sh test_docker.sh
```

La prueba de rclone requiere ese ejecutable. El último comando necesita Docker Compose v2, el puerto 8787 libre y crea un proyecto efímero independiente. El protocolo es un subconjunto de WebDAV (Depth 0 y 1, GET y HEAD con rangos, PUT, MKCOL, MOVE y DELETE). Límite de 5000 entradas por carpeta, 100000 nodos por espacio y dos subidas concurrentes. No se ofrece LOCK.

## Acceso desde el navegador del equipo

Con la instancia local en marcha, ejecuta desde esta carpeta:

```sh
python3 sync.py http://127.0.0.1:8787 "$HOME/Nodalia Cloud" --watch
```

El cliente muestra un código de diez caracteres y abre el formulario del servidor elegido. Inicia sesión o crea una cuenta. En «Vincular una aplicación», escribe el código y comprueba la solicitud. Confirma la cuenta también en el equipo antes de iniciar la sincronización. No introduzcas códigos enviados por terceros. Las solicitudes duran cinco minutos y se consumen una sola vez. La vinculación permite trabajar sobre el espacio completo.

Para cada nueva sesión de terminal que use este flujo se genera una clave de dispositivo. El cliente de terminal solo la conserva en memoria. Revoca las sesiones terminadas en la web. El formato anterior con usuario explícito y clave solicitada en el terminal sigue disponible. El Launcher puede guardar el acceso en el llavero del sistema. El código temporal y el secreto de canje no viajan en la URL.

La API de vinculación es propia. El cliente inicia la solicitud en `link/begin` y guarda la parte privada. Solo una sesión autenticada del navegador puede revisar, autorizar o rechazar el código visible. La aplicación comprueba la identidad aprobada en `link/check` y, tras la confirmación local, canjea la solicitud mediante `link/finish`. Los controles del piloto no sustituyen los límites de tráfico por origen del proxy.

## Edición, versiones y papelera

En Letra, Celdas y Lámina elige «Editar en la nube» al abrir un DOCX, XLSX o PPTX de hasta 64 MB. Ctrl+S o ⌘S envía la instantánea a la cuenta seleccionada solo si el servidor sigue ofreciendo la versión abierta. El servidor debe respetar If-Match y devolver un ETag fuerte tanto al leer como al guardar. Si otra persona ha editado el documento, conserva tus cambios con «Guardar una copia» y compara ambas versiones. Espera al aviso de guardado antes de cerrar. «Abrir una copia» conserva el comportamiento local.

El servidor incluye el contenido anterior en la misma transacción de cada reemplazo o borrado. En la web, «Historial de versiones y papelera» permite deshacer el cambio, recuperar una carpeta borrada por WebDAV o eliminar una copia definitivamente. Una restauración crea una etiqueta nueva. Al restaurar una versión se guarda la actual. Para recuperar un elemento borrado debe existir su carpeta superior y la ruta debe estar libre. El historial pertenece a la ruta original incluso después de mover archivos.

La recuperación tiene un presupuesto separado igual a la cuota activa, hasta 20 versiones por ruta, 1000 instantáneas y 100000 entradas por espacio. Se limpia al escribir versiones y consultar la recuperación. Caduca a los 30 días y puede desaparecer antes al alcanzar los límites o bajar de plan. Un archivo mayor que la cuota tras una bajada podría no conservarse al borrarlo. Prevé espacio adicional en el servidor y mantén copias externas del volumen. Para actualizar, detén el servicio, copia el volumen y reconstruye la imagen. Se añaden tablas al iniciar.

## Compartir con otra cuenta del mismo servidor

Desde «Mis archivos» invita a un usuario con permiso de lectura o edición. En «Compartidos» podrá aceptar o rechazar. Al aceptar verá un alias en la raíz WebDAV de su cuenta. Su contenido puede descargarse en los dispositivos que sincronizan esa carpeta. Solo el propietario administra versiones y papelera. Las ediciones consumen la cuota del propietario y requieren la etiqueta exacta. La persona invitada puede salir y el propietario puede retirar el permiso. Borrar o mover el original cancela las invitaciones. Las copias que alguien ya descargó siguen en su equipo.
