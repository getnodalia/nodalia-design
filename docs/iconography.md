# Iconografía

**Estado: 702 iconos funcionales incluidos en `@nodalia/icons`.** Son dibujos originales de este proyecto (MIT). No se incluyen fuentes ni imágenes de terceros.

## El conjunto

`@nodalia/icons` está pensado para que cualquier app de Nodalia encuentre lo que necesita sin dibujar iconos propios:

| Grupo | Para qué |
| --- | --- |
| `general` | Navegación, estados, archivos, ajustes, cuenta, sistema |
| `edit`, `files`, `run`, `view` | Acciones comunes de edición, archivo, ejecución y vista |
| `text` | Formato de texto, párrafo, tablas, comentarios (Letra, Pliego) |
| `data` | Hojas de cálculo y datos (Celdas) |
| `slides` | Presentaciones (Lámina) |
| `design` | Dibujo vectorial e imagen: pluma, nodos, formas, Buscatrazos, degradados, trazos, licuar, alinear y distribuir, transformar (Pluma, Lienzo) |
| `photo` | Revelado: exposición, contraste, temperatura (Luz) |
| `media` | Reproducción, audio, vídeo, línea de tiempo y edición de vídeo: marcar entrada y salida, insertar y sobrescribir, rizo, rodillo, desplazar, deslizar, anidar (Vinilo, Toma, Pulso) |
| `mail` | Correo (Buzón) |
| `sketch`, `model` | Croquis y modelado 3D (Forja, Torno, Vortia) |
| `simulation`, `results` | Simulación y resultados (Vortia) |
| `document` | PDF y maquetación (Papel, Pliego) |

Los 55 primeros se han usado en Vortia 0.5.0, y los de dibujo vectorial (herramientas, Buscatrazos, degradados, extremos y uniones de trazo, alinear y distribuir) en Pluma. Los demás están dibujados con las mismas normas y revisados en hoja, pero **ninguna app los ha usado todavía**. Un icono que falte se añade aquí, no en la app.

| Salida | Para qué |
| --- | --- |
| `dist/svg/<nombre>.svg` | En `currentColor`: web y todo lo que herede el color del texto |
| `dist/mono/<nombre>.svg` | En negro: toolkits que tiñen por opacidad (motores de iconos de Qt, texturas en egui) |
| `dist/sprite.svg` | Todos como `<symbol id="ndl-<nombre>">` para `<use href>` |
| `dist/icons.json` | Nombres y grupos |
| `dist/preview.html` | Página con todos los iconos por grupo, en claro y oscuro |

Para añadir o cambiar un icono se edita `packages/icons/src/icons.mjs` y se regenera; un SVG generado no se retoca.

## Cuatro categorías que no se mezclan

| Categoría | Qué es | Quién la define |
| --- | --- | --- |
| Iconos funcionales (simbólicos) | acciones y estados dentro de la interfaz (guardar, deshacer, capa visible…) | NDL y el sistema |
| Iconos de aplicación | identidad de cada app en el lanzador y el dock | cada app, con la marca Nodalia |
| Iconos de tipo de archivo | formatos propios (`.forja`, etc.) | cada app |
| Cursores | puntero del sistema y de herramientas | el tema de cursores del sistema; las apps solo definen cursores de herramienta propios |

## GTK: el tema de iconos Nodalia

Una app de Nodalia se reconoce también por sus iconos, así que en GTK los iconos funcionales son los de NDL, no los del sistema. `nodalia-gtk` instala al iniciarse un tema de iconos llamado **Nodalia** y lo hace el de la app:

- Cada icono de `@nodalia/icons` está como `ndl-<nombre>-symbolic`.
- Los nombres estándar que piden las apps y el propio GTK (`window-close-symbolic`, `pan-down-symbolic`, `media-playback-start-symbolic`…) responden con el dibujo de NDL. La tabla está en [`packages/gtk/icon-aliases.json`](../packages/gtk/icon-aliases.json).
- Un nombre que NDL no dibuja cae al tema que tenía el sistema, luego a Adwaita y a hicolor (`Inherits`).

