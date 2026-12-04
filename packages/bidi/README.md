# nodalia-bidi

Texto de interfaz de derecha a izquierda (árabe, hebreo) para las apps egui de Nodalia.

egui da forma a cada tramo de una fuente con harfrust, que dibuja bien las letras de un tramo árabe o hebreo, pero no tiene maquetación bidireccional: las palabras, espacios, números y signos de una línea se colocan de izquierda a derecha en el orden en que están guardados. Una frase en hebreo saldría con las palabras al revés y la puntuación en el lado equivocado. Este crate aplica el algoritmo bidireccional de Unicode (UAX #9, vía `unicode-bidi`) y devuelve el texto en el orden que egui necesita.

Es un crate suelto, como `nodalia-typography`: sin toolkit, sin entrada/salida y sin `unsafe`, así que sirve con cualquier versión de egui y compila también para el navegador (`wasm32-unknown-unknown`). Las apps lo toman como dependencia git, fijada por `rev`.

## API

```rust
use nodalia_bidi::{has_rtl, screen_order, visual, visual_template};

has_rtl("שלום");                         // true
visual("שמור בשם");                      // "בשם שמור": el orden que dibuja egui
visual("Extrude");                       // Cow::Borrowed, sin cambios
screen_order("שמור בשם");                // "םשב רומש": lo que se ve en pantalla, de izquierda a derecha
visual_template("{count} נבחרו");        // "נבחרו {count}": el `{marcador}` queda entero
```

- `has_rtl(&str) -> bool`: si el texto tiene algún carácter de una escritura de derecha a izquierda.
- `visual(&str) -> Cow<str>`: el texto en el orden que egui dibuja bien. Sin caracteres RTL se devuelve tal cual (`Cow::Borrowed`).
- `screen_order(&str) -> String`: el texto como aparece en pantalla, leído de izquierda a derecha. Sirve para comprobar y depurar.
- `visual_template(&str) -> Cow<str>`: un mensaje de catálogo en orden visual con cada `{marcador}` entero donde está, para que el valor que se sustituya después (un número, un nombre de archivo) caiga en su sitio y conserve su propio orden. Las apps lo llaman al cargar el catálogo.

Cada línea es un párrafo y toma su dirección de su primer carácter fuerte. La maquetación sigue siendo de izquierda a derecha, y el texto que egui parte en varias líneas conserva el orden de la cadena entera: los mensajes largos en RTL se guardan en una línea o se parten con `\n`.

## Origen

Viene de `ui-text` de Torno y pasa a ser compartido. Los tests cubren hebreo y árabe con números, unidades, signos, corchetes y `{marcadores}`, y que el texto de izquierda a derecha vuelve sin cambios.

## Comprobación

```bash
cd packages/bidi/crate
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo check --target wasm32-unknown-unknown
```
