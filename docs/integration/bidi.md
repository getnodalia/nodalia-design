# Texto de derecha a izquierda

egui da forma a los tramos con harfrust pero no tiene maquetación bidireccional, así que el árabe y el hebreo salen con las palabras en orden inverso y la puntuación al otro lado. El crate `nodalia-bidi` (`packages/bidi`) aplica UAX #9 y devuelve el texto en el orden que egui dibuja bien. No depende de ningún toolkit, no hace entrada/salida y compila para wasm.

```rust
// Al cargar el catálogo: el `{marcador}` queda entero y se sustituye después.
let message = nodalia_bidi::visual_template(raw_message);
// Con texto ya compuesto, justo antes de dibujarlo:
let shown = nodalia_bidi::visual(&text);
```

Sin caracteres RTL, `visual` y `visual_template` devuelven el texto sin tocar (`Cow::Borrowed`), así que no cuestan nada en inglés o español. La referencia de la API y sus límites (un párrafo por línea, la maquetación sigue de izquierda a derecha) están en `packages/bidi/README.md`.

`nodalia-theme` no llama a este crate: dibuja etiquetas ya traducidas que la app le da, y la app decide cuándo ponerlas en orden visual.
