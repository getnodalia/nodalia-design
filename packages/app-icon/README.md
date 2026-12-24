# Iconos de las apps

Los iconos de las apps Nodalia en sus tres juegos, y el crate `nodalia-app-icon`, con el que una app deja
elegir el suyo en Preferencias. Qué lleva cada icono y por qué está en `docs/iconography.md`, «Iconos de
aplicación».

| Juego | En el crate | Qué se ve |
| --- | --- | --- |
| `cara` | `Style::Face` | La cara de la figura histórica. **Es el icono oficial**, el que instalan los paquetes |
| `obra` | `Style::Work` | Lo que hizo esa persona, convertido en lo que hace la app |
| `pieza` | `Style::Piece` | El objeto del oficio |

## Cambiar un icono

Los dibujos están en `draw/<juego>.mjs`: uno por app, en una baldosa de 512 con radio 112. `svg/` y
`crate/icons/` se generan y no se editan a mano.

```sh
node packages/app-icon/build.mjs                       # draw/ -> svg/
pip install resvg_py pillow numpy
python3 packages/app-icon/render.py                    # svg/ -> los PNG de 512 px del crate
```

Con `--check`, los dos comprueban que lo generado está al día. Después, `tools/app-icon/apply.py` pone el
icono oficial en el repositorio de la app.

Una app nueva necesita su dibujo en los tres juegos y su línea en `crate/src/apps.rs`.

## Usarlo en una app egui

```toml
nodalia-app-icon = { git = "https://github.com/getnodalia/nodalia-design", rev = "…", features = ["egui"] }
```

```rust
let icon = Chooser::load(&nodalia_app_icon::apps::LIENZO, settings_dir);
let viewport = egui::ViewportBuilder::default().with_icon(icon.window_icon());
// con la ventana ya abierta, donde eframe crea la app
if let Err(e) = icon.install(&cc.egui_ctx) { /* al registro */ }
// en el cartel de inicio, con el dibujo elegido
let picture = icon.picture(256);
// en Preferencias, aunque estén en otro crate
if nodalia_app_icon::installed(ui.ctx()) { /* el título de la fila */ }
nodalia_app_icon::preferences(ui, language);
```

`texture(ctx, icon, style, puntos)` da el dibujo para el inicio y Acerca de. La elección se guarda en el
archivo `app-icon` de la carpeta de ajustes de la app. Una versión web no llama a `install`, y
Preferencias no enseña la fila. Sin la función `egui`, el crate no lleva ninguna
interfaz.

## Usarlo en una app GTK

Con la función `app-icon` de `nodalia-gtk`:

```rust
use ndl::nodalia_app_icon::{apps::VINILO, preference, show_in_system};
// al arrancar, con la ventana ya abierta
if let Err(e) = show_in_system(&VINILO, preference::style(Some(&dir))) { /* al registro */ }
// en Preferencias
group.add(&ndl::app_icon_picker(&VINILO, Some(dir), language));
```

## Tamaño

Un binario solo lleva los tres dibujos de su app (unos 60 KB).

## Qué cambia en cada sistema

- **Linux y BSD**: la ventana, el menú de aplicaciones y el dock, también con la app cerrada. Se hace con
  la copia del lanzador que tiene cada persona en `~/.local/share/applications`; al volver al icono oficial
  queda como estaba. Dentro de Flatpak no se puede y solo cambia la ventana.
- **macOS**: el Dock mientras la app está abierta. La app no se modifica, porque eso rompe su firma: con
  ella cerrada, y en Finder, se ve el icono oficial.
- **Windows**: la ventana y la barra de tareas mientras la app está abierta. El acceso directo conserva el
  oficial.
