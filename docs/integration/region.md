# Formatos regionales del sistema

Coma o punto decimal, separador de miles, orden de la fecha, reloj de 12 o 24 horas y moneda salen de la configuración regional del sistema operativo, no del idioma de la app. Una app en inglés en un sistema español escribe `1.234,56` y `25/09/2026`. El crate `nodalia-region` (`packages/region`) lee esa configuración y sabe escribir y leer los números y las fechas; no dibuja nada y no depende de ningún toolkit.

## De dónde sale en cada sistema

| Sistema | Qué se lee |
| --- | --- |
| Linux y BSD | `LC_ALL` o, por separado, `LC_NUMERIC` (números), `LC_TIME` (fechas) y `LC_MONETARY` (moneda); `LANG` si faltan. Es lo que escriben los paneles de Región de GNOME y KDE |
| macOS | Idioma y región: `NSLocale.currentLocale`, con los separadores que haya elegido la persona |
| Windows | Hora e idioma > Región: `GetLocaleInfoEx`, con el símbolo decimal, el de miles y la fecha corta de «Configuración adicional» |
| Navegador | `navigator.language` |

`NODALIA_REGION=de-DE` fuerza una región, para pruebas y capturas. Una región sin tabla propia (`de-US`) toma los nombres del idioma y los formatos del territorio.

## Cómo se usa

```rust
let region = nodalia_region::system();        // la del sistema, leída una vez
region.format_number(1234.5, 2);               // "1.234,50"
region.parse_number("1.234,5");                // Some(1234.5): documentos, con miles
region.parse_field("2.5");                     // Some(2.5): campos, la coma y el punto son decimales
region.format_date(2026, 9, 25);               // "25/09/2026"
```

Reglas:

- **Lo que se ve y se teclea** sigue la región. **Los archivos, los scripts, la línea de órdenes, MCP y el canal de control** usan siempre el punto decimal y fechas ISO: un documento no cambia al pasar de un ordenador a otro.
- En un campo numérico, `parse_field`: ahí no se escriben miles, así que el punto del teclado numérico también es decimal. En una hoja de cálculo, `parse_number`: `1.234` es mil doscientos treinta y cuatro en España.

## Datos

`src/regions.rs` tiene las regiones escritas a mano y `src/generated.rs` las sacadas de Unicode CLDR 49 con `scripts/generate.py` (licencia Unicode v3, `LICENSE-UNICODE`). Para actualizar CLDR: descomprimir los paquetes `cldr-core`, `cldr-numbers-full`, `cldr-dates-full` y `cldr-localenames-full` de npm y volver a ejecutar el script.

## Qué está probado

`cargo test` comprueba que cada región lee lo que escribe, las variables de Linux y las etiquetas de los tres sistemas. El CI lo ejecuta en Linux y Windows. En macOS y en el navegador solo se comprueba que compila y pasa clippy: **no se ha ejecutado en una Mac**.
