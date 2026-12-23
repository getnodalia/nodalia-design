# Iconos de las apps

Dibuja el icono de cada app Nodalia y lo pone en su repositorio. Qué lleva cada icono y por qué está
en `docs/iconography.md`, «Iconos de aplicación».

| Archivo | Qué hace |
| --- | --- |
| `compose.py` | El dibujo: `svg(app, rx)` devuelve el icono en vectores. Los colores y el motivo de cada app están aquí |
| `figures/<app>.json` | La figura en piezas: la silueta, cada parte (piel, pelo, ropa…) con sus tonos y la tinta de los rasgos |
| `trace.py` | Hace `figures/<app>.json` a partir del retrato recortado |
| `portraits.json` | Dónde están la cabeza, la cara y cada parte en el retrato, y los ajustes |
| `apply.py` | Busca en un repositorio cada archivo que muestra el icono anterior y lo vuelve a escribir |

```sh
pip install pillow numpy resvg_py opencv-python-headless potracer
```

## Cambiar el icono de una app

Cambia el motivo o los colores en `compose.py` y mira el resultado grande y a 16, 24 y 32 px, en claro y
en oscuro. Después:

```sh
python3 tools/app-icon/apply.py lienzo ../lienzo --old ../lienzo/assets/app-icon/lienzo.svg --dry-run
python3 tools/app-icon/apply.py lienzo ../lienzo --old ../lienzo/assets/app-icon/lienzo.svg
```

`apply.py` encuentra los archivos por lo que muestran, no por su nombre, y conserva la ruta, el formato,
los tamaños y la retícula de cada uno (`square`, `tile`, `apple` o `linux`). La lista de `--dry-run`
dice qué retícula ha entendido; `--as "RUTA=RETÍCULA"` la corrige. Lo que no encuentra, y hay que buscar a mano:

- dibujos que contienen el icono recortado de otra manera o con texto al lado (logotipos, `og.png`);
- capturas y fotos en las que sale la app;
- textos que describen el icono, su fila en el registro de activos y su huella, si la lleva.

## Una figura nueva

1. Un retrato de dominio público, con su fuente y su licencia anotadas en el `ATTRIBUTION` de la app.
2. La figura sola, en gris y sin fondo:

   ```sh
   python3 tools/app-portrait/portrait.py RETRATO /tmp/figura.png --box L,T,R,B --figure
   ```

3. Una entrada en `portraits.json` con la cabeza y la cara, medidas sobre la figura a 222 px de lado.
   En `regions` va el contorno de cada parte (piel, pelo, sombrero, barba, camisa), a mano y sin afinar:
   `trace.py` mueve los bordes hasta los del retrato. `trace.py --help` explica cada campo.
4. `python3 tools/app-icon/trace.py APP /tmp/figura.png` escribe `figures/APP.json`.
5. Su entrada en `compose.py`, dentro de su suite, y su fila en la tabla de `docs/iconography.md`.

Las figuras que hay salieron del recorte de los iconos anteriores, por eso algunas llevan `corners`
(la baldosa les había quitado las esquinas de abajo). Pascal y Cohl se recortaron de nuevo de su retrato.
