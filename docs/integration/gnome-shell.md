# Integración GNOME Shell

`@nodalia/gnome-shell` lleva NDL a la hoja de estilos de GNOME Shell (la que dibuja la barra, los menús, el dock, las notificaciones y la vista de actividades). La usa Nodalix Shell.

> **Estado.** Colores y radios. Se compila con `sassc` contra el código fuente de GNOME Shell 51.1 y las tres variantes (claro, oscuro, alto contraste) compilan; no se ha visto todavía en una sesión real. Ver [estado](../status.md).

## Qué genera

| Fichero | Contenido |
| --- | --- |
| `ndl-colors-light.scss`, `ndl-colors-dark.scss`, `ndl-colors-light-hc.scss`, `ndl-colors-dark-hc.scss` | Las variables de color que define `gnome-shell-sass` (`$bg_color`, `$panel_bg_color`, `$hover_bg_color`…), con el valor del token en ese modo |
| `ndl-metrics.scss` | `$ndl_radius_control`, `$ndl_radius_popup`, `$ndl_radius_dialog`, `$ndl_border_width`, `$ndl_focus_width`, `$ndl_window_control_size`, `$ndl_window_control_icon` y `$ndl_font_weight_medium` |

Los parciales de color traen además `$ndl_elevation_raised` y `$ndl_elevation_overlay`, las sombras de ese modo, y `$window_control_bg_color`, `$window_control_fg_color`, `$window_close_color` y `$window_close_fg_color`: los colores de los botones de ventana de NDL para los botones de cerrar que dibuja la shell. Son oscuros en las cuatro variantes porque la vista de actividades siempre lo es.

Solo hay variables: ningún selector. Qué widget lleva qué valor lo decide la propia hoja de la shell. La correspondencia entre las variables de GNOME y los tokens está en `packages/gnome-shell/mapping.json`; un test comprueba que cada token existe y que cada variable aparece en cada modo.

## Cómo se usa

Cada parcial va dentro de `gnome-shell-sass/` de la shell, porque importa `_palette.scss` y `_default-colors.scss` de GNOME (no se copian: se usan al compilar). Las hojas de entrada de la shell importan el parcial del modo en lugar de `_colors.scss` y el de métricas antes de `_common.scss`, que lee los radios. Nodalix OS lo hace en `tools/prepare-nodalix-shell.py`, que falla si el código de GNOME cambia.

## Decisiones

- **El acento sigue siendo el del sistema.** GNOME Shell pinta el acento con `-st-accent-color`, que sale de la preferencia de color de acento del escritorio. Los parciales no lo tocan. Las correspondencias con los acentos de NDL llegan cuando Ajustes los exponga.
- **Lo que es oscuro en todas las variantes lo sigue siendo.** La vista de actividades (`$system_*`) y los avisos en pantalla (`$osd_*`) usan siempre el modo oscuro, como la shell de GNOME.
- **Radios.** Control 10 px, ventana emergente 16 px, diálogo 20 px: sustituyen a 8, 16 y 18 px.
- **Alto contraste.** Usa los valores `dark-hc`. Las variables específicas (`$hc_inset_color`, `$hc_mix_color`) salen de los tokens; `$hc_mix_factor` (87 %) es la razón de mezcla de la shell, no un valor visual.

## Lo que no hace aún

Colores y radios son la capa 0: las formas de cada widget (barra, dock, vista de aplicaciones, ajustes rápidos) siguen siendo las de GNOME hasta que Nodalix Shell las sustituya. Tipografía, iconos y movimiento de la shell tampoco están adaptados.
