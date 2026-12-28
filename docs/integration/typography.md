# Tipografía

La fuente de NDL es **Nodalia Arco**, dibujada por Nodalia y con licencia SIL OFL 1.1: texto, controles, títulos y números. El crate `nodalia-typography` (`packages/typography`) la lleva en cuatro pesos, para que una app no guarde su propia copia. No depende de nada ni dibuja nada: la app construye con esos bytes los datos de fuente de su toolkit, así que sirve con cualquier versión de egui.

```rust
use egui::FontData;

let regular = FontData::from_static(nodalia_typography::ARCO_REGULAR);
let medium = FontData::from_static(nodalia_typography::ARCO_MEDIUM);
```

Hay un archivo por peso (`ARCO_REGULAR`, `ARCO_MEDIUM`, `ARCO_SEMIBOLD` y `ARCO_BOLD`; 400, 500, 600 y 700). La interfaz va en Arco; las celdas, los documentos y las capas de un usuario conservan la fuente que ese contenido pide. Arco cubre latín (con vietnamita), cirílico, griego, hebreo y georgiano moderno. Lo demás sigue cayendo en las fuentes de reserva de cada app, que van detrás.

Las cifras tienen todas el mismo ancho sin pedirlo, así que no bailan al cambiar. No hace falta apretar los títulos con espaciado negativo.

**Inter** y **Sora**, las fuentes de antes, siguen en el crate (`INTER`, `SORA`, variables en `wght`) para las apps que aún no han cambiado. Las licencias viajan con él (`ARCO_LICENCE`, `INTER_LICENCE`, `SORA_LICENCE`) para mostrarlas en la ventana de licencias de la app.

## Instalación en egui

El adaptador de interfaz vive en `packages/typography/arco`. Comparte los TTF del paquete tipográfico y de ingeniería que se validan en este repositorio. La fuente de color sigue en Foundation y Nodalix. Este adaptador evita que un cliente de interfaz tenga que descargar el catálogo multilingüe completo de Foundation. Funciona con la versión de egui de la propia aplicación.

```rust
let mut fonts = egui::FontDefinitions::default();
nodalia_arco::install!(egui, fonts, UI);
ctx.set_fonts(fonts);
```

Usa `TECHNICAL` para ingeniería. Añade antes los tipos de reserva y después las preferencias del usuario. Mantén separados el texto del documento, los iconos y las fórmulas. Distribuye la licencia OFL de las familias en los paquetes de la aplicación.
