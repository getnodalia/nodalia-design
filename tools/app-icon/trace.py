#!/usr/bin/env python3
"""Trace a cut-out portrait into the flat pieces an app icon is drawn with.

  trace.py APP CUTOUT.png [--out figures/APP.json]

CUTOUT is the figure alone in grey with a transparent background, square (`portrait.py --figure`
writes it). The figure is parted into what it is made of (skin, hair, hat, beard, shirt, tie, coat), so
that each part gets its own colours and a face never dissolves into the hair or the coat beside it. Each
part has its own two or three tones, and the features go on top as one layer of ink.

`portraits.json` says, for each app, where things are. `head` and `face` are measured in 222nds of the
side of the cut-out, `regions` in pixels of a 1024 px cut-out and `no_ink` on the finished 512 tile.

  head      top of the head, chin, middle: places every figure at the same size and height
  face      centre and radius of the features, the only place where there is ink
  regions   rough outlines of the parts, drawn by hand; the borders move to the edges of the picture.
            Whatever no outline covers is the coat
  even      how much of the light and shade that crosses the whole face stays (default 0.62)
  steps     the grey levels that part the tones of a region, when the default ones do not suit it
  ink       how much darker than its surroundings a feature has to be (default 0.17; more is less ink)
  ink_min   the smallest mark of ink that stays, in pixels of 1024 (default 420)
  hair_gap  how far from the hair the ink stops, for sources with a shadow along the hairline
  no_ink    circles [x, y, radius] without ink: an ear, a cheek, a shadow at the edge of the face
  bust      where the shoulders start to run on to the border, when it is not the chin
  coarse    the source is an engraving or a cracked painting: smooth it more before tracing
  corners   the cut-out lost its lower corners to a rounded tile: fill them again
  shoulder  a polygon the source does not show, filled with one tone of the coat

Needs numpy, OpenCV and potracer (`pip install numpy opencv-python-headless potracer`).
"""

import argparse
import json
from pathlib import Path

import cv2
import numpy as np
import potrace

HERE = Path(__file__).parent
N = 1024
CELL = 222
# Later parts cover earlier ones, both in the outlines and in the finished drawing.
PARTS = ("cloth", "hair", "hat", "skin", "acc", "shirt", "beard")
SMOOTH = {"skin": 6, "cloth": 13, "hair": 6, "hat": 14, "acc": 8, "shirt": 8, "beard": 5}
STEPS = {
    "skin": (78, 150),
    "hair": (95, 178),
    "cloth": (120, 205),
    "hat": (110, 200),
    "acc": (110, 190),
    "shirt": (105,),
    "beard": (95, 180),
}
FINE = ("skin", "hair", "beard")


def ellipse(r):
    return cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (r, r))


def blur(x, w, s):
    """A blur that does not let what is outside `w` into it."""
    return cv2.GaussianBlur(x * w, (0, 0), s) / (cv2.GaussianBlur(w, (0, 0), s) + 1e-3)


def smooth(b, s):
    return cv2.GaussianBlur(b.astype(np.float32), (0, 0), s) > 0.5


def despeckle(b, area):
    """Give islands and holes smaller than `area` to what surrounds them."""
    b = b.astype(np.uint8)
    for v in (1, 0):
        n, labels, stats, _ = cv2.connectedComponentsWithStats((b == v).astype(np.uint8), connectivity=4)
        for j in range(1, n):
            if stats[j, 4] < area:
                b[labels == j] = 1 - v
    return b.astype(bool)


def fill_corners(grey, mask):
    """Carry the figure down into the corners a rounded tile cut away."""
    row, hole = mask[N - 235] > 128, np.zeros_like(mask)
    for y in range(N - 235, N):
        row = row | (mask[y] > 128)
        hole[y][row & (mask[y] <= 128)] = 255
        mask[y][row] = 255
    return cv2.inpaint(grey, cv2.dilate(hole, np.ones((9, 9))), 5, cv2.INPAINT_TELEA), mask


