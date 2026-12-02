# Menú global del escritorio

Las apps Nodalia de egui y de Rust sin toolkit entregan sus menús a la barra superior del escritorio (la de Nodalix) con el mismo código: el crate `nodalia-global-menu`, en `packages/global-menu`. No dibuja nada y no depende de ningún toolkit. Antes cada app llevaba su propia copia del exportador D-Bus; esa copia ya no debe existir.

## Qué hace

Exporta los menús por D-Bus como un objeto `com.canonical.dbusmenu` en `/com/getnodalia/GlobalMenu` y lo registra en `com.canonical.AppMenu.Registrar`. En Wayland una ventana no tiene id global, así que el registro nombra el proceso, y solo un registrador que empareja menú y ventana por proceso puede mostrarlo: el de Nodalix, que además es dueño de `space.unmade.GlobalMenu`. Con cualquier otro registrador, o sin ninguno, no se registra nada y la app sigue dibujando sus menús en la ventana (`GlobalMenu::shown()` dice cuál es el caso). Si el registrador aparece más tarde, o el shell se reinicia, se registra de nuevo; si desaparece, `shown()` vuelve a ser `false`.

## Cómo se usa

```rust
use nodalia_global_menu::{Action, Entry, GlobalMenu, Menu};

fn menus(app: &App) -> Vec<Menu> {
    vec![
        Menu::new("Archivo", vec![
            Entry::action("file.open", "Abrir…"),
            Entry::Separator,
            Entry::Action(Action::new("file.save", "Guardar").enabled(app.dirty)),
        ]),
        Menu::new("Ver", vec![Entry::Action(Action::new("view.grid", "Cuadrícula").checked(app.grid))]),
    ]
}

// Al arrancar (en Linux con Wayland): `wake` repinta la ventana cuando llega una orden.
let ctx = cc.egui_ctx.clone();
let global = GlobalMenu::start(&menus(&app), move || ctx.request_repaint());

// En cada fotograma:
if let Some(g) = &global {
    g.update(&menus(&app));            // solo avisa al shell si algo cambió
    for id in g.take() { app.run(&id); } // las órdenes elegidas en la barra superior
    if g.shown() { /* no dibujar la barra de menús de la ventana */ }
}
```

`update` compara con lo último que se entregó y solo emite `LayoutUpdated` si cambió una etiqueta, un estado habilitado o marcado, o la estructura; se puede llamar en cada fotograma. Los ids de las filas se numeran en profundidad desde 1, así que la misma estructura da siempre los mismos ids. No se exporta un separador al principio, al final ni doble, ni un menú vacío. Los guiones bajos de una etiqueta son literales (nunca mnemónicos).

Los atajos de teclado siguen en la ventana: no viajan por D-Bus.

## Qué no es

- No es el menú de GTK: las apps GTK usan `global_menu` de `nodalia-gtk`, que exporta `org.gtk.Menus`.
- No es multiplataforma: en macOS y Windows las apps usan sus menús nativos.

## Verificación

`cargo test` en `packages/global-menu/crate` prueba el árbol y los eventos sin bus, y levanta un `dbus-daemon` privado con un registrador de Nodalix de pega para comprobar de verdad el registro, `GetLayout`, los clics, el aviso de cambios y la desaparición del registrador. Sin `dbus-daemon` esa prueba se omite. Lo que no se ha probado aquí es la barra superior de Nodalix real.
