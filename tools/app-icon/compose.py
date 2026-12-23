"""The Nodalia app icons as vector drawings: `svg(app, rx)` returns one on a 512 square.

Every icon is a historical figure in flat colours over one big drawing of its own trade. Skin, hair and
clothes never share a colour, and the features are a layer of ink on top, so a face reads at any size.
The suite decides the rest, so that it shows at a glance:

  Creator      full colour, natural skin, one big shape that fills the tile
  Office       the app's colour, a white document behind the figure, one ink
  Engineering  graphite with a drafting grid and one luminous shape
  Enterprise   one deep hue with strong contrast, tone on tone
  Day to day   a strong colour and the thing the person is known for

`figures/<app>.json` holds the pieces of the portrait (silhouette, parts from dark to light, ink), traced
by `trace.py` from the public-domain picture named in docs/iconography.md.
"""

import json
import math
import random
from pathlib import Path

HERE = Path(__file__).parent
W = "#FFFFFF"


def h(s):
    return [int(s.lstrip("#")[i : i + 2], 16) for i in (0, 2, 4)]


def mix(a, b, t):
    return "#%02X%02X%02X" % tuple(round(x * (1 - t) + y * t) for x, y in zip(h(a), h(b)))


def line(d, c, w, x=""):
    return f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round" {x}/>'


def fill(d, c, x=""):
    return f'<path d="{d}" fill="{c}" {x}/>'


def disc(x, y, r, c):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>'


def ring(x, y, r, c, w, e=""):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="{c}" stroke-width="{w}" {e}/>'


