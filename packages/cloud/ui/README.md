# Panel nativo de Nodalia Cloud

Biblioteca de interfaz para la rama de escritorio que usa egui 0.37. Las aplicaciones consumidoras fijan la revisión de `nodalia-design` y la compilación concreta de NodUI en su Cargo.lock. Se usa solo en la sección General de Preferencias. El control está plegado al inicio.

```rust,ignore
#[cfg(not(target_arch = "wasm32"))]
nodalia_cloud_ui::preferences(ui, "letra", "es");
```

El primer argumento es el Ui de la aplicación. El segundo identifica la aplicación en el servidor y en las preferencias y debe ser una constante de la aplicación. El tercero es el idioma de la interfaz. El componente usa los controles nativos, las traducciones compartidas de Nodalia Launcher y los colores del tema activo. No hay peticiones de red antes de pulsar «Iniciar sesión».

La dirección del servidor es editable. El enlace de registro, la autorización y la conexión WebDAV utilizan el mismo origen. Una instalación privada no necesita contactar con el dominio de Nodalia. Las credenciales se escriben solo en el llavero. La selección de cuenta se guarda en la configuración de cada aplicación. Con «Sin conexión» se desactiva el uso de la nube en esa aplicación. Los archivos ya abiertos y las carpetas del usuario permanecen en su sitio. Los botones de abrir y guardar de cada editor conservan su comportamiento. Para sincronizar archivos utiliza una carpeta montada en Nodalix o el cliente de carpeta del servidor.
