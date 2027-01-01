# Microsoft 365 en Nodalia Office

Piloto de escritorio activado por configuración para Letra, Celdas y Lámina. Celdas permite introducir el identificador público en el propio diálogo. Las demás aplicaciones requieren configuración previa. No se crean cuentas ni se modifica el servidor de Nodalia Cloud. No se ha hecho una prueba de extremo a extremo con un inquilino de Microsoft.

## Registro de aplicación

El administrador que vaya a registrar el cliente elige el directorio de pruebas. Para hacerlo desde el portal de Microsoft Entra, crea una aplicación llamada Nodalia Office para cuentas educativas, profesionales y personales. En Autenticación elige aplicaciones móviles y de escritorio y registra `http://localhost`. Configura Microsoft Graph con el permiso delegado `Files.ReadWrite`. No se necesita un secreto. Quita los permisos que no se usen. El servidor de Nodalia Cloud usa otro tipo de redirección y no comparte este registro.

Si se prefiere la CLI de Azure, el siguiente comando **crea un registro** en el directorio seleccionado. Es una alternativa al portal y no forma parte del arranque. Comprueba primero el directorio y las normas de la organización. Desde este directorio, con la cuenta administrativa ya autenticada, el comando de referencia es

```sh
az ad app create --display-name "Nodalia Office" \
  --sign-in-audience AzureADandPersonalMicrosoftAccount \
  --public-client-redirect-uris http://localhost \
  --required-resource-accesses @entra-permissions.json \
  --query appId -o tsv
```

Define `NODALIA_MICROSOFT_CLIENT_ID` en la compilación o en el entorno de ejecución con el identificador público de aplicación. La variable de ejecución prevalece. En Celdas también se puede pegar el identificador en Archivo → Abrir → Microsoft 365 sin recompilar la aplicación. No pongas un token, contraseña o secreto en ella. Para distribuir la aplicación conviene verificar el editor y revisar el consentimiento de cada organización.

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
| Sin identificador público | El trabajo local y WebDAV conservan su funcionamiento. |