def shoulders(grey, mask, top):
    """Shoulders that widen down to the border, with no straight cut where the source ended."""
    for flip in (False, True):
        if flip:
            grey, mask = grey[:, ::-1].copy(), mask[:, ::-1].copy()
        edge = np.array([np.argmax(r > 128) if (r > 128).any() else N for r in mask]).astype(float)
        neck, x, new = edge[max(0, top - 40) : top + 40].max(), None, edge.copy()
        for y in range(top, N):
            if x is None:
                if edge[y] < neck - 70:
                    x = edge[y]
                continue
            x = min(edge[y], x - 0.42)
            new[y] = x
        for y in range(top, N):
            a, b = int(max(0, new[y])), int(edge[y])
            if a < b:
                mask[y, a : b + 3] = 255
                tone = np.median(grey[y, min(N - 1, b + 8) : min(N, b + 60)]) if b < N - 10 else 40
                grey[y, a : b + 3] = tone
        if flip:
            grey, mask = grey[:, ::-1].copy(), mask[:, ::-1].copy()
    return grey, mask


def outlines(p):
    """The hand-drawn regions as a map of parts."""
    labels = np.zeros((N, N), np.uint8)
    for i, part in enumerate(PARTS[1:], 2):
        for polygon in p["regions"].get(part, []):
            cv2.fillPoly(labels, [np.array(polygon, np.int32)], i)
    # Slivers between two outlines of the head belong to the nearest one, not to the coat.
    chin = int((p["head"][1] - 6) * N / CELL)
    far, near = cv2.distanceTransformWithLabels(
        (labels == 0).astype(np.uint8), cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL
    )
    ys, xs = np.where(labels > 0)
    owner = np.zeros(near.max() + 1, np.uint8)
    owner[near[ys, xs]] = labels[ys, xs]
    free = (labels == 0) & (np.arange(N)[:, None] < chin) & (far < 34)
    labels[free] = owner[near][free]
    labels[labels == 0] = 1
    return labels


def snap(labels, grey, coarse):
    """Move the borders between regions to the edges the picture has there."""
    r = 15 if coarse else 27
    soft = cv2.bilateralFilter(cv2.GaussianBlur(grey, (0, 0), 7 if coarse else 3), 15, 30, 9)
    seeds = np.zeros((N, N), np.int32)
    for v in np.unique(labels):
        area = labels == v
        core = cv2.erode(area.astype(np.uint8), ellipse(r))
        thin = area & (cv2.dilate(core, ellipse(r + 4)) == 0)
        seeds[(core | cv2.erode(thin.astype(np.uint8), ellipse(7))) > 0] = v
    out = cv2.watershed(cv2.cvtColor(soft, cv2.COLOR_GRAY2BGR), seeds)
    out = np.where(out < 1, 0, out).astype(np.uint8)
    out = np.where(out == 0, cv2.dilate(out, np.ones((5, 5))), out)
    values = np.unique(out)
    votes = [cv2.GaussianBlur((out == v).astype(np.float32), (0, 0), 5) for v in values]
    return values[np.argmax(np.stack(votes), 0)]


def place(cutout, p):
    """The figure and its parts at the size every icon shares."""
    grey, mask = cutout[..., 0].copy(), cutout[..., 3].copy()
    k = N / CELL
    if "shoulder" in p:
        added = np.zeros_like(mask)
        cv2.fillPoly(added, [(np.array(p["shoulder"]["points"]) * k).astype(np.int32)], 255)
        added[mask > 128] = 0
        mask[added > 0] = 255
        grey[added > 0] = p["shoulder"]["tone"]
    if p.get("corners"):
        grey, mask = fill_corners(grey, mask)
    top, chin, middle = (v * k for v in p["head"])
    side = min((chin - top) / 0.64, (N - top) / 0.925)
    x0, y0, z = middle - side / 2, top - 0.075 * side, N / side
    m = np.float32([[z, 0, -x0 * z], [0, z, -y0 * z]])
    grey = cv2.warpAffine(grey, m, (N, N), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_REPLICATE)
    mask = cv2.warpAffine(mask, m, (N, N), flags=cv2.INTER_CUBIC)
    labels = cv2.warpAffine(outlines(p), m, (N, N), flags=cv2.INTER_NEAREST, borderMode=cv2.BORDER_REPLICATE)
    start = int((p.get("bust", p["head"][1]) * k - y0) * z) - 60
    grey, mask = shoulders(grey, mask, start)
    figure = cv2.GaussianBlur(mask, (0, 0), 4) > 128
    _, islands, stats, _ = cv2.connectedComponentsWithStats(figure.astype(np.uint8))
    figure = despeckle(islands == 1 + np.argmax(stats[1:, 4]), 20000)
    fx, fy, fr = (v * k for v in p["face"])
    face = ((fx - x0) * z, (fy - y0) * z, fr * z)
    return grey.astype(np.float32), figure, snap(labels, grey, p.get("coarse", False)), face


