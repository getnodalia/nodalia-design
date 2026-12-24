#!/usr/bin/env python3
"""Put an app's icon in a repository: every file that holds the old one is written again.

  apply.py APP REPO [--old FILE] [--skip GLOB ...] [--dry-run]

The files are found by what they show, not by their name: each picture tracked by git is compared with
the old icon (`--old`, or the master the repository has now). A match keeps its path, its format, its
sizes and its geometry:

  square   full-bleed artwork with no corners, for tools that cut their own tile
  tile     full-bleed rounded tile (masters, .ico)
  apple    the tile at 824/1024 of the canvas (macOS)
  linux    Colloid's grid: 224 of 256, radius 51.5, soft shadow (hicolor, the Nodalix icon theme)

SVG files become the vector drawing itself. Needs Pillow, numpy and resvg_py.
"""

import argparse, fnmatch, io, re, struct, subprocess, sys
from pathlib import Path
import numpy as np
import resvg_py
from PIL import Image

IMAGES = {".png", ".ico", ".icns", ".svg", ".webp", ".rgba"}
LINUX_RX = 51.5 * 512 / 224
DRAWINGS = Path(__file__).resolve().parents[2] / "packages" / "app-icon" / "svg"
STYLE = "cara"
# An icon that is another app's with a mark on top: the drawing it takes, and the mark.
MARKS = {
    "lumbre-code": (
        "lumbre",
        '<rect x="306" y="306" width="172" height="172" rx="46" fill="#FFC93C" stroke="#3B0D05" stroke-width="14"/>'
        '<path d="M348 354 L388 392 L348 430 M402 430 H438" fill="none" stroke="#3B0D05" stroke-width="22" '
        'stroke-linecap="round" stroke-linejoin="round"/>',
    )
}


def svg(app, rx, square=False):
    """The official drawing with the corners asked for. Its corners and its rim are the only things
    in it that depend on the tile."""
    app, mark = MARKS.get(app, (app, ""))
    s = (DRAWINGS / STYLE / f"{app}.svg").read_text("utf-8").strip()
    s = s[: -len("</svg>")] + mark + "</svg>"
    s = s.replace('<rect width="512" height="512" rx="112"/>', f'<rect width="512" height="512" rx="{0 if square else rx}"/>')
    rim = re.search(r'<rect x="5" y="5" width="502" height="502" rx="107"[^>]*/>', s)
    if rim:
        s = s.replace(rim[0], "" if square else rim[0].replace('rx="107"', f'rx="{rx - 5}"'))
    return s


def inner(app, rx, square=False):
    """The drawing without its outer <svg> tag."""
    s = svg(app, rx, square)
    return s[s.index(">") + 1 : -len("</svg>")]


def document(app, kind, comment=""):
    note = f"<!-- {comment} -->" if comment else ""
    head = '<svg xmlns="http://www.w3.org/2000/svg" width="{0}" height="{0}" viewBox="0 0 {0} {0}">' + note
    if kind in ("tile", "square"):
        return head.format(512) + inner(app, 112, kind == "square") + "</svg>\n"
    if kind == "apple":
        return head.format(1024) + f'<g transform="translate(100 100) scale({824/512})">{inner(app, 112)}</g></svg>\n'
    # The shadow is a stack of rounded squares instead of a blur filter, which many viewers lack.
    # It adds up to Colloid's: 5 below, blur 3.5, opacity 0.144.
    shadow = "".join(
        f'<rect x="{16-g}" y="{21-g}" width="{224+2*g}" height="{224+2*g}" rx="{51.5+g}" fill="#000" fill-opacity="{o}"/>'
        for g, o in ((6, 0.008), (4.2, 0.016), (2.6, 0.022), (1.2, 0.026), (0, 0.026), (-1.4, 0.022), (-3, 0.02))
    )
    return (
        head.format(256) + shadow + f'<g transform="translate(16 16) scale(.4375)">{inner(app, LINUX_RX)}</g></svg>\n'
    )


