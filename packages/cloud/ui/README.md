# Panel nativo de Nodalia Cloud

Biblioteca de interfaz para la rama de escritorio que usa egui 0.37. Las aplicaciones consumidoras fijan la revisión de `nodalia-design` y la compilación concreta de NodUI en su Cargo.lock. El Launcher lo muestra en Cuentas. Las aplicaciones lo incluyen en Preferencias y pueden abrir el selector desde Archivo. La configuración de cuenta aparece plegada al inicio.

```rust,ignore
#[cfg(not(target_arch = "wasm32"))]
nodalia_cloud_ui::preferences(ui, "letra", "es");
```

El primer argumento es el Ui de la aplicación. El segundo identifica la aplicación en el servidor y en las preferencias y debe ser una constante de la aplicación. El tercero es el idioma de la interfaz. El componente usa los controles nativos, las traducciones compartidas de Nodalia Launcher y los colores del tema activo. Mostrar el panel no abre el navegador ni inicia una solicitud de red. Con una cuenta WebDAV, «Mis archivos» abre el selector nativo. Una descarga solicita el destino al usuario y nunca sobrescribe otro archivo.

La dirección del servidor es editable. El enlace de registro, la autorización y la conexión WebDAV utilizan el mismo origen. Una instalación privada no necesita contactar con el dominio de Nodalia. Las credenciales se escriben solo en el llavero. La selección de cuenta se guarda en la configuración de cada aplicación. Con «Sin conexión» se desactiva el uso de la nube en esa aplicación. Los archivos ya abiertos y las carpetas del usuario permanecen en su sitio. Los archivos locales se siguen guardando como antes.

## Documentos vinculados

Usa `copies::open_document` para ofrecer tanto una copia independiente como edición directa. Vincula el valor `Remote` solo después de abrir correctamente un documento nuevo sin ruta local. Conserva un `copies::Saves` por sesión y usa el identificador estable del documento. Descarta los vínculos cuando se cierre el documento o adquiera una ruta local.

Para guardar, usa `is_bound` en la función de guardado de la aplicación o `shortcut` en la ventana activa. Pasa los bytes y la revisión actual a `save`. Consulta `poll` en la interfaz y marca el documento como guardado solo si el identificador y la revisión coinciden. El servidor debe emitir etiquetas fuertes y respetar If-Match. Si falla la comprobación, ofrece guardar una copia con otro nombre.

Para importación y exportación independientes usa `open_copy` y `save_copy`. Las transferencias están limitadas a 64 MB. Para archivos mayores puedes usar una carpeta montada en Nodalix o el cliente de carpeta del servidor.

## Pruebas visuales

La función opcional `visual-fixtures` se usa desde las pruebas de las aplicaciones. Llama a
`copies::fixture::install(&ctx, "letra", "docx")` antes de abrir Archivo → Abrir. Solo afecta a
ese contexto y a esa combinación de aplicación y extensión. Para el Launcher usa
`"launcher", ""` y abre Cuentas. La lista se construye en memoria. El diálogo usa el modo de
apertura de la propia aplicación, sin acceder a credenciales ni transferir documentos. Comprueba
`copies::fixture::rendered` antes de guardar la ventana. Usa un perfil de pruebas vacío, ya que el
resto de la aplicación puede cargar preferencias y archivos recientes.

## Microsoft 365 en Office

El [cliente de Microsoft](../microsoft/README.md) permite abrir copias independientes desde `open_document`. Celdas usa `copies::excel::open` para recibir el XLSX completo junto a una sesión opcional de Excel. El editor distingue una copia, un destino WebDAV y una sesión de Microsoft. `open_document_with_label` permite pasar la etiqueta del catálogo de idiomas del editor. El registro público viene configurado. Si Microsoft exige aprobación, el usuario puede cancelar la espera y elegir otra cuenta con acceso al documento.