def planes(grey, figure, labels, part, p):
    """A part's silhouette, then its lighter tones, each inside the one before."""
    core = despeckle((labels == PARTS.index(part) + 1) & figure, 1200) & figure
    if core.sum() < 1500:
        return None
    w, coarse, fine = core.astype(np.float32), p.get("coarse", False), part in FINE
    # Reaching under its neighbour, so that no background shows through the joint.
    area = cv2.dilate(core.astype(np.uint8), ellipse(9)).astype(bool) & figure
    y = blur(grey, w, SMOOTH[part] + (3 if coarse and fine else 0))
    y = cv2.bilateralFilter(y.astype(np.float32), 21, 26, 10)
    if part == "skin":
        low, even = blur(grey, w, 110), p.get("even", 0.62)
        y = (y - low) * (1.72 - even) + low * even + 35
    a, b = np.percentile(y[core], [4, 96])
    y = np.clip((y - a) / max(b - a, 24) * 255, 0, 255)
    out = [area]
    for step in p.get("steps", {}).get(part, STEPS[part]):
        tone = smooth(y > step, 5 if fine else 9) & out[-1]
        out.append(despeckle(tone, 900 if fine else 3500) & out[-1])
    return out


def ink(grey, figure, labels, face, p):
    """Eyes, nose and mouth: what is darker than its own surroundings inside the face."""
    x, y, r = face
    yy, xx = np.mgrid[:N, :N].astype(np.float32)
    near = np.clip((1.9 - np.hypot(xx - x, (yy - y) / 1.2) / r) * 1.6, 0, 1)
    skin = cv2.erode(((labels == PARTS.index("skin") + 1) & figure).astype(np.uint8), ellipse(5)) > 0
    hair = np.isin(labels, [PARTS.index("hair") + 1, PARTS.index("hat") + 1]).astype(np.uint8)
    skin &= cv2.dilate(hair, ellipse(p.get("hair_gap", 31))) == 0
    w, coarse, least = figure.astype(np.float32), p.get("coarse", False), p.get("ink_min", 420)
    fine, wide = blur(grey, w, 5 if coarse else 2.6), blur(grey, w, 26 if coarse else 24)
    b = smooth((wide - fine) / (wide + 28) * near > p.get("ink", 0.17), 2.4) & skin
    b = despeckle(b, least) & skin
    n, marks, stats, _ = cv2.connectedComponentsWithStats(b.astype(np.uint8))
    for j in range(1, n):
        if stats[j, 4] < least:
            b[marks == j] = False
    for cx, cy, cr in p.get("no_ink", ()):
        b &= np.hypot(xx - 2 * cx, yy - 2 * cy) > 2 * cr
    return b


def curves(b, tolerance=0.9, turd=60, scale=0.5):
    path = potrace.Bitmap(~np.pad(b, 2)).trace(turdsize=turd, alphamax=1.15, opticurve=True, opttolerance=tolerance)

    def at(q):
        return f"{(q.x-2)*scale:.1f} {(q.y-2)*scale:.1f}"

    out = []
    for c in path:
        out.append("M" + at(c.start_point))
        for s in c.segments:
            out.append(f"L{at(s.c)}L{at(s.end_point)}" if s.is_corner else f"C{at(s.c1)} {at(s.c2)} {at(s.end_point)}")
        out.append("Z")
    return "".join(out)


def trace(app, cutout):
    p = json.loads((HERE / "portraits.json").read_text("utf-8"))[app]
    grey, figure, labels, face = place(cutout, p)
    parts = []
    for part in PARTS:
        layers = planes(grey, figure, labels, part, p)
        if layers:
            parts.append([part, [curves(b) for b in layers if b.any()]])
    out = {"face": [round(float(v) / 2, 1) for v in face], "figure": curves(figure), "parts": parts}
    marks = ink(grey, figure, labels, face, p)
    if marks.any():
        out["ink"] = curves(marks, 0.7, 30)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("app")
    parser.add_argument("cutout", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    image = cv2.imread(str(args.cutout), cv2.IMREAD_UNCHANGED)
    if image is None or image.ndim != 3 or image.shape[2] != 4 or image.shape[0] != image.shape[1]:
        parser.error(f"{args.cutout} is not a square picture with a transparent background")
    if image.shape[0] != N:
        image = cv2.resize(image, (N, N), interpolation=cv2.INTER_AREA)
    out = args.out or HERE / "figures" / f"{args.app}.json"
    out.write_text(json.dumps(trace(args.app, image)), "utf-8")


if __name__ == "__main__":
    main()