def bar(x, y, w, hh, r, c, e=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{hh}" rx="{r}" fill="{c}" {e}/>'


def at(cx, cy, r, t):
    t = math.radians(t)
    return cx + r * math.cos(t), cy + r * math.sin(t)


def star(cx, cy, R, r, n, rot=0):
    return (
        "M"
        + "L".join("%.1f %.1f" % at(cx, cy, R if i % 2 == 0 else r, 180 * i / n - 90 + rot) for i in range(2 * n))
        + "Z"
    )


SK = ("#D97E55", "#F7B68B", "#FFE6CB")
# Creator
CR = dict(
    lienzo=(
        "#F2405F",
        dict(hair=("#260D2B", "#52204D", "#7D3866"), cloth=("#2A1145", "#43206B", "#5E3390"), ink="#5A1836"),
    ),
    pluma=(
        "#FF6A1A",
        dict(hair=("#3B1518", "#6E2A1E", "#A04A26"), cloth=("#0E3947", "#17586A", "#2A7D8C"), ink="#5E1F17"),
    ),
    toma=(
        "#C6148F",
        dict(
            hair=("#1D0B38", "#42186A", "#6E2E93"),
            cloth=("#231052", "#3B1F86", "#5A38B8"),
            acc=("#7D0F5E", "#E83FA9", "#FF86CC"),
            ink="#4A1040",
        ),
    ),
    luz=(
        "#FFA91F",
        dict(hair=("#4A2620", "#84492E", "#C28352"), cloth=("#241A47", "#3C2C70", "#5A459A"), ink="#54201A"),
    ),
    pulso=(
        "#5FB31B",
        dict(
            hair=("#9CB79B", "#DCE9D2", "#FFFFFF"),
            beard=("#8FAF92", "#DCE9D2", "#FFFFFF"),
            cloth=("#0D3338", "#155158", "#237479"),
            ink="#4A2318",
        ),
    ),
    pliego=(
        "#3652F0",
        dict(hair=("#3A1B33", "#6B3550", "#9C5868"), cloth=("#141850", "#25308F", "#3E4DC4"), ink="#54202A"),
    ),
    trama=(
        "#7422D0",
        dict(
            hair=("#2A0F45", "#5A2A78", "#8E56A8"),
            cloth=("#1D0A48", "#341577", "#5327A8"),
            acc=("#E08A12", "#FFC02E", "#FFE07A"),
            ink="#4C1838",
        ),
    ),
    anima=(
        "#4A33D6",
        dict(
            hair=("#1A0F3E", "#3C2570", "#62409A"),
            cloth=("#17104F", "#2A1F86", "#4636BE"),
            acc=("#D93B4F", "#FF6A5E", "#FFA08C"),
            ink="#4A1A38",
        ),
    ),
    orbe=(
        "#E9A70C",
        dict(
            hair=("#26122E", "#4E2A4C", "#7C4C66"),
            cloth=("#2A1638", "#452758", "#66407E"),
            acc=("#B4341E", "#E8562C", "#FF8A5C"),
            ink="#532016",
        ),
    ),
    relieve=(
        "#C04E1C",
        dict(hair=("#2B1420", "#54283A", "#84485A"), cloth=("#3A1026", "#6A1F3A", "#94364C"), ink="#551C16"),
    ),
)


def stroke(x0, x1, y, h, c, seed, n=11):
    # one loaded brush stroke: straight edges, bristles running dry at both ends
    r = random.Random(seed)
    t = h / n
    L = [x0 + r.uniform(-34, 34) for _ in range(n)]
    R = [x1 + r.uniform(-52, 46) for _ in range(n)]
    p = []
    for i in range(n):
        p += [(R[i], y + i * t), (R[i] + 7, y + (i + 0.5) * t), (R[i], y + (i + 0.86) * t)]
    for i in reversed(range(n)):
        p += [(L[i], y + (i + 0.86) * t), (L[i] - 7, y + (i + 0.5) * t), (L[i], y + i * t)]
    return fill("M" + "L".join("%.0f %.1f" % q for q in p) + "Z", c)


def m_lienzo(c):
    y, t, p, k = "#FFC22E", "#14B8AE", "#FFF0D8", "#A8124A"
    o = (
        '<g transform="rotate(-24 256 256)">'
        + stroke(-40, 470, -74, 74, k, 3)
        + stroke(20, 600, 14, 112, y, 5)
        + stroke(-90, 560, 142, 96, t, 8)
        + stroke(30, 620, 254, 104, p, 2)
        + stroke(-90, 520, 374, 110, y, 9)
    )
    o += "".join(
        bar(x, v, w, h_, h_ / 2, q)
        for x, v, w, h_, q in (
            (70, 42, 470, 5, "#E89A12"),
            (120, 92, 440, 7, "#FFDA78"),
            (-60, 166, 560, 6, "#0C958D"),
            (-20, 212, 500, 5, "#5AD6CC"),
            (90, 284, 460, 6, "#F2D2A4"),
        )
    )
    return o + "</g>"


def m_pluma(c):
    y = "#FFC52F"
    k = "#9E2C12"
    return (
        fill("M-20 540C-20 60 130 56 256 56C392 56 532 60 532 540Z", y)
        + fill("M70 540C70 190 160 150 256 150C352 150 442 190 442 540Z", mix(y, c, 0.55))
        + line("M-20 540C-20 60 130 56 256 56C392 56 532 60 532 540", k, 10)
        + line("M46 56L466 56", W, 7)
        + "".join(bar(x - 19, 37, 38, 38, 7, W) + bar(x - 10, 46, 20, 20, 3, k) for x in (256,))
        + "".join(disc(x, 56, 20, W) + disc(x, 56, 10, k) for x in (46, 466))
        + line("M22 300L-20 190M490 300L532 190", W, 7)
        + bar(4, 282, 36, 36, 7, W)
        + bar(472, 282, 36, 36, 7, W)
    )


def m_toma(c):
    y = "#FFD34D"
    return (
        disc(256, 240, 262, mix(c, "#4A0E7A", 0.45))
        + disc(262, 226, 204, y)
        + fill("M262 22A204 204 0 0 0 262 430A230 230 0 0 1 262 22Z", mix(y, "#F08A2C", 0.4))
        + "".join(
            disc(x, y_, r, mix(y, "#E8862C", 0.55))
            for x, y_, r in (
                (418, 150, 26),
                (444, 232, 14),
                (398, 318, 24),
                (110, 196, 20),
                (132, 292, 13),
                (352, 66, 15),
            )
        )
        + "".join(
            fill(star(x, y_, r, r * 0.32, 4), W)
            for x, y_, r in ((52, 74, 26), (470, 52, 20), (34, 238, 12), (488, 372, 16), (120, 30, 11))
        )
    )


def m_luz(c):
    o = disc(256, 232, 420, "#FF9512")
    cols = ("#FFC238", "#FFE27C", "#FFB01F", "#FFD65A", "#FF9D14", "#FFE99A", "#FFBA2B", "#FF8A0F")
    n = 8
    for i in range(n):
        a = 360 * i / n - 10
        p = [
            at(256, 236, 150, a),
            at(256, 236, 150, a + 360 / n),
            at(256, 236, 560, a + 360 / n + 38),
            at(256, 236, 560, a + 38 - 4),
        ]
        o += fill("M" + "L".join("%.1f %.1f" % q for q in p) + "Z", cols[i])
    return o + fill(
        "M" + "L".join("%.1f %.1f" % at(256, 236, 152, 360 * i / n - 10) for i in range(n)) + "Z", "#FFF3C4"
    )


def m_pulso(c, fig=""):
    return "".join(
        f'<g transform="translate({x} {y}) "><path d="{fig}" fill="{q}" fill-rule="evenodd"/></g>'
        for x, y, q in ((-196, 26, "#79C92B"), (-134, 17, "#9ADC45"), (-70, 8, "#C6F06E"))
    ) + "".join(bar(x, -10, w, 540, 0, "#4C9A12") for x, w in ((470, 60), (424, 20), (392, 9)))


def m_pliego(c):
    a, b, s = "#FFF1E2", "#FF8763", "#E8623F"
    o = ""
    X = (-10, 123, 256, 389, 522)
    T = (96, 30, 96, 30, 96)
    for i in range(4):
        q = a if i % 2 == 0 else b
        o += fill(f"M{X[i]} {T[i]}L{X[i+1]} {T[i+1]}L{X[i+1]} 540L{X[i]} 540Z", q)
        for k in range(8):
            y0 = T[i] + 44 + k * 44
            y1 = T[i + 1] + 44 + k * 44
            m = 0.16
            f = 0.84 if k % 4 else 0.6
            xa, xb = X[i] + 133 * m, X[i] + 133 * f
            ya = y0 + (y1 - y0) * m
            yb = y0 + (y1 - y0) * f
            o += line(f"M{xa:.0f} {ya:.0f}L{xb:.0f} {yb:.0f}", b if i % 2 == 0 else mix(a, b, 0.25), 12)
    return o


def m_trama(c):
    # Jacquard cards, the ones Babbage fed his engine with
    p, k = "#FF6FB3", "#4C119A"
    o = ""
    rows = ("1011011", "0110101", "1101110", "1010011", "0111001", "1100110")
    for j, (y, col) in enumerate(((-34, p), (132, "#FF9CCB"), (298, p), (464, "#FF9CCB"))):
        o += bar(18, y, 476, 150, 14, col)
        for r in range(2):
            for i in range(7):
                on = rows[(j * 2 + r) % 6][i] == "1"
                o += disc(66 + i * 63.4, y + 46 + r * 58, 18, k if on else mix(col, W, 0.35))
        if j:
            o += "".join(line(f"M{x} {y-26}L{x} {y+10}", "#FFC02E", 11) for x in (44, 468))
    return o


def m_anima(c):
    def sheet(r, x, col, hole):
        return (
            f'<g transform="translate({x} 0) rotate({r} 256 520)">'
            + bar(74, 46, 364, 440, 26, col)
            + "".join(bar(94 + i * 56.5, 62, 30, 24, 7, hole) for i in range(6))
            + "</g>"
        )

    d = "#2B1C9E"
    return (
        sheet(-30, -40, "#7C68F2", d)
        + sheet(-15, -24, "#FF6A5E", d)
        + sheet(16, 26, "#FFA726", d)
        + sheet(0, 0, "#FFE39B", d)
    )


def m_orbe(c):
    y, k = "#FFF0B8", "#C2461A"
    cid = "orbe-ball"
    return (
        disc(256, 226, 290, mix(c, "#FFD45A", 0.5))
        + f'<clipPath id="{cid}"><circle cx="256" cy="226" r="196"/></clipPath>'
        + f'<g clip-path="url(#{cid})">'
        + disc(256, 226, 200, "#F2702A")
        + line("M20 130C140 176 330 170 500 96", "#FF9A4A", 44)
        + line("M10 236C160 282 350 268 520 190", "#D84F1C", 34)
        + line("M20 330C160 372 350 362 500 292", "#FF9A4A", 40)
        + "</g>"
        + f'<ellipse cx="256" cy="236" rx="300" ry="82" fill="none" stroke="{W}" stroke-width="20" transform="rotate(-22 256 236)"/>'
        + disc(452, 86, 34, "#2A1638")
        + disc(442, 76, 12, "#66407E")
        + disc(56, 66, 9, W)
        + disc(100, 34, 6, W)
    )


def m_relieve(c):
    a, b, d = "#FFF3E2", "#F2C89E", "#DE9A66"
    return (
        fill("M256 -40L500 84L256 208L12 84Z", a)
        + fill("M12 84L256 208L256 560L12 440Z", b)
        + fill("M500 84L256 208L256 560L500 440Z", d)
        + "".join(
            line(p, q, 8)
            for p, q in (
                ("M40 150L112 186", a),
                ("M40 214L82 235", a),
                ("M470 160L400 196", mix(d, "#9A4A1E", 0.4)),
                ("M470 226L428 248", mix(d, "#9A4A1E", 0.4)),
            )
        )
    )


# Office
OF = dict(letra="#1677D9", celdas="#12934A", lamina="#D12C5B", papel="#4F6A94")


def m_letra(d):
    p, l = mix(d, W, 0.86), mix(d, W, 0.5)
    return (
        bar(46, 34, 420, 540, 22, p)
        + bar(76, 66, 96, 96, 14, d)
        + line("M100 142L124 84L148 142M109 122L139 122", W, 11)
        + "".join(
            bar(x, y, w, 16, 8, l)
            for x, y, w in (
                (196, 72, 240),
                (196, 108, 240),
                (196, 144, 190),
                (76, 186, 360),
                (76, 222, 360),
                (76, 258, 360),
                (76, 294, 360),
                (76, 330, 360),
                (76, 366, 360),
            )
        )
    )


def m_celdas(d):
    p = mix(d, W, 0.86)
    o = bar(20, 30, 472, 560, 26, mix(d, W, 0.55))
    for i in range(4):
        for j in range(6):
            q = mix(d, "#06301B", 0.35) if j == 0 else (mix(d, W, 0.34) if i == 0 else p)
            if (i, j) == (3, 2):
                q = "#FFC933"
            o += bar(34 + i * 113, 44 + j * 76, 105, 68, 8, q)
    return o + bar(369, 192, 113, 76, 10, "none", f'stroke="{W}" stroke-width="9"')


def m_lamina(d):
    p = mix(d, W, 0.88)
    k = mix(d, "#2A0716", 0.45)
    return (
        bar(18, 40, 476, 344, 24, p)
        + line("M150 384L96 540M362 384L416 540M256 384L256 540", k, 18)
        + disc(108, 142, 62, mix(d, W, 0.42))
        + fill("M108 142L108 80A62 62 0 0 1 164 169Z", d)
        + "".join(
            bar(x, y, 40, 340 - y, 9, q) for x, y, q in ((364, 236, mix(d, W, 0.55)), (412, 170, d), (412, 170, d))
        )
        + bar(364, 92, 92, 18, 9, mix(d, W, 0.5))
        + bar(364, 124, 60, 18, 9, mix(d, W, 0.66))
        + bar(48, 244, 112, 18, 9, mix(d, W, 0.5))
        + bar(48, 278, 76, 18, 9, mix(d, W, 0.66))
    )


def m_papel(d):
    a = mix(d, W, 0.45)
    b = mix(d, W, 0.68)
    p = mix(d, W, 0.9)
    return (
        f'<g transform="rotate(12 256 500)">'
        + bar(74, 26, 388, 560, 24, a)
        + "</g>"
        + f'<g transform="rotate(5 256 500)">'
        + bar(66, 30, 388, 560, 24, b)
        + "</g>"
        + fill("M72 40L346 40L440 134L440 560L48 560L48 64A24 24 0 0 1 72 40Z", p)
        + fill("M346 40L440 134L370 134A24 24 0 0 1 346 110Z", "#E5484D")
        + "".join(
            bar(76, y, w, 15, 7.5, mix(d, W, 0.62))
            for y, w in ((84, 210), (120, 250), (156, 330), (192, 330), (228, 330), (264, 330), (300, 330), (336, 330))
        )
    )


# Engineering
EN = dict(torno="#F2C230", forja="#FF7E2E", vortia="#2F8FFF", circuito="#F0714C", abaco="#F0489F", codigo="#12C9A2")
# The graphite of the Engineering suite.
G0 = "#1B2230"


def gear(cx, cy, R, r, n, wd=0.5):
    p = []
    for i in range(n):
        s = 360 / n
        a = i * s
        for q, t in ((r, a - s * 0.30), (R, a - s * 0.19), (R, a + s * 0.19), (r, a + s * 0.30)):
            p.append("%.1f %.1f" % at(cx, cy, q, t))
    return "M" + "L".join(p) + "Z"


def m_torno(d):
    k = mix(d, G0, 0.55)
    return (
        fill(gear(256, 232, 262, 218, 16), d)
        + disc(256, 232, 186, G0)
        + disc(256, 232, 176, mix(d, G0, 0.72))
        + "".join(ring(256, 232, r, k, 4) for r in (158, 140))
        + line("M-10 232L522 232M256 -20L256 90", mix(d, W, 0.55), 4, 'stroke-dasharray="30 12 5 12"')
    )


def m_forja(d):
    k = mix(d, G0, 0.45)
    o = fill(
        "M-30 540C60 330 150 160 206 -20L306 -20C362 160 452 330 542 540L452 540C400 380 340 262 256 262C172 262 112 380 60 540Z",
        mix(d, G0, 0.62),
    )
    o += line("M-30 540C60 330 150 160 206 -20M306 -20C362 160 452 330 542 540", d, 20) + line(
        "M60 540C112 380 172 250 256 250C340 250 400 380 452 540", d, 14
    )
    Y = (
        (-10, 203, 309),
        (70, 180, 332),
        (150, 150, 362),
        (230, 115, 397),
        (310, 76, 436),
        (390, 34, 478),
        (470, -6, 518),
    )
    I = (256, 256, 256, 232, 158, 112, 82)
    for n in range(len(Y) - 1):
        (y, a, b), (z, e, f) = Y[n], Y[n + 1]
        o += line(f"M{a} {y}L{b} {y}" if n < 4 else f"M{a} {y}L{I[n]} {y}M{512-I[n]} {y}L{b} {y}", d, 9)
        if n < 3:
            o += line(f"M{a} {y}L256 {z}L{b} {y}M{e} {z}L256 {y}L{f} {z}", k, 7)
        else:
            o += line(f"M{a} {y}L{I[n+1]} {z}M{I[n]} {y}L{e} {z}M{b} {y}L{512-I[n+1]} {z}M{512-I[n]} {y}L{f} {z}", k, 7)
    return o


def m_vortia(d):
    c = (mix(d, G0, 0.55), mix(d, G0, 0.25), d, mix(d, "#6FE3FF", 0.55), mix(d, "#B8F5FF", 0.8))
    o = ""
    for i, (q, w) in enumerate(((c[4], 15), (c[3], 17), (c[2], 19), (c[1], 21), (c[0], 23))):
        y = 30 + i * 62
        t = -34 + i * 30
        r = 60 + i * 20
        o += line(
            f"M-20 {y+18}C{90-i*14} {y+18} {120-i*18} {t} 256 {t}C{392+i*18} {t} {422+i*14} {y+18} 532 {y+18}", q, w
        )
    return (
        o
        + line("M-20 392C26 392 66 372 60 334C54 300 8 306 14 336", c[3], 14)
        + line("M532 392C486 392 446 372 452 334C458 300 504 306 498 336", c[3], 14)
    )


def m_circuito(d):
    k = mix(d, G0, 0.5)
    o = ""
    P = (
        ("M-20 60L70 60L116 14L116 -20", d),
        ("M-20 120L96 120L150 66L330 66L376 20L376 -20", d),
        ("M-20 184L52 184L84 216L84 330L-20 330", k),
        ("M532 100L462 100L412 150L412 236", d),
        ("M532 40L440 40L404 76", k),
        ("M532 176L474 176L474 300L532 300", k),
        ("M-20 400L60 400L100 360L100 260", d),
        ("M532 372L452 372L426 346L426 290", d),
    )
    for p, c in P:
        o += line(p, c, 17)
    for x, y, c in (
        (150, 66, d),
        (412, 236, d),
        (84, 216, k),
        (404, 76, k),
        (100, 260, d),
        (426, 290, d),
        (256, 66, d),
        (474, 176, k),
        (36, 60, d),
    ):
        o += disc(x, y, 23, c) + disc(x, y, 10, G0)
    return (
        o
        + bar(196, 2, 120, 40, 8, k)
        + "".join(line(f"M{x} -8L{x} 2M{x} 42L{x} 58", k, 8) for x in (216, 243, 270, 297))
    )


def m_abaco(d):
    f = lambda x: 440 - 410 * math.exp(-(((x - 256) / 118) ** 2) / 1.0)
    o = "".join(
        bar(x, f(x + 18), 32, 560, 4, mix(d, G0, 0.68 if n % 2 else 0.56)) for n, x in enumerate(range(-6, 520, 37))
    )
    pts = "L".join(f"{x} {f(x):.1f}" for x in range(-20, 540, 8))
    return (
        o
        + line("M" + pts, d, 20)
        + line("M-10 440L522 440", mix(d, W, 0.35), 7)
        + disc(256, 30, 20, W)
        + disc(256, 30, 9, d)
    )


def m_codigo(d):
    k = mix(d, G0, 0.55)
    o = ""
    br = "M{0} 44C{1} 44 {2} 62 {2} 110L{2} 178C{2} 214 {3} 232 {4} 236C{3} 240 {2} 258 {2} 294L{2} 362C{2} 410 {1} 428 {0} 428"
    o += line(br.format(150, 96, 92, 70, 30), d, 32) + line(br.format(362, 416, 420, 442, 482), d, 32)
    for y, x, w, q in (
        (60, 172, 70, k),
        (60, 254, 90, mix(d, W, 0.55)),
        (96, 150, 46, d),
        (96, 316, 50, k),
        (20, 190, 130, k),
    ):
        o += bar(x, y, w, 18, 9, q)
    return o


# Enterprise
ET = dict(agora="#0FA3AD", hito="#16B36B")


def m_agora(d):
    b = mix(d, "#03131C", 0.62)
    p = mix(d, W, 0.62)
    return (
        fill("M250 -40H480A60 60 0 0 1 540 20V330L462 262H250A60 60 0 0 1 190 202V20A60 60 0 0 1 250 -40Z", d)
        + fill(
            "M54 62H270A54 54 0 0 1 324 116V256A54 54 0 0 1 270 310H112L30 382V306A54 54 0 0 1 0 256V116A54 54 0 0 1 54 62Z",
            p,
        )
        + "".join(bar(x, y, w, 22, 11, W) for x, y, w in ((372, 52, 96), (396, 96, 72), (388, 140, 80)))
        + "".join(bar(x, y, w, 22, 11, mix(d, b, 0.25)) for x, y, w in ((34, 112, 96), (34, 156, 70), (34, 200, 84)))
    )


def m_hito(d):
    b = mix(d, "#03131C", 0.62)
    l = mix(d, W, 0.5)
    o = "".join(bar(x, -10, 3, 540, 0, mix(d, b, 0.6)) for x in range(40, 512, 72))
    for y, x, w, q in (
        (22, -30, 180, mix(d, b, 0.35)),
        (86, 20, 220, d),
        (150, -30, 150, l),
        (214, -30, 190, mix(d, b, 0.35)),
        (278, 20, 130, d),
        (342, -30, 120, l),
        (150, 360, 190, mix(d, b, 0.35)),
        (214, 330, 120, d),
        (278, 372, 180, l),
        (342, 340, 200, mix(d, b, 0.35)),
    ):
        o += bar(x, y, w, 46, 23, q)
    return (
        o
        + line("M424 60L424 150", W, 6)
        + f'<rect x="386" y="22" width="76" height="76" rx="14" fill="#FFD04A" transform="rotate(45 424 60)"/>'
    )


# Day to day
DA = dict(vinilo="#7B4BFF", buzon="#F0402F", brujula="#0E93BE", lumbre="#FF6A13")


def m_vinilo(c):
    k = "#160C38"
    return (
        disc(256, 236, 252, k)
        + "".join(ring(256, 236, r, mix(k, c, 0.45), 4) for r in (232, 214, 196, 178))
        + "".join(
            line(
                f"M{at(256,236,r,a)[0]:.1f} {at(256,236,r,a)[1]:.1f}A{r} {r} 0 0 1 {at(256,236,r,a+34)[0]:.1f} {at(256,236,r,a+34)[1]:.1f}",
                mix(c, W, 0.45),
                7,
            )
            for r, a in ((223, -62), (205, -58), (187, -54), (223, 150), (205, 154))
        )
        + disc(256, 236, 150, "#FF7A3D")
        + disc(256, 236, 134, "#FFB13D")
    )


def m_buzon(c):
    d = "#FFF4E6"
    o = bar(34, 24, 444, 560, 4, d)
    for i in range(15):
        o += disc(34, 44 + i * 38, 12, c) + disc(478, 44 + i * 38, 12, c)
    for i in range(12):
        o += disc(47 + i * 38, 24, 12, c)
    return (
        o
        + bar(62, 54, 388, 500, 4, "#1C3F94")
        + "".join(line(f"M62 {y}H450", "#2A54B8", 7) for y in range(76, 400, 24))
        + bar(82, 74, 64, 40, 6, d)
        + line("M100 94H128", c, 9)
    )


def m_brujula(c):
    s = "#FFE7AE"
    k = "#0A4A73"
    return (
        disc(256, 232, 246, k)
        + ring(256, 232, 226, s, 7)
        + "".join(
            line("M%.1f %.1fL%.1f %.1f" % (*at(256, 232, 212, a), *at(256, 232, 196, a)), s, 6)
            for a in range(0, 360, 15)
        )
        + fill(star(256, 232, 178, 70, 4, 45), mix(k, c, 0.6))
        + "".join(
            fill("M256 232L%.1f %.1fL%.1f %.1fZ" % (*at(256, 232, 62, a - 45), *at(256, 232, 238, a)), s)
            + fill("M256 232L%.1f %.1fL%.1f %.1fZ" % (*at(256, 232, 62, a + 45), *at(256, 232, 238, a)), "#F0522E")
            for a in (-90, 0, 90, 180)
        )
    )


def m_lumbre(c):
    f = "M256 {t}C{a} {m} {b} {n} {b} 360C{b} 470 {e} 560 256 560C{g} 560 {i} 470 {i} 360C{i} 300 {j} 262 {k} 214C{l} 250 {o} 262 {o} 262C{o} 170 256 120 256 {t}Z"
    o = fill(
        "M286 -30C300 90 500 150 500 350C500 470 400 580 256 580C112 580 12 470 12 350C12 250 70 190 104 104C132 140 150 160 156 190C190 130 250 70 286 -30Z",
        "#FFA01F",
    )
    return (
        disc(256, 300, 380, "#F2500A")
        + o
        + fill(
            "M280 70C292 160 432 210 432 368C432 470 356 560 256 560C156 560 80 470 80 368C80 300 118 250 140 196C160 220 172 236 176 258C206 210 262 160 280 70Z",
            "#FFD23F",
        )
        + fill(
            "M270 170C280 240 372 270 372 384C372 470 320 540 256 540C192 540 140 470 140 384C140 300 250 260 270 170Z",
            "#FFF0AE",
        )
    )


def palette(a):
    """The suite, the tile's colour and the colours of each part, from dark to light."""
    ink0 = "#0A0F24"
    if a in CR:
        c, p = CR[a]
        q = dict(skin=SK, shirt=("#D9CFE0", "#FFFFFF"))
        q.update(p)
        q.setdefault("beard", q["hair"])
        return "creator", c, q
    if a in OF:
        d = OF[a]
        dk = mix(d, ink0, 0.78)
        q = dict(
            skin=(mix(d, W, 0.42), mix(d, W, 0.74), W),
            hair=(dk, mix(d, ink0, 0.55), mix(d, ink0, 0.25)),
            cloth=(dk, mix(d, ink0, 0.6), mix(d, ink0, 0.36)),
            shirt=(mix(d, W, 0.62), W),
            ink=dk,
        )
        q["beard"] = q["hat"] = q["hair"]
        if a == "lamina":
            q["cloth"] = (mix(d, W, 0.30), mix(d, W, 0.62), mix(d, W, 0.86))
        return "office", d, q
    if a in EN:
        d = EN[a]
        dk = mix(d, "#0B0E18", 0.80)
        q = dict(
            skin=(mix(d, "#0B0E18", 0.12), mix(d, W, 0.45), mix(d, W, 0.86)),
            hair=(dk, mix(d, "#0B0E18", 0.6), mix(d, "#0B0E18", 0.38)),
            cloth=(mix(d, "#0B0E18", 0.74), mix(d, "#0B0E18", 0.56), mix(d, "#0B0E18", 0.38)),
            shirt=(mix(d, W, 0.6), W),
            acc=(mix(d, "#0B0E18", 0.3), d, mix(d, W, 0.35)),
            ink=dk,
        )
        q["beard"] = q["hat"] = q["hair"]
        if a == "vortia":
            q["hair"] = (mix(d, "#0B0E18", 0.1), mix(d, W, 0.58), W)
        return "engineering", G0, q
    if a in ET:
        d = ET[a]
        b = mix(d, "#03131C", 0.62)
        dk = mix(d, "#020E15", 0.86)
        q = dict(
            skin=(mix(d, W, 0.25), mix(d, W, 0.62), mix(d, W, 0.92)),
            hair=(dk, mix(d, "#020E15", 0.66), mix(d, "#020E15", 0.42)),
            cloth=(dk, mix(d, "#020E15", 0.74), mix(d, "#020E15", 0.58)),
            shirt=(mix(d, W, 0.6), W),
            ink=dk,
        )
        q["beard"] = q["hair"]
        if a == "agora":
            q["hair"] = q["beard"] = (mix(d, W, 0.35), mix(d, W, 0.78), W)
        return "enterprise", b, q
    c = DA[a]
    dk = mix(c, "#0E0720", 0.84)
    q = dict(
        skin=(mix(c, "#FFE9D6", 0.38), mix(c, "#FFE9D6", 0.72), "#FFF6EA"),
        hair=(dk, mix(c, "#0E0720", 0.62), mix(c, "#0E0720", 0.32)),
        cloth=(dk, mix(c, "#0E0720", 0.68), mix(c, "#0E0720", 0.48)),
        shirt=(mix(c, W, 0.7), W),
        acc=("#C93A1E", "#FF6B3D", "#FFA36B"),
        ink=dk,
    )
    q["beard"] = q["hat"] = q["hair"]
    if a == "buzon":
        q["hair"] = (mix(c, W, 0.45), "#F3E4DC", "#FFFFFF")
        q["cloth"] = ("#14122E", "#232048", "#383466")
        q["ink"] = "#3A0F1C"
    if a == "brujula":
        q["hat"] = ("#0B2238", "#143B57", "#215A7A")
        q["cloth"] = ("#0B2238", "#A83219", "#E8562F")
    if a == "lumbre":
        q["beard"] = ("#7A3A22", "#C98B66", "#F6DCC4")
    return "daily", c, q


MOTIFS = {n[2:]: f for n, f in globals().items() if n.startswith("m_")}


def code_mark(c):
    """Lumbre Código, the command line of Lumbre: a prompt in the corner."""
    return bar(318, 318, 166, 166, 42, "#FFD23F") + line(
        "M362 368L396 401L362 434M412 434L442 434", mix(c, "#0E0720", 0.84), 19
    )


# Icons that are another app's with a mark on top.
MARKS = {"lumbre-code": ("lumbre", code_mark)}


def svg(a, rx=112, square=False):
    a, mark = MARKS.get(a, (a, None))
    suite, tile, colours = palette(a)
    j = json.loads((HERE / "figures" / f"{a}.json").read_text("utf-8"))
    accent = OF.get(a) or EN.get(a) or ET.get(a) or tile
    o = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><defs><clipPath id="{a}-tile"><rect width="512" height="512" rx="{0 if square else rx}"/></clipPath></defs><g clip-path="url(#{a}-tile)"><rect width="512" height="512" fill="{tile}"/>'
    if suite == "engineering":
        o += line("".join(f"M{i} 0L{i} 512M0 {i}L512 {i}" for i in range(32, 512, 64)), "#2C3648", 2.5)
    o += MOTIFS[a](accent, j["figure"]) if a == "pulso" else MOTIFS[a](accent)
    # The coat's darkest tone under everything: the joints between parts are never see-through.
    o += fill(j["figure"], colours["cloth"][0], 'fill-rule="evenodd"')
    for part, layers in j["parts"]:
        for p, colour in zip(layers, colours[part]):
            o += fill(p, colour, 'fill-rule="evenodd"')
    if "ink" in j:
        o += fill(j["ink"], colours["ink"], 'fill-rule="evenodd"')
    if suite == "engineering" and not square:
        o += f'<rect x="2" y="2" width="508" height="508" rx="{rx-2}" fill="none" stroke="#FFFFFF" stroke-opacity=".16" stroke-width="4"/>'
    if mark:
        o += mark(tile)
    return o + "</g></svg>"
