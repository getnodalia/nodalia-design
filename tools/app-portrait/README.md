# Ilustración del icono de una app

> Desde diciembre de 2026 los iconos son dibujos vectoriales (`tools/app-icon`). De aquí se usa
> `portrait.py --figure`, que recorta la figura del retrato para que `trace.py` la convierta en planos.
> Lo demás de esta carpeta hace los iconos anteriores, en blanco y negro.

`portrait.py` convierte un retrato histórico en la ilustración del icono de una app Nodalia: busca
la figura en la imagen, la recorta del fondo, la pasa a blanco y negro con algo más de contraste y
la pone, con una sombra suave detrás, sobre un campo a sangre del color de la app. Sale un PNG de
1024 px que cada app convierte en su SVG maestro y en todos sus tamaños (la regla y la lista de
figuras están en `docs/iconography.md`).

## Uso

```sh
pip install "rembg[cpu]" pillow   # el modelo de recorte se descarga la primera vez
python3 tools/app-portrait/portrait.py RETRATO SALIDA.png --box L,T,R,B --colors ARRIBA ABAJO
```

- `--box`: el cuadrado del retrato, en píxeles del original, que llena la baldosa. Puede salirse
  de la imagen (lo que queda fuera es fondo). Encuadra cabeza y hombros, con el busto llegando al borde de abajo y sin cortarlo por los lados, con la cabeza ocupando
  más o menos la mitad del ancho, para que se lea a 32 px.
- `--colors`: los dos tonos del campo, arriba y abajo, los mismos del icono anterior y de la
  ventana del DMG de la app.
- `--gamma`: por encima de 1 oscurece los medios tonos, útil en fotos quemadas o grabados claros.
- `--add-mask X,Y,X,Y,...`: un polígono, en píxeles del original, que se suma a la figura cuando
  el modelo pierde un hombro en un fondo del mismo tono.
- `--mask X,Y,X,Y,...`: un polígono, en píxeles del original, que es la figura entera en lugar
  del recorte del modelo. Sirve para grabados, cuyo fondo rayado el modelo toma por parte de la
  figura.
- `--sub-mask X,Y,X,Y,...`: un polígono, en píxeles del original, que se resta a la figura cuando el
  modelo se queda con algo pegado a ella (un muñeco, un marco). Ánima lo usa con la foto de 1921.
- `--no-matting`: sin el afinado de bordes (alpha matting). Es lo que conviene a las pinturas
  oscuras, donde el afinado deshilacha el contorno; el borde queda con una mediana de 7 px.
- `--model`: el modelo de rembg; `u2net_human_seg` (el de por defecto) es el que mejor separa
  retratos.

## Ejemplos

```sh
# Trama: Jacquard, de un grabado de 1878 (Wikimedia Commons, dominio público; la versión de
# 1280 px). El fondo rayado obliga a trazar la figura con --mask.
python3 tools/app-portrait/portrait.py "Joseph_Marie_Jacquard-portrait.jpg" trama.png \
  --box 210,170,1090,1050 --colors '#9A45E2' '#7A26C9' --gamma 1.25 \
  --mask 180,1300,230,1000,260,860,330,780,420,700,452,630,450,560,442,480,468,400,512,325,568,262,640,238,708,240,770,272,822,330,858,410,872,495,864,560,846,612,880,660,960,730,1030,820,1080,940,1110,1100,1130,1300

# Ánima: Émile Cohl, foto de hacia 1885 (Wikimedia Commons, dominio público).
python3 tools/app-portrait/portrait.py "Emile_Cohl_portrait.jpg" anima.png --box 0,20,1080,1100 \
  --colors '#6B4CE8' '#5034C6' --gamma 1.1

# Código: Alan Turing a los 16 años, foto de pasaporte de 1928-1929 (Wikimedia Commons, dominio
# público; el original de 675 × 919 px).
python3 tools/app-portrait/portrait.py "Alan_Turing_Aged_16.jpg" codigo.png \
  --box 30,10,670,650 --colors '#12B094' '#0B9A80'

# Ábaco: Gauss, retrato de C. A. Jensen de 1840 (Wikimedia Commons, dominio público). Una pintura
# oscura: --no-matting.
python3 tools/app-portrait/portrait.py "Carl_Friedrich_Gauss_1840_by_Jensen.jpg" abaco.png \
  --box 150,-30,1450,1270 --colors '#B84F8B' '#A23B72' --no-matting
```

## Del retrato a los archivos del icono

```sh
python3 tools/app-portrait/icon-set.py codigo.png assets/icons --slug codigo \
  --app-id dev.danielmiguelt.Codigo --comment 'Código app icon: ...'
```

`icon-set.py` (solo necesita Pillow) escribe el SVG maestro (512, radio 112), el SVG de la
retícula de Colloid, los PNG de la retícula de Apple (16 a 1024), el `.ico` de Windows y la carpeta
`hicolor` (16 a 512 y escalable) que instalan los paquetes de Linux. Para nodalix-icon-theme se
usa `nodalix-icon-theme/tools/nodalia-app-icon.py`.

Mira siempre el resultado a 512, 64 y 16 px antes de llevarlo a la app.
