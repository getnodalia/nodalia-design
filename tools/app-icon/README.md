# Poner el icono en una app

`apply.py` busca en el repositorio de una app cada archivo que muestra el icono anterior y lo vuelve a
escribir con el oficial de `packages/app-icon/svg/cara`. Para cambiar el dibujo, el README de ese paquete.

```sh
pip install pillow numpy resvg_py
python3 tools/app-icon/apply.py lienzo ../lienzo --old ../lienzo/assets/app-icon/lienzo.svg --dry-run
python3 tools/app-icon/apply.py lienzo ../lienzo --old ../lienzo/assets/app-icon/lienzo.svg
```

`apply.py` encuentra los archivos por lo que muestran, no por su nombre, y conserva la ruta, el formato,
los tamaños y la retícula de cada uno (`square`, `tile`, `apple` o `linux`). La lista de `--dry-run`
dice qué retícula ha entendido; `--as "RUTA=RETÍCULA"` la corrige. Lo que no encuentra, y hay que buscar a mano:

- dibujos que contienen el icono recortado de otra manera o con texto al lado (logotipos, `og.png`);
- capturas y fotos en las que sale la app;
- textos que describen el icono, su fila en el registro de activos y su huella, si la lleva.