Por eso una app GTK sigue pidiendo nombres estándar: no hay que tocar cada llamada para que sus iconos sean los de NDL. Para un icono de NDL sin nombre estándar se pide `ndl-<nombre>-symbolic`.

En GTK los iconos van en el estilo **bold** de NDL: trazo de 2,25 y, en los iconos que lo indican con `fill` en `icons.mjs`, formas sólidas trazadas con el mismo color para que conserven las esquinas redondas (reproducir, pausa, estrella, nota musical, disco, persona, altavoz…). Es lo que da a las apps de Nodalia su carácter; el estilo regular (1,75, solo contornos) queda para documentos y herramientas densas. `@nodalia/icons/bold` produce el cuerpo bold de cada icono.

Los SVG para GTK se generan desde `icons.mjs` con las clases de recoloreado de GTK (`foreground-stroke`, `foreground-fill`, `transparent-fill`), de modo que el trazo toma el color del texto. El tema se escribe en la caché del usuario, porque GTK solo lee temas de iconos desde directorios.

Los iconos de aplicación y los cursores siguen siendo del sistema: Nodalix OS conserva su tema de iconos de aplicación y su tema de cursores.

## Iconos de suite

Además de los funcionales, Nodalia tiene un juego propio de iconos sólidos para las herramientas de cada suite (Creator, Office, Engineering y Enterprise) y para el sistema. Vive en `packages/icons/suite` y sale todo de una misma gramática, la de la marca de Nodalia:

- **Cuerpo**: piezas sólidas sobre una retícula de 24, con 2 de margen. Nada de contornos finos.
- **Junta**: donde dos piezas se cruzan queda siempre el mismo hueco, 1,5. Es lo que hace que dos iconos cualesquiera se reconozcan como de la misma familia.
- **Nodo**: una sola pieza lleva el color. Dice qué hace la herramienta o dónde ocurre: la punta que pinta, el punto que se añade, la hoja que se pega.

Cada icono se dibuja una vez y tiene dos acabados. El acabado lo decide la suite, no el icono:

| Acabado | Cómo se colorea | Quién lo usa |
| --- | --- | --- |
| **Color** | Cada pieza en el color de lo que es | Office y Engineering, donde muchas herramientas juntas se encuentran antes por color |
| **Nodo** | Todo en tinta y el nodo en el acento de la app | Creator, Enterprise y el sistema, donde el protagonista es el contenido |

Normas para dibujar uno nuevo:

- Se añade en el archivo de la suite para la que nace, dentro de `packages/icons/suite` (`office.mjs`, `creator.mjs`; el sonido en `audio.mjs`, que es parte de Creator; los módulos en `modules.mjs`, que es parte de Engineering); cualquier otra app puede usarlo después. Los ayudantes y las opciones de cada pieza están en `kit.mjs`.
- Si el juego funcional ya dibuja esa acción, el icono de suite lleva el mismo nombre. Así una app pasa de uno a otro sin tabla de equivalencias.
- Tiene que haber un nodo y solo uno por idea. Si hacen falta dos colores para entenderlo en Nodo, el dibujo sobra de detalle.
- Se mira a 20 px antes de darlo por bueno, en claro y en oscuro.
- Los colores salen de `TINTS`; un dibujo nunca lleva un color escrito. `accent` es el de la app.
- Son dibujos originales. No se calca ni se redibuja el icono de otro programa.

### Iconos de módulo

Los selectores de módulo de las apps de ingeniería (Diseño, Render, Fabricación… en Torno; Dibujo, Civil… en Forja) usan los dibujos `module-*` de `modules.mjs`, que se ven a 40 pt o más. Son la pieza sola: ni placa, ni marco, ni un cuadrado con un dibujo dentro. Una de las piezas lleva el acento de la app. Se pintan con `icons::suite::paint_color_drawing`.

La generación corta las juntas y los agujeros de cada pieza y deja solo polígonos rellenos, sin máscaras ni trazos, para que se vean igual en cualquier sistema de dibujo. `npm run build` escribe:

