# Transición de las apps a Foundation 1.0

Los módulos antiguos de interfaz e importación piden paquetes 0.1 por ruta dentro de
una revisión de Foundation. Cambiar solo el manifiesto de la aplicación deja dos motores
y tipos incompatibles en la misma compilación. Estos cuatro paquetes temporales conservan
la versión solicitada y reexportan la API de la implementación 1.0 sin copiar el código.
Cargo exige un origen distinto para el reemplazo. Por eso se alojan junto a los adaptadores
de las apps y quedan separados de los paquetes de diseño.

## Uso en una aplicación existente

1. Fija las dependencias directas a la misma revisión de Foundation 1.0 que usa el adaptador.
2. En la raíz del workspace, añade únicamente los reemplazos que sigan necesitando los
   módulos transitivos. Sustituye el marcador por el SHA completo de la revisión de Design.
3. Revisa el cambio de `Cargo.lock` y comprueba con `cargo tree --locked -i nodalia-xml@0.1.0`
   quién sigue dependiendo de la API anterior. La única dependencia del adaptador debe ser
   el paquete 1.0 correspondiente. Comprueba también las pruebas de importación de la app.

```toml
[patch."https://github.com/getnodalia/foundation"]
nodalia-xml = { git = "https://github.com/getnodalia/nodalia-design", rev = "<SHA>", version = "=0.1.0" }
```

En aplicaciones nuevas usa los paquetes 1.0 directamente. Retira cada reemplazo en cuanto
su último consumidor se actualice. Los catálogos y los archivos de fuentes siguen siendo
entradas de compilación independientes. Conserva sus revisiones y atribuciones.

## Pruebas

Desde este directorio ejecuta `cargo test --workspace` y `cargo test --workspace --all-features`.
Las pruebas comprueban la identidad de tipos y el comportamiento al cruzar el límite de versión.
