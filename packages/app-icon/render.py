#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Pasa svg/ a los PNG de 512 px que lleva el crate. pip install resvg_py pillow numpy

Con --check no escribe: compara lo que se ve (tolera el redondeo entre versiones de resvg)."""
import io
import pathlib
import sys

import numpy as np
import resvg_py
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
STYLES = {"obra": "work", "cara": "face", "pieza": "piece"}

stale = []
for folder, style in STYLES.items():
    for svg in sorted((HERE / "svg" / folder).glob("*.svg")):
        png = resvg_py.svg_to_bytes(svg_string=svg.read_text(), width=512, height=512)
        image = Image.open(io.BytesIO(bytes(png))).convert("RGBA")
        out = HERE / "crate" / "icons" / f"{svg.stem}-{style}.png"
        if "--check" in sys.argv:
            same = out.exists() and np.abs(
                np.asarray(image, int) - np.asarray(Image.open(out).convert("RGBA"), int)
            ).max() <= 8
            if not same:
                stale.append(out.name)
        else:
            image.save(out, optimize=True)
if stale:
    sys.exit(f"Sin actualizar (python3 packages/app-icon/render.py): {', '.join(stale)}")