def render(markup, n):
    return Image.open(io.BytesIO(bytes(resvg_py.svg_to_bytes(svg_string=markup, width=n, height=n)))).convert("RGBA")


def picture(app, kind, n):
    """`n` px, drawn at least four times larger and reduced, which keeps small sizes even."""
    big = max(n, min(1024, n * 4))
    im = render(document(app, kind), big)
    return im if big == n else im.resize((n, n), Image.LANCZOS)


def load(path):
    if path.suffix == ".svg":
        text = path.read_text("utf-8")
        return Image.open(io.BytesIO(bytes(resvg_py.svg_to_bytes(svg_string=text, width=512, height=512)))).convert(
            "RGBA"
        )
    if path.suffix == ".rgba":
        data = path.read_bytes()
        n = int((len(data) // 4) ** 0.5)
        return Image.frombytes("RGBA", (n, n), data[: n * n * 4]) if n * n * 4 == len(data) else None
    return Image.open(path).convert("RGBA")


def box(im):
    a = np.array(im)[..., 3] > 170
    ys, xs = np.where(a)
    return (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1) if len(xs) else None


def look(im):
    """The artwork alone, small, over mid grey."""
    b = box(im)
    if b is None:
        return None
    base = Image.new("RGBA", im.size, "#808080")
    base.alpha_composite(im)
    return np.array(base.crop(b).convert("RGB").resize((24, 24), Image.BOX), np.float32)[2:-2, 2:-2]


def kind_of(im, path):
    n = im.width
    a = np.array(im)[..., 3]
    if min(a[0, 0], a[0, -1], a[-1, 0], a[-1, -1]) > 250:
        return "square"
    if "hicolor" in path.parts or "dev.danielmiguelt" in path.name:
        return "linux" if (box(im)[2] - box(im)[0]) / n < 0.97 else "tile"
    r = (box(im)[2] - box(im)[0]) / n
    return min((("tile", 1.0), ("linux", 0.875), ("apple", 824 / 1024)), key=lambda k: abs(k[1] - r))[0]


def packbits(plane):
    """The run-length code of the raw icns types."""
    out, i, n = bytearray(), 0, len(plane)
    while i < n:
        run = 1
        while i + run < n and run < 130 and plane[i + run] == plane[i]:
            run += 1
        if run >= 3:
            out += bytes((run + 125, plane[i]))
            i += run
            continue
        j = i
        while j < n and j - i < 128 and not (j + 2 < n and plane[j] == plane[j + 1] == plane[j + 2]):
            j += 1
        out += bytes((j - i - 1,)) + bytes(plane[i:j])
        i = j
    return bytes(out)


ICNS = {
    "icp4": 16,
    "icp5": 32,
    "icp6": 64,
    "ic04": 16,
    "ic05": 32,
    "ic07": 128,
    "ic08": 256,
    "ic09": 512,
    "ic10": 1024,
    "ic11": 32,
    "ic12": 64,
    "ic13": 256,
    "ic14": 512,
}


def icns(app, kind):
    body = b""
    for name in ("ic04", "ic05", "ic11", "ic12", "ic07", "ic13", "ic08", "ic14", "ic09", "ic10"):
        im = picture(app, kind, ICNS[name])
        if name in ("ic04", "ic05"):
            r, g, b, a = (c.tobytes() for c in im.split())
            data = b"ARGB" + b"".join(packbits(c) for c in (a, r, g, b))
        else:
            data = png(im)
        body += name.encode() + struct.pack(">I", len(data) + 8) + data
    return b"icns" + struct.pack(">I", len(body) + 8) + body


def png(im, square=False):
    out = io.BytesIO()
    (im.convert("RGB") if square else im).save(out, "PNG", optimize=True)
    return out.getvalue()


def ico(app, kind, sizes):
    """Every size drawn for itself; Pillow would only reduce the largest."""
    pics = [(n, png(picture(app, kind, n))) for n in sorted(sizes)]
    # Sizes under 256 as bitmaps: old tools (and rc.exe) do not take PNG there.
    entries, data, at = b"", b"", 6 + 16 * len(pics)
    for n, body in pics:
        if n < 256:
            im = picture(app, kind, n)
            r, g, b, a = im.split()
            rows = Image.merge("RGBA", (b, g, r, a)).transpose(Image.FLIP_TOP_BOTTOM).tobytes()
            stride = (n + 31) // 32 * 4
            alpha = np.array(a)[::-1] < 128
            mask = b"".join(np.packbits(row).tobytes().ljust(stride, b"\0") for row in alpha)
            body = struct.pack("<IiiHHIIiiII", 40, n, 2 * n, 1, 32, 0, len(rows) + len(mask), 0, 0, 0, 0) + rows + mask
        entries += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(body), at)
        data += body
        at += len(body)
    return struct.pack("<HHH", 0, 1, len(pics)) + entries + data


def write(app, path, im, kind, comment):
    # A picture named .ico but stored as a plain PNG stays one: its reader expects that.
    ext = ".png" if path.read_bytes()[:8] == b"\x89PNG\r\n\x1a\n" else path.suffix
    if ext == ".svg":
        path.write_text(document(app, kind, comment), "utf-8")
    elif ext == ".ico":
        path.write_bytes(ico(app, kind, {s[0] for s in Image.open(path).info["sizes"]}))
    elif ext == ".icns":
        path.write_bytes(icns(app, kind))
    elif ext == ".rgba":
        path.write_bytes(picture(app, kind, im.width).tobytes())
    elif ext == ".webp":
        picture(app, kind, im.width).save(path, "WEBP", quality=92, method=6)
    else:
        old = Image.open(path).mode
        path.write_bytes(png(picture(app, kind, im.width), square=kind == "square" and old == "RGB"))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("app")
    p.add_argument("repo", type=Path)
    p.add_argument("--old", type=Path, required=True, help="a file with the icon the repository shows now")
    p.add_argument("--comment", default="Nodalia app icon, drawn by tools/app-icon in getnodalia/nodalia-design")
    p.add_argument("--skip", nargs="*", default=[], metavar="GLOB")
    p.add_argument("--only", nargs="*", default=["*"], metavar="GLOB")
    p.add_argument(
        "--as", dest="grids", nargs="*", default=[], metavar="GLOB=GRID", help="a grid other than the old one"
    )
    p.add_argument("--near", type=float, default=26.0, help="how different a match may be (mean of 255)")
    p.add_argument("--dry-run", action="store_true")
    o = p.parse_args()
    ref = look(load(o.old))
    files = subprocess.run(
        ["git", "-C", str(o.repo), "ls-files", "-z"], capture_output=True, text=True, check=True
    ).stdout.split("\0")
    done = 0
    for f in files:
        path = o.repo / f
        if (
            path.suffix not in IMAGES
            or not any(fnmatch.fnmatch(f, s) for s in o.only)
            or any(fnmatch.fnmatch(f, s) for s in o.skip)
            or path.is_symlink()
        ):
            continue
        try:
            im = load(path)
        except Exception:
            continue
        if im is None or im.width != im.height:
            continue
        seen = look(im)
        if seen is None:
            continue
        gap = float(np.abs(seen - ref).mean())
        if gap > o.near:
            if gap < o.near * 1.6:
                print(f"  near  {gap:5.1f} {f}")
            continue
        # Windows draws no margin or shadow around its icons.
        kind = "tile" if path.suffix == ".ico" else kind_of(im, path)
        for rule in o.grids:
            glob, _, grid = rule.rpartition("=")
            kind = grid if fnmatch.fnmatch(f, glob) else kind
        print(f"  {kind:6} {gap:5.1f} {im.width:5} {f}")
        if not o.dry_run:
            write(o.app, path, im, kind, o.comment)
        done += 1
    print(f"{o.app}: {done} files")


if __name__ == "__main__":
    sys.exit(main())
