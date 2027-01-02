# Microsoft 365 en Nodalia Office

El piloto de Letra, Celdas y Lámina usa el registro público de Nodalia Office. Abre Archivo → Abrir → Microsoft 365 e inicia sesión en el navegador. No hay que pegar un identificador. El diálogo no crea una cuenta de Nodalia ni envía documentos a sus servidores. La edición compartida requiere una cuenta autorizada y un XLSX en OneDrive de trabajo o estudios o en SharePoint. OneDrive personal permite abrir una copia.

## Consentimiento y cuentas

El identificador público de cliente es `b9c50883-0237-4c59-a181-6f472e90824e`. Microsoft ha comprobado el [dominio del editor](https://getnodalia.com/.well-known/microsoft-identity-association.json). La [verificación de la organización editora](https://learn.microsoft.com/entra/identity-platform/publisher-verification-overview) y la autorización del centro son pasos independientes. El permiso delegado `Files.ReadWrite` abarca los archivos del usuario y permite leer, crear, editar y borrar. Es el permiso mínimo para [resolver enlaces de uso compartido](https://learn.microsoft.com/graph/api/shares-get). No se añade acceso al correo ni se solicita `offline_access`.

Si Microsoft pide aprobación, vuelve a la aplicación sin dar consentimiento. Cuando el navegador no vuelve al programa, pulsa «Microsoft me pide aprobación de un administrador» para detener la espera. Puedes elegir otra cuenta que ya tenga acceso. Esta opción no envía solicitudes a la organización ni vuelve a intentar el acceso automáticamente. Cambiar de cuenta no transfiere permisos entre directorios.

## Registro propio opcional

El administrador que vaya a registrar el cliente elige el directorio de pruebas. Para hacerlo desde el portal de Microsoft Entra, crea una aplicación llamada Nodalia Office para cuentas educativas, profesionales y personales. En Autenticación elige aplicaciones móviles y de escritorio y registra `http://localhost`. Configura Microsoft Graph con el permiso delegado `Files.ReadWrite`. No se necesita un secreto. Quita los permisos que no se usen. El servidor de Nodalia Cloud usa otro tipo de redirección y no comparte este registro.

Si se prefiere la CLI de Azure, el siguiente comando **crea un registro** en el directorio seleccionado. Es una alternativa al portal y no forma parte del arranque. Comprueba primero el directorio y las normas de la organización. Desde este directorio, con la cuenta administrativa ya autenticada, el comando de referencia es

```sh
az ad app create --display-name "Nodalia Office" \
  --sign-in-audience AzureADandPersonalMicrosoftAccount \
  --public-client-redirect-uris http://localhost \
  --required-resource-accesses @entra-permissions.json \
  --query appId -o tsv
```

Para usar otro registro autorizado, configura `NODALIA_MICROSOFT_CLIENT_ID` en la compilación o en el entorno de ejecución con el identificador de cliente. La variable de ejecución prevalece. Si la variable está definida pero vacía o con formato incorrecto, se oculta la opción de Microsoft. No pongas un token, contraseña o secreto en ella.

La aplicación usa autorización interactiva con PKCE S256 y el navegador del sistema. El receptor escucha exclusivamente en la interfaz local durante un máximo previsto de cuatro minutos y valida el puerto y el estado. No solicita correo ni acceso permanente. La autorización se conserva en memoria durante el diálogo y, para un libro vinculado, mientras dure la sesión en memoria. Cerrar el diálogo no revoca el consentimiento de la cuenta en Microsoft.

[Registro de aplicaciones](https://learn.microsoft.com/cli/azure/ad/app) · [Redirección local](https://learn.microsoft.com/entra/identity-platform/reply-url) · [Permisos](https://learn.microsoft.com/graph/permissions-reference#filesreadwrite) · [Acceso mediante enlaces](https://learn.microsoft.com/graph/api/shares-get)

## Comprobar el registro antes de distribuir

Desde la raíz del repositorio y con `NODALIA_MICROSOFT_CLIENT_ID` definido, un administrador con sesión de Azure CLI puede comprobar la configuración. Esta consulta lee únicamente los datos necesarios para la comprobación. El verificador funciona sin red y recibe JSON por la entrada estándar.

```sh
az ad app show --id "$NODALIA_MICROSOFT_CLIENT_ID" \
  --query '{appId:appId,signInAudience:signInAudience,publicClient:publicClient,requiredResourceAccess:requiredResourceAccess}' \
  --output json |
  cargo run --quiet --manifest-path packages/cloud/microsoft/Cargo.toml --example check_registration
```

El comando termina con error si el identificador, los tipos de cuenta, las redirecciones de escritorio o los permisos declarados difieren de los previstos para el piloto. No modifica el registro ni comprueba el consentimiento efectivo, las políticas del centro o el acceso a un archivo. No le pases credenciales. Para repetirlo sin conexión cuando estén disponibles las dependencias, guarda solo la salida de la consulta y pásala al verificador con `cargo run --offline`.

## Abrir un enlace

1. Desde Archivo → Abrir, elige Microsoft 365. Inicia sesión con la cuenta que recibió el enlace. El permiso de archivos abarca más que un documento. La organización puede impedirlo. No se amplían los permisos automáticamente.
2. Pega el enlace de uso compartido del documento. Los enlaces a chats, los adjuntos independientes y las carpetas no son documentos compartidos. Se consulta Graph en la nube pública y se conserva la identidad de la unidad de origen. Se rechazan archivos incompatibles o mayores de 64 MiB.
3. «Abrir una copia» importa los bytes con el lector propio. No se enlaza Guardar al original ni se crea otro archivo en la carpeta compartida. Si el original cambia mientras se descarga, vuelve a comprobar el enlace.
4. En la versión de Celdas con integración nativa, elige «Editar en Celdas con autoguardado» para un XLSX de prueba en OneDrive institucional o SharePoint. Se abre el libro completo con el lector habitual. Los datos se envían a la sesión original por celda. No se vuelve a subir el archivo completo.
5. Edita un número, un texto sencillo o un booleano y confirma la entrada. El cliente compara cada valor anterior con el de la sesión y comprueba la lectura posterior. La zona de 20 columnas y 40 filas próxima a la selección se actualiza al estar en reposo. Esta consulta solo actualiza valores sencillos. Vuelve a abrir el libro para ver fórmulas, estilos o cambios de estructura de otros autores.
6. Si una operación no se confirma, guarda una copia local antes de cerrar y comprueba los datos del original. Una operación de varias celdas puede haberse completado parcialmente. No se reintenta automáticamente una escritura dudosa. No cierres el documento con cambios pendientes.

## Límites del piloto

Microsoft Graph no ofrece aquí una condición atómica de escritura por celda. Otro editor puede modificarla entre la lectura previa y la publicación. Insertar, ordenar o borrar filas también puede cambiar el significado de una dirección. Ensaya con archivos desechables antes de usar datos reales. Excel puede normalizar textos, números y fechas. La relectura detecta diferencias, pero no revierte cambios ya aceptados por el servicio.

Los controles de acceso los aplica Microsoft. Un enlace de lectura puede permitir abrir la sesión pero rechazar la escritura. Los vínculos externos entre organizaciones y ciertas políticas pueden requerir consentimiento adicional. Este cliente no amplía permisos, ignora los mensajes de error que podrían incluir datos privados y no registra enlaces, tokens ni contenido. No hay cursores remotos ni coautoría nativa de Word o PowerPoint.

## Comprobaciones

```sh
cargo test --manifest-path packages/cloud/microsoft/Cargo.toml --all-targets
cargo clippy --manifest-path packages/cloud/microsoft/Cargo.toml --all-targets -- -D warnings
```

Las pruebas usan respuestas sintéticas. Dos clientes independientes comparten un libro simulado para comprobar cambios en celdas distintas, ediciones desactualizadas, permisos revocados y la pérdida de confirmación tras un envío. Para validar el despliegue, utilizar dos cuentas de ensayo y un XLSX nuevo en una biblioteca compartida. Comparar escritorio y web. Abrir además un DOCX y un PPTX y verificar que Guardar no sustituye al original.

| Comprobación | Resultado esperado |
| --- | --- |
| Dos cuentas editan celdas distintas | Se conservan ambos valores tras cerrar y volver a abrir. Verificar autoría e historial. |
| Se modifica la misma celda antes de publicar | Se impide la escritura si la lectura detecta el cambio. El texto sigue disponible. |
| Se sustituye un número por una fórmula con igual resultado | Se rechaza la edición pendiente. |
| Solo lectura, permiso revocado o bloqueo | No se anuncia un guardado. No se crea una copia junto al original. |
| Se interrumpe la red tras enviar una escritura | No hay un segundo envío automático. Comprobar manualmente el valor en Excel. |
| Se cambia de cuenta | El enlace y las hojas previas no se reutilizan. |
| Sin variable de entorno | El botón inicia el acceso con el registro de Nodalia Office. |
| Variable vacía o incorrecta | El trabajo local y WebDAV siguen disponibles. Microsoft queda desactivado. |
| Se exige autorización o se rechaza el acceso | El diálogo permite elegir otra cuenta. No se abre ningún archivo ni se reintenta automáticamente. |
