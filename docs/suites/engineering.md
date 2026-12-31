# Suite de ingeniería: Torno, Forja, Vortia, Ábaco y Circuito

Las cinco apps de ingeniería de Nodalia (Torno, CAD 3D paramétrico; Forja, dibujo 2D; Vortia,
simulación; Ábaco, cálculo; Circuito, electrónica) deben leerse como una sola suite: quien sabe usar
una encuentra en el mismo sitio el selector de modo, la búsqueda de comandos, Inicio o las
preferencias de las otras. El trabajo de cada una manda en su centro: **solo Torno y Forja llevan
cinta de CAD**; Vortia sigue los pasos del estudio, Ábaco es un cuaderno y Circuito un banco.
Sobre NDL (islas, tipografía con peso, menú hamburguesa, controles de ventana propios solo en
Linux, menú global por D-Bus, sin degradados ni brillos) esta página fija lo que comparten.

La implementación compartida para clientes **egui 0.37** es el módulo
`nodalia_theme::engineering` (feature `engineering` del crate `nodalia-theme`). Esta página
especifica el objetivo de la suite y no implica que todos los paquetes publicados ya lo usen.
Torno y Forja tienen clientes egui; Vortia tiene un cliente egui que utiliza este módulo, pero
los paquetes de Vortia 0.10.0 distribuyen la interfaz Qt y, en macOS, una variante Swift nativa.
Por tanto, instalar 0.10.0 no activa el cliente egui ni garantiza esta interfaz compartida.
Lo que todavía no está en el módulo o en un cliente está descrito como objetivo, no como una
función ya disponible.

Todo lo de esta página es diseño propio de Nodalia. No se copia código, medidas, paletas ni
dibujos de otras aplicaciones (en particular, nada del material de Torno bajo `LICENSE-BRAND`).

## Tipografía

Una sola familia para toda la suite: **Nodalia Arco Técnica** (pesos 400/500/600/700), dibujada
por Nodalia, para la interfaz, e **IBM Plex Mono** para valores. Las dos son SIL OFL 1.1 y van
incrustadas en el crate (`packages/egui/crate/fonts`). Arco Técnica es la hermana de Nodalia Arco:
más cuadrada, con el cero cruzado, 1, l e I distintos y los signos de tolerancias.

| Rol | Fuente | Tamaño | Peso | Dónde |
| --- | --- | --- | --- | --- |
| `caption()` | Arco Técnica | 11 | 400 | nombre de grupo del ribbon, barra de estado, ayudas |
| `body()` | Arco Técnica | 12,5 | 400 | filas del árbol, propiedades, menús |
| `label()` | Arco Técnica | 12,5 | 500 | pestañas, etiquetas de herramienta, fila seleccionada |
| `panel_title()` | Arco Técnica | 13 | 600 | «Navegador», «Propiedades», cabeceras de isla |
| `dialog_title()` | Arco Técnica | 17 | 600 | título de diálogo |
| `page_title()` | Arco Técnica | 26 | 700 | título de Inicio y de Preferencias |
| `value_font()` | Plex Mono | 12 | 400 | longitudes, coordenadas, residuos, línea de comandos, registros |

Reglas:

- Todo número que el usuario lee o escribe (cotas, coordenadas, unidades, iteraciones) va en
  Plex Mono, para que las columnas de cifras se alineen.
- Sin cursivas ni subrayados en la interfaz. El énfasis es el peso.
- Los alfabetos que Arco no cubre (CJK, árabe, hebreo, tailandés…) siguen detrás de ella como
  respaldo: `engineering::add_fonts` pone Arco delante y conserva lo que la app ya tenía.

Uso:

```rust
// App sin fuentes propias (Vortia):
nodalia_theme::engineering::install_fonts(ctx);

// App que ya monta sus definiciones con respaldos de idioma (Forja, Torno):
let mut fonts = build_app_fonts(language);
nodalia_theme::engineering::add_fonts(&mut fonts);
ctx.set_fonts(fonts);
nodalia_theme::engineering::apply_text_styles(ctx);
```

