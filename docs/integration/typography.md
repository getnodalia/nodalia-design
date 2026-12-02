# Tipografía

NDL usa dos familias, las dos con licencia SIL OFL 1.1: **Inter** para texto y controles y **Sora** para títulos y números grandes. El crate `nodalia-typography` (`packages/typography`) lleva las fuentes variables sin modificar, para que una app no guarde su propia copia. No depende de nada ni dibuja nada: la app construye con esos bytes los datos de fuente de su toolkit, así que sirve con cualquier versión de egui.

```rust
use egui::{epaint::text::VariationCoords, FontData};

let mut medium = FontData::from_static(nodalia_typography::INTER);
medium.tweak.coords = VariationCoords::new([(*b"wght", nodalia_typography::weight::MEDIUM)]);
```

Una instancia por peso es una copia de la fuente variable con el eje `wght` fijado (400, 500, 600 y 700; `weight::REGULAR`, `MEDIUM`, `SEMIBOLD` y `BOLD`). La interfaz va en Inter; las celdas, los documentos y las capas de un usuario conservan la fuente que ese contenido pide. Lo que Inter no tiene (otras escrituras, símbolos) sigue cayendo en las fuentes de reserva de cada app.

Las licencias viajan con el crate (`INTER_LICENCE`, `SORA_LICENCE`) para mostrarlas en la ventana de licencias de la app. Los nombres reservados de las fuentes obligan a usar los archivos tal cual.