| Salida | Para qué |
| --- | --- |
| `dist/suite/<nombre>.svg` y `dist/suite/dark/<nombre>.svg` | En el acabado de su suite, para interfaz clara y oscura |
| `dist/suite/mono/<nombre>.svg` | En `currentColor`: un solo color, para GTK, botones rellenos o estados desactivados |
| `dist/suite/index.json` | Nombres, suites y acabado de cada una |

En egui, `nodalia_theme::icons::suite::paint` los dibuja ajustando los bordes rectos a los píxeles de la pantalla. En las apps de Office basta con `icons::office::paint_office`: usa el dibujo de suite en color cuando existe, y en una sola tinta si la herramienta está desactivada o va sobre un botón relleno. En las apps de Creator y Enterprise, y en el sistema, el equivalente es `icons::suite::paint_tool`: tinta y la pieza de color en el acento de la app. Si el dibujo no tiene glifo en el conjunto funcional (herramientas que solo tiene una app), se pinta con `icons::suite::paint_drawing`. Los glifos de formato (negrita, alineación, listas, flechas) se quedan en tinta. Los iconos de aplicación (los retratos) no cambian: esto son herramientas y acciones.

## Iconos del escritorio

`packages/icons/desktop` dibuja con las mismas piezas los iconos que pide un escritorio Linux por su nombre freedesktop, y los usa Nodalix OS a través de [nodalix-icon-theme](https://github.com/getnodalia/nodalix-icon-theme):

| Archivo | Qué dibuja | Dónde se escribe |
| --- | --- | --- |
| `build.mjs` | Los simbólicos, a 16 px y en una tinta que el escritorio recolorea; los que apuntan a un lado llevan su pareja `-rtl` | `dist/desktop/symbolic` |
| `color.mjs` | Carpetas, tipos de archivo, dispositivos y estados, en color | `dist/desktop/scalable` |
| `apps.mjs` | Las aplicaciones del sistema que no tienen retrato | `dist/desktop/apps` |

`npm run desktop -w @nodalia/icons` los escribe todos. `names.mjs` reparte los nombres freedesktop entre los dibujos. Si una idea ya existe en el juego de suite se reutiliza con `suite('nombre')`; solo se dibuja aparte lo que es propio de un escritorio (batería, red, volumen).

## Iconos de CAD de dibujo 2D

Los iconos planos del grupo `cad` (más `line`, `circle`, `rectangle`, `fillet` y `dimension` del grupo `sketch`) hablan el mismo lenguaje en Forja, Torno y Vortia, de modo que un concepto es el mismo dibujo en las tres:

- **Acento** = lo que la herramienta crea o cambia (la línea, el arco, el contorno nuevo, las flechas de una cota). **Tinta** = lo que ya existe y los puntos que la persona elige.
- **Agarres**: los puntos que se pulsan al dibujar (extremos de una línea, centro de un círculo, esquinas de un rectángulo, puntos de ajuste de una spline) son círculos llenos de tinta, entre 1,6 y 1,9 de radio.
- **Trazos discontinuos** solo para geometría que no es real: el radio de un círculo, el eje de una elipse, la esquina original antes de empalmar o achaflanar.
- **Relleno suave** (`fill-opacity` 0,18) para una cara: región, contorno cerrado, borrado, anillo.
- Un icono por acción, no por objeto: `trim` es una línea que acaba en el filo, no unas tijeras; `array-polar` es el círculo discontinuo con los elementos repetidos.
- Planos a cualquier tamaño: sin volumen, sin degradados, sin brillos. Los volumétricos son solo para los sólidos en 3D.

Los nombres que otras apps ya usan con otro dibujo (`text`, `gradient`, `polygon`, `pattern`, `chamfer`) tienen su variante de CAD con prefijo `cad-` para no cambiarlos allí.

## Iconos de dibujo en color

Los editores CAD de Forja y Vortia usan para sus herramientas 2D un juego propio, más detallado, en el que el color dice qué hace cada parte. Vive en `packages/icons/drafting` y es de las dos apps: si una herramienta nueva necesita icono, se dibuja aquí. Los iconos planos de la sección anterior siguen valiendo para la interfaz, la barra de estado y las apps que no son un editor CAD.

- **Acento de la app** (`made`) = lo que la herramienta crea o cambia. **Gris** (`old`) = lo que ya estaba en el dibujo. **Azul** (`pick`) = los puntos que elige la persona y los movimientos. **Verde** (`snap`) = un punto que encuentra el dibujo, como un centro o una tangencia. **Rojo discontinuo** (`gone`) = lo que desaparece. Un dibujo se escribe con esos nombres, nunca con un color.
- Cada app los ve en sus colores: `drafting::Roles::new` recibe el acento y la superficie. Si el acento ya es azul, como el de Vortia, lo que elige la persona pasa a naranja para que las dos cosas no se confundan.
- Cada icono tiene dos dibujos sobre una caja de 32: el completo y uno más simple, con trazo más grueso, por debajo de 26 pt.
- Planos: relleno de un solo tono, sin degradados ni brillos. El volumen sigue siendo solo para los sólidos en 3D.
- Las apps que calculan usan el mismo lenguaje: `flow-*` para Vortia (contornos, líneas de corriente, malla, condiciones, residuos), `math-*` para Ábaco (con `signal-*` para lo que hace cada bloque de un diagrama, sin caja alrededor, en `blocks.mjs`) y `circuit-*` para Circuito, en `packages/icons/drafting/engineering.mjs`. Los símbolos de los componentes electrónicos (resistencia, condensador...) no son de este juego: Circuito usa los del sistema.
- El boceto de Torno también es dibujo 2D y usa este mismo juego, con las herramientas y restricciones que solo tiene un boceto paramétrico en `packages/icons/drafting/sketch.mjs`. El volumen queda para las herramientas 3D: una herramienta de boceto nunca es una lámina en perspectiva con un dibujo encima.
- Para egui, `nodalia_theme::icons::drafting` los dibuja desde datos generados (`packages/egui/scripts/build.mjs`) y ajusta trazos y bordes rectos a los píxeles de la pantalla. `engineering::Look::with_drafting` los activa en la cinta y sus menús, a 30 pt en las herramientas grandes y 20 pt en las pequeñas; `engineering::paint_drafting` pinta uno suelto. `npm run build` escribe los SVG en `dist/drafting/` y `dist/drafting/dark/`.

## Iconos volumétricos de CAD

Las apps de ingeniería (Torno, Vortia, Forja) comparten además un juego de iconos en volumen para las operaciones de modelado: extruir, revolucionar, chapa, ensamblajes, superficies, croquis, render... Viven en `packages/icons/volumetric` y son de todas: si una app necesita uno nuevo, se dibuja aquí y lo reciben las demás. Para egui, `nodalia_theme::icons::volumetric` los dibuja desde datos generados (`packages/egui/scripts/build.mjs`; la prueba de `@nodalia/egui` falla si no están al día), y `engineering::ribbon_tool_3d` / `engineering::paint_volumetric` los pintan con los colores del `Look` (la rampa de acento sale del acento de la app, y el modo claro u oscuro de la superficie). Los grupos `drafting` (dibujo 2D: polilínea, sombreado, acotación, directrices, bloques, capas) y `simulation` (CFD: caso, malla, condiciones, fluido, turbulencia, viscosidad, esquemas, sondas, resultados, residuos) completan el juego para Forja y Vortia.

- Se dibujan en código sobre una escena isométrica (`scene.mjs`): sólidos con cara superior clara, izquierda media y derecha oscura, contorno de tinta, y el acento para la geometría que crea la operación. `icons/<grupo>.mjs` tiene un dibujo por icono.
- Usan solo colores de rol (`ROLES`: `ink`, `line`, `face-1..3`, `accent-1..3`, `guide`, `paper`), así que cada app los recolorea con su paleta. `line` es el trazo que va sobre el fondo de la interfaz y no sobre una cara; en tema oscuro se vuelve claro.
- `npm run build` los escribe en `dist/cad3d/` (claro), `dist/cad3d/dark/` (oscuro), `index.json` y una vista previa. Los trazados son absolutos (`M L C Q A Z`) sobre una caja de 64 px.

## Iconos de aplicación

Cada app Nodalia lleva como icono el retrato de una figura histórica ligada a lo que hace la app: la figura recortada en blanco y negro, cabeza y hombros, con el busto llegando al borde inferior y sin cortes a los lados, sobre un campo a sangre del color de la app (un degradado suave de dos tonos), en una baldosa de 512 con radio 112. Solo retratos de dominio público, con su fuente y licencia en el `ATTRIBUTION` y el `assets/app-icon/README.md` de cada app.

| App | Figura | App | Figura |
| --- | --- | --- | --- |
| Ánima | Émile Cohl | Papel | Aldo Manucio |
| Brújula | Juan Sebastián Elcano | Pliego | Benjamin Franklin |
| Buzón | Rowland Hill | Pluma | René Descartes |
| Celdas | Blaise Pascal | Pulso | Eadweard Muybridge |
| Forja | Gustave Eiffel | Toma | Georges Méliès |
| Lámina | Cicerón | Torno | Henry Maudslay |
| Letra | Miguel de Cervantes | Trama | Charles Babbage |
| Lienzo | Diego Velázquez | Vinilo | Ludwig van Beethoven |
| Luz | Louis Daguerre | Vortia | Daniel Bernoulli |
| Hito | Lillian Moller Gilbreth | Código | Alan Turing |
| Orbe | John von Neumann | Circuito | Gustav Kirchhoff |
| Ábaco | Carl Friedrich Gauss | Ágora | Alexander Graham Bell |

`tools/app-portrait/portrait.py` hace la ilustración a partir del retrato descargado (ver su README); cada app la convierte en su SVG maestro y en todos sus tamaños, y nodalix-icon-theme la ajusta a la retícula de Colloid.

## Reglas de dibujo

- Rejilla de 24 px con 3 px de margen libre; coordenadas en múltiplos de 0,25 px.
- Trazo de 1,75 px, extremos y uniones redondeados, siempre `currentColor`: el icono hereda el color del texto y el contraste lo gobierna el token.
- Solo `path`, `circle` y `rect`. Sin transformaciones, clases ni estilos en línea.
- En el estilo bold, `fill` lista los elementos que se rellenan; un icono puede dar un cuerpo `bold` propio cuando rellenar sus formas no se lee (un disco necesita su agujero).
- Los nodos (vértices, puntos de control) son círculos rellenos.
- Línea discontinua solo para lo que no es geometría real: ejes, guías, el segmento que falta.
- Relleno suave (18 %) solo para indicar una cara o un plano.
- Nunca solo icono si el significado no es evidente: etiqueta visible o `aria-label`/tooltip.
- Se dibujan originales. No se copian, trazan ni adaptan iconos de otros conjuntos.

Los tests del paquete comprueban las cuatro primeras reglas.

## Licencias

- Todo activo añadido al repositorio lleva autor, origen y licencia en un registro (`ATTRIBUTION.md`, que se crea con el primer activo).
- Licencias admisibles: las compatibles con MIT y con redistribución (MIT, Apache-2.0, BSD, ISC, CC0, CC-BY con atribución, OFL para fuentes).
- No se admiten activos sin licencia clara ni «uso libre solo personal».
- Las marcas de proveedores de IA del asistente (`packages/assistant/crate/assets/marks/`) tienen su registro de origen y licencias en el README de esa carpeta. La licencia cubre el archivo, no la marca registrada de su dueño.

## Fuentes

Los tokens nombran `Inter` y `Sora`. Se distribuyen sin modificar en `packages/fonts/` con su licencia OFL-1.1 (ver su README); `nodalia-gtk` las lleva dentro y las registra para la app.

## Pendiente

- Revisar los iconos nuevos en contexto, dentro de cada app.
- Mostrar los iconos en el catálogo.
- Pipeline que convierta SVG a recurso Qt (`qrc`) sin copiar a mano. GTK ya tiene el suyo (el tema Nodalia) y la web el *sprite*.