## La ventana

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│ ◆      ⌂  Archivo  💾 ↶ ↷ │ Doc 1 × │ Doc 2 × │ +     🔍 Buscar comandos  ≡  ● ● ● │  barra de título 40
├──────────────────────────────────────────────────────────────────────────────┤
│ Espacio ▾ │ Modelo  Superficie  Inspeccionar  Vista …                        │  pestañas 28
│           │ [⬚][⬚][⬚] │ [⬚][⬚] │ [⬚][⬚][⬚][⬚] │ …                         │  ribbon 92
│           │   Crear     Modificar    Construir                               │
├────────────┬────────────────────────────────────────────────┬────────────────┤
│ Navegador  │                                                │ Propiedades    │
│ (isla 264) │            vista (lienzo, sin isla)            │ (isla 304)     │
│            │                            orientación ▣ ⌂     │                │
│            │         [ barra de vista flotante, píldora ]   │                │
├────────────┴────────────────────────────────────────────────┴────────────────┤
│ Historial / Modelo · Presentación │ x 12.500  y 4.003  mm │ rejilla forzado …│  barra de estado 30
└──────────────────────────────────────────────────────────────────────────────┘
```

El **selector de modo es una isla propia**, a la izquierda de la isla de herramientas y separada de
ella 8. En Torno y Forja es alta (icono de módulo sobre su nombre, 124 de ancho, tan alta como la
cinta); en Vortia, Ábaco y Circuito es de una fila (48), como su barra. Los paneles laterales, la
cinta, el selector y el historial son islas iguales sobre el lienzo, que llega a los bordes. Los
rótulos van como una frase («Modelo», no «MODELO»).

Medidas en `engineering::layout`. Separación entre islas y con el borde: 8. Radio de isla: 12.

### Barra de título

De izquierda a derecha: el **icono de la app** (24, en lugar del nombre, que queda como
etiqueta accesible; `TitleBar::icon`); **Inicio** (casa); **Archivo** (menú de
documento: nuevo, abrir, guardar, exportar, imprimir); acceso rápido (guardar, deshacer, rehacer: cada app lista solo los que tiene, `TitleBar::quick_access`);
las **pestañas de documento**; en el centro de la ventana la **búsqueda de comandos** (mismo atajo
en todas: `Ctrl+K` / `⌘K`), que se aparta de las pestañas y se queda en una lupa cuando no cabe; a la
derecha el **menú hamburguesa** (Preferencias, Atajos de teclado, Acerca de) y los
controles de ventana. En Linux, controles NDL redondos salvo que el usuario elija los del
escritorio; en macOS y Windows, los nativos. El menú de la app se exporta al menú global por
D-Bus; la barra de menús dentro de la ventana solo aparece si el escritorio no tiene menú global.

### Ribbon

- A la izquierda, el **selector de espacio de trabajo** (Torno: Diseño, Chapa, Ensamblaje…;
  Vortia: Caso; Forja: Dibujo 2D, Anotación…).
- Las **pestañas** del espacio (`ribbon_tab`): texto en peso medio, subrayado de acento en la
  activa, sin caja.
- Debajo, **grupos de herramientas** (`ribbon_group`): botones de 60×48 (`ribbon_tool`) con un
  icono CAD de 22 sobre la etiqueta, y el nombre del grupo en `caption` debajo, separados por una
  línea fina. Un grupo puede terminar en una flecha que despliega sus herramientas menos usadas.
- El ribbon se puede plegar a solo pestañas (doble clic en una pestaña), y el estado se recuerda.

### Barra de pasos

Las apps que siguen un proceso en vez de editar un dibujo (Vortia: geometría, malla, física,
cálculo, resultados) no llevan ribbon. En su lugar, junto a la isla del selector de modo en una fila
(`engineering::mode`, 48 de alto), va la **barra de pasos** (`engineering::steps`): cada paso con su
dibujo de 24, su nombre, una línea con cómo está ("7 500 celdas") y una marca si está hecho, en
marcha o pide atención. El paso abierto lleva el tinte del acento y una línea de 2 abajo. Cualquier
paso se puede abrir en cualquier momento. Cuando falta sitio se quitan primero las líneas y luego los
nombres de los pasos que no están abiertos.

La vista ocupa el fondo entero y las islas flotan sobre ella: a la izquierda lo que tiene el paso, a
la derecha lo que se está editando y abajo la reproducción y las gráficas.

### Navegador (izquierda)

Isla con cabecera (`panel_header`: título y, a la derecha, un recuento o un filtro) y el árbol
del modelo (`tree_row`): filas de 26, sangría de 16 por nivel, flecha de despliegue, icono de 16,
ojo de visibilidad al final. Seleccionado: tinte suave del acento, texto en acento y peso medio.
Oculto o suprimido: texto terciario.

- Torno: documento, orígenes, cuerpos, bocetos, operaciones.
- Vortia: caso, geometría, malla (regiones, parches), física (modelos, materiales), condiciones
  de contorno, ajustes del cálculo, resultados.
- Forja: capas, bloques, presentaciones (sustituye a la paleta de capas actual).

### Propiedades (derecha)

Isla plegable con cabecera y una rejilla de propiedades (`properties` + `property`): etiqueta a la
derecha de una columna de 112 en texto secundario, control a la izquierda, filas de 28. Valores de
solo lectura con `value` (Plex Mono). Secciones plegables con título en `label`.

- Torno: parámetros de la operación seleccionada y propiedades físicas.
- Vortia: el editor de la condición de contorno, el modelo o el esquema seleccionado.
- Forja: propiedades del objeto seleccionado (color, capa, tipo de línea…).

### Vista

El lienzo no va en isla: ocupa el centro entero. Arriba a la derecha, el indicador de
orientación (cubo o triedro) y el botón de vista inicial; abajo al centro, la **barra de vista
flotante** (una isla en píldora: órbita, encuadre, zoom, estilo visual, secciones). Ejes: X rojo,
Y verde, Z azul. Selección en el color de acento; preselección en el acento de *hover*.

### Barra de estado (abajo)

Una franja de 30 en `caption`: a la izquierda lo que es de la app (Torno: historial de
operaciones; Forja: pestañas Modelo/Presentación; Vortia: estado del cálculo y residuos), a la
derecha coordenadas y unidades en Plex Mono y los conmutadores de ayudas (rejilla, forzado,
ortogonal…).

## Menús, desplegables y submenús

Todo lo que se abre desde un botón (el menú Archivo y el de la app en la barra de título, la
flecha de un grupo del ribbon, el selector de espacio de trabajo, el menú contextual, la lista de
documentos recientes) es el mismo objeto en las tres apps: una superficie flotante y filas.
Implementación: `engineering::menu`.

- **Superficie** (`menu::popup`, `menu::surface`): color de superficie superpuesta, línea de 1 pt
  en `border_subtle`, radio 12 (el de una isla), margen interior de 6 y la sombra de elevación
  superpuesta. Sin degradados ni brillos. Ancho mínimo 208.
- **Fila** (`menu::item`): 28 de alto, radio 7, texto en `body` (Arco Técnica 12,5). Columna inicial de
  20 para un icono NDL de 16 o una marca de verificación (`checked`: marca en el acento, vacía si no
  está activo); un menú en el que alguna fila tiene icono reserva la columna en todas (`gutter`).
  A la derecha, el atajo en Plex Mono (`value_font`) en texto terciario, o la flecha del submenú.
  Con el puntero o el foco la fila toma el tinte suave del acento y el texto pasa al color de acento
  (como la fila seleccionada del navegador). Desactivada: `text_disabled`, sin tinte. Destructiva
  (`danger`): color de peligro.
- **Submenú** (`menu::submenu`): una fila con flecha que abre su contenido a la derecha, a 4 de
  distancia; se abre con el puntero, con clic o con la flecha derecha, y hereda la misma superficie.
- **Separador** (`menu::separator`): línea fina que deja 4 por encima y por debajo. **Encabezado**
  (`menu::heading`): nombre de sección en `caption` semibold y texto terciario (el nombre de un
  grupo del ribbon, «Recientes»).
- Las listas de un desplegable (`ComboBox`) toman el mismo radio y margen sin más trabajo:
  `apply_text_styles` llama a `menu::install`.
- Los atajos se escriben como los muestra la plataforma (`Ctrl+O`, `⌘O`). Sin información sobre
  herramientas repetida: la fila ya dice lo que hace.

## Inicio

La pantalla de Inicio de la suite es `engineering::home`: navegación a la izquierda (`Nav`) y, a su
lado, saludo, tarjetas para empezar, documentos recientes con su imagen y las otras apps de la suite
que están instaladas (`nodalia-suite` las encuentra, las abre y comparte los archivos recientes).
Torno la usa; las demás pasan de la anterior, descrita aquí debajo.

La anterior es la vista de Archivo de la suite de oficina (`office::file_view`) dibujada con la
tipografía de la suite (`engineering::home_look`): isla de navegación a la izquierda y la página en
una isla al lado. Navegación, en este orden: **Inicio**, **Abrir**, **Ejemplos**, y abajo **Preferencias**.
Sin fila de Volver cuando no hay documento abierto.

La página de Inicio, de arriba abajo:

1. `home_header`: el icono de la app (52), su nombre en `page_title` y debajo la versión.
2. **Nuevo** (`start_cards`): tarjetas de 176×116 con un icono CAD en una insignia teñida del
   acento, el nombre y una línea con lo que trae. Torno: Pieza, Ensamblaje, Plano; Vortia:
   plantillas de caso por tipo de flujo y calor; Forja: Dibujo en mm, Dibujo en pulgadas.
3. **Recientes** (`recent_documents`): filas de 56 con miniatura (o el icono CAD del tipo de
   documento), nombre sobre carpeta, y la fecha en Plex Mono a la derecha.

Las variantes `office::file_view_with`, `start_cards_with` y `recent_documents_with` llaman a la
app con el id o el índice y la `Response` de cada elemento al dibujarlo, para registrarlos en su
automatización (agentes, pruebas).

## Preferencias

Un diálogo NDL (solo botón de cerrar) con navegación a la izquierda y una página que se desplaza.
Las mismas secciones, en el mismo orden, en las tres apps; una app omite la que no aplica:

1. **General**: idioma, al iniciar (Inicio o último documento), autoguardado.
2. **Apariencia**: tema (claro, oscuro, sistema; el selector solo vive aquí), densidad,
   controles de ventana (Linux).
3. **Unidades y precisión**: sistema de unidades, decimales, ángulos.
4. **Vista**: esquema de navegación del ratón (Nodalia, y estilos de otras herramientas
   descritos por comportamiento), fondo, rejilla, dispositivo 3D.
5. **Atajos de teclado**.
6. **Rendimiento**: GPU, suavizado, hilos (Vortia: núcleos del cálculo).
7. **Actualizaciones**.

Cada página lleva icono en la navegación y una frase bajo el título. Un ajuste que cambia el
aspecto de algo se elige con dibujos (`Cx::cards`, `Cx::tiles`), no con palabras sueltas; dos o
tres palabras cortas van en `Cx::choice`; sí o no, en `Cx::switch`. Donde varios ajustes actúan
sobre lo mismo (la hoja, las gráficas), la página abre con `Cx::preview`, que lo enseña en vivo.
Los dibujos se hacen en código sobre `preferences::pictures::Sheet`, con los colores del tema.

## Diálogos

Ventanas NDL (`ndl_window` o equivalente) con controles integrados, nunca la barra de título de
GNOME. Título en `dialog_title`; cuerpo con la rejilla de propiedades; botones abajo a la
derecha, el principal el último y en acento. Un comando lanzado por programa (MCP, CLI, canal de
control) nunca abre un diálogo.

## Actualizaciones

La ventana de actualización de las tres apps es la misma: `nodalia_update::egui::Updater` con
`.with_style(Style::Engineering)` (`docs/integration/updates.md`). Barra de título con la X de
cierre, «Torno 0.2.0 está disponible» y «Tienes la 0.1.3.» como líneas de informe, las notas en
un marco hundido, y debajo de una línea los botones, el principal el último y en acento. Por
dentro cada app actualiza en su sitio y se reinicia, como el resto de Nodalia.

## Acerca de

El «Acerca de» de las tres apps es el común de Nodalia (`docs/suites/about.md`): `about::heading` y
`about::page` con `engineering::about_look`, que les da Arco Técnica seminegrita y media. Sin tarjetas
propias, sin pestañas de Colaboradores ni Modelos y sin botón «Cerrar» abajo; la app es dueña de la
ventana y abre el enlace que la página devuelve.

## Iconos

Los **iconos de módulo** (`packages/icons/suite/modules.mjs`, `module-*`) son piezas sólidas sin placa
ni marco, con una en el acento de la app. Las herramientas 3D de Torno son volumétricas, en oro; las
de dibujo siguen la gramática de Forja (gris lo que ya existe, acento lo que se crea, azul donde se
pincha). Los componentes eléctricos usan los iconos de sistema de Nodalia.

Iconos CAD en `packages/icons`, grupo `cad`: un mismo concepto es el mismo icono en todas las
apps (extruir, revolución, malla, sección, cota…). Estilo regular con piezas de acento; los
iconos de interfaz (casa, guardar, menú) en el estilo grueso de NDL. El conjunto volumétrico
propio que sustituye a los iconos de Torno bajo licencia de marca se añade ahí.

## Gráficos científicos

`engineering::chart` es el único gráfico de la suite (Vortia residuos y campos 1D, Circuito
formas de onda y Bode, Ábaco figuras 2D, Nexo métricas). Un panel con trazas sobre un eje: valores
con prefijo SI y unidad (`1,59 kHz`), eje logarítmico, zoom con la rueda sobre el puntero,
desplazamiento arrastrando, doble clic para ajustar, cursor que lee todas las trazas y leyenda.
Los colores de traza son ranuras de una secuencia fija apta para daltonismo (Okabe–Ito; el amarillo se oscurece sobre fondo claro),
una señal conserva su color aunque se oculten otras. Sin degradados ni brillo, y
decimación que conserva los picos. Las cifras (marcas, prefijos, decimación) son funciones puras
con pruebas; las apps solo traducen títulos y unidades.

## Significado del color

`engineering::semantic::Meaning` fija qué es cada color en toda la suite: selección y
preselección (acento), geometría, construcción, simulación, y para resultados: **verificado**,
**experimental**, **incompleto**, **no convergido**, además de aviso y error. El acento
identifica la app y se usa poco; estos identifican la cosa. Cada estado de juicio lleva un glifo
(`✓ β … ✕ !`) para no depender solo del color.

## Densidad y espacios de trabajo

`engineering::density::Density` (compacta, estándar, cómoda) es un ajuste único de Preferencias >
Apariencia. `engineering::workspace` guarda por actividad qué paneles están abiertos y su tamaño y
si el ribbon está plegado, con «Guardar como…» y «Restablecer»; el formato es texto versionado y
tolerante (un archivo roto da los valores por defecto, nunca un error).

## Ventanas de ajustes

`engineering::sections` dibuja la barra lateral de Preferencias: `search_field` arriba y `section_nav`
debajo, con las secciones agrupadas (rótulo en mayúsculas pequeñas, filas de 30 con icono de 16). La
fila activa usa el tinte suave del acento y la tipografía media; no hay contornos ni botones con
borde. La app guarda la selección, las páginas y lo que cuenta como coincidencia de la búsqueda.

## Estado

| Pieza | En `engineering` | Torno | Vortia | Forja |
| --- | --- | --- | --- | --- |
| Fuentes y escala tipográfica | sí | pendiente (ya usa Plex) | pendiente | pendiente |
| Isla, cabecera de panel, propiedades | sí | pendiente | pendiente | pendiente |
| Fila de árbol | sí | pendiente | pendiente | pendiente |
| Pestaña, grupo y herramienta del ribbon | sí | pendiente | pendiente | pendiente |
| Barra de título (`title_bar`) | sí | — | — | — |
| Inicio (`home_look`, `home_header`, `start_cards`, `recent_documents`) | sí | — | — | en curso |
| Preferencias | descrita | — | — | — |
| Barra de estado (`status_bar`, `status_value`, `status_toggle`) | sí | — | — | — |
| Barra de vista flotante (`view_bar`) | sí | — | — | — |

## Preferencias comunes

Todas las apps de ingeniería usan `engineering::preferences::window`: el título y el buscador en la
cabecera, las páginas agrupadas (Interfaz, Diseño…) a un lado, los ajustes de la página elegida y
una línea al pie. La ventana tiene un solo tamaño para todas las páginas y la app la abre con
`preferences::frame`. `preferences::show` es lo mismo sin cabecera ni pie, para un sitio que ya
tiene título. Una sección es su nombre y una tarjeta con sus filas: la etiqueta con su descripción
a la izquierda, el control a la derecha y una línea fina entre una fila y la siguiente. El buscador
mira etiquetas y descripciones de todas las páginas a la vez. Las apps que aún no han pasado sus
filas usan `Cx::block` con las palabras de la página, y las pasan poco a poco.

Los controles en reposo y al pasar el puntero no llevan contorno (`flat_controls`): son una
superficie algo más clara que el panel. El anillo de foco y los separadores se conservan.
Torno conserva su propio sistema de bordes configurable y no lo usa.

Estado (2026-12-10): Forja (Opciones), Ábaco, Circuito y Vortia lo usan; Torno tiene sus propias
Preferencias completas; Nexo y Código quedan fuera de esta pasada.
