# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Tents: the headquarters of an expedition that has just landed, as the first mission of The Settlers II has it. Cloth over
poles, tied down with ropes; the entrance looks to the front right (-y), as the gate of the headquarters does.
Around it lies
a yard of trodden ground with a low fence, each tribe's own. The frame is the same without the cloth."""
from four import *
from heads4 import eagle, horse, shield, torch
from yards import Yard

# where the yards lie around the tents: the middle, half the size, how flat in front, the way out
YARDS = {
    "roman4-tent": Yard((8, 28), 117, 58, .6, 52),
    "viking4-tent": Yard((6, 28), 116, 58, .5, 48, seed=5),
    "mayan4-tent": Yard((8, 28), 116, 58, .75, 48, seed=8),
    "trojan4-tent": Yard((4, -4), 115, 60, .15, 40, seed=12),
}
CANVAS, RED, BLUE, GOLD = (1.0, .93, .78), (.72, .1, .06), (.13, .27, .74), (1.0, .7, .2)


# ---- cloth -----------------------------------------------------------------------------------------------------------

def cloth(f, n, tints, out, rows=10, fine=5, puff=1.0, vary=.05, dirt=0.0, mat="cloth"):
    """A sheet sewn of n panels: f(u, v) is a point of it, both from 0 to 1, u across the panels. Between two seams the cloth
    swells by `puff` to the side of `out` (a direction, or a function of u); `dirt`: how much darker it is at v = 1."""
    for i in range(n):
        o = out((i + .5) / n) if callable(out) else V(out)
        vs, shade = [], []
        for j in range(rows + 1):
            v = j / rows
            for a in range(fine + 1):
                u = (i + a / fine) / n
                p = V(f(u, v))
                du = V(f(min(u + .01, 1), v)) - V(f(max(u - .01, 0), v))
                dv = V(f(u, min(v + .01, 1))) - V(f(u, max(v - .01, 0)))
                w = du.cross(dv)
                w = w.normalized() if w.length > 1e-6 else o
                w = w if w.dot(o) > 0 else -w
                vs.append(p + w * puff * math.sin(math.pi * a / fine) * min(1, 5 * v * (1 - v) + .3))
                shade.append((.86 + .14 * math.sin(math.pi * a / fine)) * (1 - dirt * max(0, v - .55) / .45))
        k = fine + 1
        a, b, c = V(f(i / n, 0)), V(f((i + 1) / n, .5)), V(f(i / n, 1))
        w = (c - a).normalized()
        u_ = (b - a).normalized()
        piece(mat, vs, [(j * k + q, j * k + q + 1, (j + 1) * k + q + 1, (j + 1) * k + q) for j in range(rows) for q in range(fine)],
              [u_, u_.cross(w), w], a, tint=tints[i % len(tints)], vary=vary, smooth=True, shade=shade)


def tabs(f, n, drop, tints, out, mat="cloth"):
    """What hangs from an edge f(u): n tongues with round ends."""
    o_ = out if callable(out) else (lambda u: V(out))
    for i in range(n):
        o = o_((i + .5) / n)
        a, b = V(f((i + .03) / n)), V(f((i + .97) / n))
        pts = [a, b] + [a.lerp(b, .5 + .5 * math.cos(math.radians(w))) - UP * drop * (.5 + .5 * math.sin(math.radians(w))) + o * .8 for w in range(0, 181, 30)]
        poly(mat, pts, tint=tints[i % len(tints)], vary=.08)


def rope(a, b, peg="beam", slack=2.0):
    """From a point of the tent down to its peg in the ground."""
    a, b = V(a), V(b)
    tube("rope", [a.lerp(b, i / 8) - UP * slack * 4 * (i / 8) * (1 - i / 8) for i in range(9)], .75, 5, wobble=0, tint=(1.2, 1.15, 1.0))
    d = (b - a)
    d.z = 0
    d.normalize()
    tube(peg, (b + d * 1.5 - UP * .5, b - d * 1.6 + UP * 6), 1.3, 6, "cut")


def gable(x0, x1, y, low, high, wide, top, tints, lining, n=3, puff=.9, waves=1.2, mat="cloth", curl=9):
    """The front of a tent with a ridge, as two halves that are drawn aside; behind them it is dark. `wide`: half the
    opening at the ground, `top`: where it closes."""
    m = (x0 + x1) / 2
    poly("dark", [(m - wide - 2, y + 5, 0), (m + wide + 2, y + 5, 0), (m, y + 5, top + 3)])
    for s in (-1, 1):
        half = m - x0
        edge = lambda z: half if z < low else half * max(0, (high - z) / (high - low))
        gap = lambda z: wide * max(0, 1 - z / top) ** .7
        def f(u, v):
            z = high * (1 - v)
            q = gap(z) + (max(edge(z), gap(z)) - gap(z)) * u
            return V((m + s * q, y + waves * math.sin(u * n * 6.28) * v, z))
        cloth(f, n, tints, (0, -1, 0), 14, 5, puff, dirt=.25, mat=mat)
        def g(u, v):                          # the edge, turned back
            z = top * (1 - v)
            w = math.pi * u
            return V((m + s * (gap(z) + curl * (.2 + .8 * v) * .5 * (1 - math.cos(w))), y - 1 - 3.4 * v * math.sin(w) - .8, z + 2 * u))
        cloth(g, 1, [lining], (0, -1, 0), 10, 7, 0, dirt=.2, mat=mat)


def pole(mat, x, y, z0, z1, q=1.9, tip=None):
    tube(mat, ((x, y, z0), (x, y, z1)), q, 9, "cut", .05)
    if tip:
        rock(tip, (x, y, z1 + 2.2), (2.8, 2.8, 3.2), 1, .05, tint=(1.5, 1.35, .8))


# ---- the yard --------------------------------------------------------------------------------------------------------

def trodden(yard, start, tint=(1, 1, 1), pebbles=30):
    """Bare ground inside the fence, paler where one walks from the entrance `start` through the gap."""
    if "trodden" not in MATERIAL:
        material("trodden", [(82, 72, 56), (140, 126, 102), (190, 176, 148)], (.12, .12, .12), 8, (.25, .75), .7, crevice=.7)
    vs, fs = yard.ground()
    piece("trodden", [V(p) + UP * .3 for p in vs], fs, origin=(0, 0, 0), tint=tint, vary=0, smooth=True, id=(.4, .4, .4),
          shade=[1 + .3 * noise.noise((x * .05, y * .05, 3)) for x, y, _ in vs])
    vs, fs = yard.path(start)
    pale = tuple(1.2 * c for c in tint)
    piece("trodden", [V(p) + UP * .7 for p in vs], fs, origin=(0, 0, 0), tint=pale, vary=0, smooth=True, id=(.4, .4, .4))
    for _ in range(pebbles):
        w, q = r(0, 6.28), r(.55, 1.02)
        a, b = yard.edge(w)
        m = yard.centre
        s = r(1.0, 2.1)
        rock("trodden", (m[0] + (a - m[0]) * q, m[1] + (b - m[1]) * q, s * .4), (s, s * .8, s * .7), .8, .3, fine=1, tint=[c * r(1.0, 1.35) for c in tint])
    for x, y in yard.front(7):
        grass("grass", x, y, 8, 8, 5)


def stakes(yard, wood, cut, step=9.0, q=2.6, high=19, uneven=4.2, lean=2.2, tints=WOODS, bar="rope"):
    """Sharpened stakes side by side, tied to a bar; a thicker post at each side of the gap."""
    places = yard.posts(step)
    tops = []
    for i, ((x, y), (tx, ty)) in enumerate(places):
        last = i in (0, len(places) - 1)
        h, w = (high * 1.55, q * 1.4) if last else (high + r(-uneven, uneven), q * r(.88, 1.12))
        a = V((x + r(-.7, .7), y + r(-.7, .7), 0))
        b = a + V((r(-lean, lean), r(-lean, lean), h))
        if last:
            b = a + UP * h
        d = b - a
        tint = rnd.choice(tints)
        tube(wood, (a - UP, a + d * .35, a + d * .66), w, 7, None, .1, tint=tint)
        tube(cut, (a + d * .66, a + d), (w, .35), 7, None, .04, tint=(1.1, 1.0, .9))
        tops.append(a + UP * high * .42)
    if bar:
        tube(bar, tops, .9, 5, None, .3)


def wattle(yard, wood, twig, step=22, high=16, tints=WOODS):
    """Hurdles: rods woven in and out between posts."""
    places = yard.posts(step / 3)
    n = len(places) - 1
    for i, ((x, y), (tx, ty)) in enumerate(places):
        end = i in (0, n)
        if i % 3 == 0 or end:
            tube(wood, ((x, y, -1), (x + r(-.6, .6), y + r(-.6, .6), high * (1.6 if end else r(1.2, 1.38)))), 2.9 if end else 2.3, 8, "cut", .08, tint=rnd.choice(tints))
        else:
            tube(wood, ((x, y, -1), (x, y, high * r(1.0, 1.14))), 1.3, 6, "cut", .08)
    rows = 5
    for k in range(rows):
        z = 1.8 + (high - 2.4) * k / (rows - 1)
        line = []
        for i, ((x, y), (tx, ty)) in enumerate(places):
            side = 1.9 * (1 if (i + k) % 2 else -1)
            line.append(V((x + ty * side, y - tx * side, z + r(-.4, .4))))
        for i in range(0, n, 6):                       # new rods again and again
            tube(twig, line[i:i + 7], 1.55, 6, None, .1, tint=rnd.choice([(1.7, 1.65, 1.5), (2.1, 2.0, 1.8), (1.2, 1.1, 1.0), (1.8, 1.6, 1.3)]))


def canes(yard, high=19, step=6.4, bands=((.55, (.8, .12, .05)),)):
    """Bundles of yellow cane side by side, held by a woven band; posts with a ball between them."""
    places = yard.posts(step)
    n = len(places) - 1
    for i, ((x, y), (tx, ty)) in enumerate(places):
        if i in (0, n) or (i % 7 == 0 and 3 < i < n - 3):
            h = high * (1.55 if i in (0, n) else 1.2)
            tube("wood", ((x, y, -1), (x, y, h)), 2.6, 8, "cut", .05)
            rock("gold", (x, y, h + 1.6), (3, 3, 3), 1, .05, tint=(1.3, 1.1, .6))
            continue
        h = high * r(.78, 1.12)
        tint = rnd.choice([(1.15, 1.1, 1.0), (1.0, .92, .8), (1.1, 1.1, .85), (.85, .74, .6)])
        for k in (-1, 0, 1):
            a = V((x + tx * k * 1.55, y + ty * k * 1.55, 0))
            tube("straw", (a - UP, a + V((r(-.8, .8), r(-.8, .8), h * r(.9, 1.06)))), 1.15, 5, None, .05, tint=tint)
    for t, tint in bands:
        for side in (-1, 1):
            tube("cloth", [V((x + ty * 1.9 * side, y - tx * 1.9 * side, high * t + r(-.3, .3))) for (x, y), (tx, ty) in places], 1.15, 5, None, 0, tint=tint)


# ---- Romans ----------------------------------------------------------------------------------------------------------

def scutum(x, y, z, turn, lean=12, h=23, w=13):
    """The curved shield of the legion; it looks to -x, turned by `turn`."""
    with at(x, y, z, turn):
        t = math.tan(math.radians(lean))
        f = lambda a, b, o=0: V((-3.4 * math.cos(a * 1.25) + b * h * t - o, a * w * .5, b * h))
        for a0, a1, b0, b1, tint, o in ((-1, 1, 0, 1, (1.35, 1.1, .5), 0), (-.86, .86, .05, .95, (.85, .1, .07), .5), (-.1, .1, .12, .88, (1.35, 1.1, .5), .9),
                                        (-.62, .62, .46, .54, (1.35, 1.1, .5), .95)):
            k = 8
            pts = [f(a0 + (a1 - a0) * i / k, b, o) for b in (b0, b1) for i in range(k + 1)]
            piece("cloth", pts, [(i, i + 1, k + 2 + i, k + 1 + i) for i in range(k)], tint=tint, vary=.05, smooth=True)
        rock("iron", f(0, .5, 1.4), (1.6, 2.4, 2.4), 1, .05, tint=(1.4, 1.4, 1.4))


def spears(x, y, wood, n=4, high=46, metal="iron", turn=0):
    """Spears that lean together over a bar."""
    with at(x, y, 0, turn):
        for y_ in (-9, 9):
            tube(wood, ((-5, y_, 0), (2, y_, 24)), 1.3, 7, "cut")
            tube(wood, ((8, y_, 0), (0, y_, 24)), 1.3, 7, "cut")
        tube(wood, ((1, -12, 22.5), (1, 12, 22.5)), 1.3, 7, "cut")
        for i in range(n):
            q = -8 + 16 * i / (n - 1)
            a, b = V((-8, q + r(-1, 1), 0)), V((3.5, q + r(-1, 1), high * r(.94, 1.04)))
            tube(wood, (a, b), .95, 6, tint=(1.2, 1.1, 1.0))
            d = (b - a).normalized()
            blade(metal, b - d, d * 9, 3.2, V((-1, 0, .3)), 0, tint=(1.6, 1.6, 1.6))


def roman4(frame):
    """The tent of the commander: canvas with red borders over a ridge, upright sides, the eagle beside the entrance."""
    x0, y0, x1, y1, low, high = 0, 0, 78, 100, 25, 66
    m, half = (x0 + x1) / 2, (x1 - x0) / 2
    yard = YARDS["roman4-tent"]
    trodden(yard, (m, y0 - 20))
    stakes(yard, "bark", "cut")
    for y in (y0 - 1, y1):
        pole("beam", m, y, 0, high + 9, 2.4, "ochre")
        for x in (x0, x1):
            pole("beam", x, y, 0, low - 2, 2)
    for x in (x0, x1):
        pole("beam", x, (y0 + y1) / 2, 0, low - 3, 2)
        beam("beam", (x, y0 - 2, low - 3), (x, y1 + 2, low - 3), 1.6)
    beam("beam", (m, y0 - 3, high), (m, y1 + 3, high), 2)
    if frame:
        for y in (y0 - 1, (y0 + y1) / 2, y1):
            for x in (x0, x1):
                beam("beam", (x, y, low - 3), (m, y, high), 1.7)
        return
    over, fr = 7, 6
    red = lambda k: [CANVAS] * k + [RED]
    dip = lambda u: 4 * abs(math.sin(math.pi * 2 * u)) ** 1.5
    slope_ = (high - low) / half
    for s in (1, -1):
        def f(u, v, s=s):
            q = v * (half + over)
            return V((m + s * q, y0 - fr + u * (y1 - y0 + 2 * fr), high + 2.4 - q * slope_ * (1 - .1 * v) - 4.6 * 4 * v * (1 - v) * .8 - 2.4 * math.sin(math.pi * u) * (1 - v) - dip(u) * v ** 3))
        cloth(f, 10, [CANVAS, CANVAS, RED, CANVAS, CANVAS], (s, 0, 1), 12, 5, 1.5, dirt=.12)
        o = V((s, 0, 0))
        tabs(lambda u: f(u, 1) + o * .4, 20, 7.5, [RED], o)
        line = [f(i / 30, 1) + o * .8 + UP * .4 for i in range(31)]
        tube("cloth", line, 1.15, 5, None, 0, tint=(1.5, 1.0, .35))
        w = lambda u, v, s=s: V((m + s * (half + .5 + 3.2 * v + 1.1 * v * math.sin(u * 60)), y0 + u * (y1 - y0), low * (1 - v)))
        cloth(w, 8, [CANVAS], (s, 0, 0), 6, 6, .8, dirt=.34)
    tube("cloth", [f(i / 20, 0) + UP * .6 for i in range(21)], 2.6, 7, None, .02, tint=RED)
    gable(x0, x1, y0, low, high, 19, 50, [CANVAS], RED, 3)
    # the borders of the gable
    for s in (-1, 1):
        a, b = V((m, y0 - fr - .5, high + 2)), V((m + s * (half + over), y0 - fr - .5, low - over * slope_ * .72))
        g = lambda u: a.lerp(b, u) - UP * 4 * u * (1 - u) * 4
        tabs(g, 9, 6.5, [RED], (0, -1, 0))
        tube("cloth", [g(i / 12) - V((0, .6, 0)) for i in range(13)], 1.2, 5, None, 0, tint=(1.5, 1.0, .35))
    # ropes
    for y in (y0 - 2, (y0 + y1) / 2, y1 + 2):
        rope((x0 - over + 1, y, low - 5), (x0 - over - 17, y - 3, 0))
    rope((x0 - 5, y0 - 5, low - 4), (x0 - 12, y0 - 24, 0))
    rope((x1 + 5, y0 - 5, low - 4), (x1 + 10, y0 - 24, 0))
    # the way in
    box("cloth", (m - 11, y0 - 24, 0), (22, 0, 0), (0, 28, 0), (0, 0, 1.2), .4, .2, tint=(.8, .12, .08))
    for s in (-1, 1):
        box("cloth", (m + s * 10 - 1.6, y0 - 24.4, .3), (3.2, 0, 0), (0, 28, 0), (0, 0, 1.4), .3, .1, tint=(1.3, .95, .35))
    eagle(x0 + 2, y0 - 21, 0, 62)
    scutum(x0 - 6, 30, 0, 0)
    scutum(x0 - 6.6, 47, 0, 4)
    torch(x1 - 6, y0 - 20, 0, "iron", 1.3)
    crate("board", "beam", -31, 82, 15, 13, 0, 8, [(.8, .6, .4), (.95, .8, .55)])
    crate("board", "beam", -29, 82, 10, 9, 13.4, 28, [(.9, .66, .4), (1, .86, .6)])
    cask("bark", "iron", -33, 64, 7.4, 18)
    sack(-32, 48, 6)
    sack(-40, 55, 5.4, 0, (.86, .84, .8), 40)
    spears(-34, 14, "beam", 4, 46, "iron", 0)


# ---- Vikings ---------------------------------------------------------------------------------------------------------

def viking4(frame):
    """A tent of sailcloth between carved boards that cross over the gables, shields along its side, a kettle over a fire."""
    x0, y0, x1, y1, high = 0, 0, 82, 96, 74
    m, half = (x0 + x1) / 2, (x1 - x0) / 2
    yard = YARDS["viking4-tent"]
    trodden(yard, (m, y0 - 4), (.84, .85, .88))
    stakes(yard, "timber", "cut", 11.2, 3.5, 18.5, 4.6, 3.2)
    ys = (y0, y1)
    for y in ys:
        for s in (-1, 1):
            a, b = V((m + s * (half + 3), y, 0)), V((m - s * 11, y, high + 20))
            beam("pale", a, b, 1.6, 3.4, 1, tint=(1.05, 1, .95))
            d = (b - a).normalized()
            head = [b, b + d * 6 + V((-s * 2, 0, 1)), b + d * 9 + V((-s * 7, 0, -1)), b + d * 7 + V((-s * 12, 0, -4))]
            tube("pale", head, [3.4, 3.2, 2.4, 1.2], 8, None, .04)
            rock("dark", b + d * 7 + V((-s * 3, -2.6, 1)), (.9, .6, .9), 1, 0)
    tube("timber", ((m, y0 - 9, high), (m, y1 + 9, high)), 2.6, 9, "cut", .06)
    for x in (x0, x1):
        tube("timber", ((x, y0 - 7, 3), (x, y1 + 7, 3)), 2.2, 8, "cut", .06)
    if frame:
        for y in (32, 64):
            for x in (x0, x1):
                tube("timber", ((x, y, 2), (m, y, high)), 1.7, 8, "cut", .05)
        return
    wool, rust, sea = (.98, .9, .74), (.62, .13, .07), (.2, .3, .46)
    for s in (1, -1):
        def f(u, v, s=s):
            q = v * (half + 1)
            return V((m + s * q, y0 + 2 + u * (y1 - y0 - 4), high + 2.6 - (high - 1) * v - 5 * 4 * v * (1 - v) * .8 - 2.5 * math.sin(math.pi * u) * (1 - v)))
        cloth(f, 9, [rust, wool], (s, 0, 1), 14, 5, 1.7, dirt=.25)
        for v in (.5, .985):                  # laced to the bar below
            tube("rope", [f(i / 24, v) + V((s * 1.4, 0, .8)) for i in range(25)], .7, 5, None, .02)
    gable(x0 + 3, x1 - 3, y0 + 3, 1, high, 16, 47, [wool], rust, 2, 1.1)
    for i, y in enumerate((14, 32, 50, 68, 84)):
        shield(V((x0 - 5, y, 10)), 180, 9.4, [(1.35, .42, .3), (.42, .62, 1.2), (1.3, 1.05, .45)][i % 3])
    for y in (y0 + 10, 48, y1 - 8):
        rope((x0 + 15, y, 27), (x0 - 20, y - 2, 0), "timber", 1)
    # the kettle
    with at(-26, 8, 0):
        for w in (80, 200, 320):
            tube("timber", (polar(w, 13), polar(w, .8, 33)), 1.2, 7, "cut")
        tube("iron", ((0, 0, 32), (0, 0, 17)), .6, 5)
        lathe("iron", [(.1, 8), (4.6, 9), (6.6, 12.5), (6, 16), (6.8, 17), (5.4, 16.6), (.1, 15.4)], 18, vary=.05)
        for i in range(12):
            blade("ember", polar(i * 137, 3 * math.sqrt(i / 12), .5), polar(i * 97, .6, r(6, 11)), 3, (-1, -1, .4), .3, tint=(1, r(.7, 1.1), r(.5, 1)))
        for i in range(9):
            rock("stone", polar(i * 40, 9.4, 1.6), (2.8, 2.6, 2.6), .75, .3, tint=rnd.choice(GREY))
    cask("umber", "steel", -26, 70, 7.6, 19)
    cask("umber", "steel", -31, 86, 7, 17)
    logs("umber", "cut", (-38, 32, 0), (0, 24, 0), (7, 0, 0), (0, 0, 5.4), 3, 2, 3.2)
    for x, y, s in ((m + 34, -14, 7), (m + 42, -6, 5), (-14, -6, 4.6)):
        rock("stone", (x, y, s * .5), (s, s * .9, s * .8), .75, .3, tint=rnd.choice(GREY))


# ---- Mayans ----------------------------------------------------------------------------------------------------------

def mayan4(frame):
    """Woven cloths with bands of patterns hung over a high pole and four low ones, feathers on top; it stands on a floor of
    stones."""
    S, low, high = 88, 35, 88
    m = S / 2
    corners = ((0, 0), (S, 0), (S, S), (0, S))
    yard = YARDS["mayan4-tent"]
    trodden(yard, (m, -16), (1.12, 1.02, .88))
    canes(yard)
    for x, y in corners:
        pole("wood", x, y, 0, low + 7, 2.3, None if frame else "gold")
    pole("wood", m, m, 0, high + 5, 2.6)
    for (xa, ya), (xb, yb) in zip(corners, corners[1:] + corners[:1]):
        beam("wood", (xa, ya, low), (xb, yb, low), 1.9)
        beam("wood", (xa, ya, low), (m, m, high), 1.7)
    if frame:
        return
    flags("slab", ragged(-10, -24, S + 8, S + 8, 6), -12, -26, S + 10, S + 10, 11, TAN, 0, .05, 1.8, 1.2)
    ground, blood, jade, sunny = (.96, .82, .56), (.74, .12, .05), (.05, .42, .3), (1.0, .66, .1)
    # each side of the roof in bands from the top to the eaves; the zigzag is sewn on
    bands = ((0, .16, jade), (.16, .22, sunny), (.22, .52, blood), (.52, .58, sunny), (.58, .86, ground), (.86, 1, blood))
    over = 9
    for k, ((xa, ya), (xb, yb)) in enumerate(zip(corners, corners[1:] + corners[:1])):
        o = face((xa, ya), (xb, yb))[1]
        A, B = V((xa, ya, 0)), V((xb, yb, 0))
        M = V((m, m, 0))
        def f(u, v):
            t = v ** 1.0
            p = M.lerp(A.lerp(B, u) + ((A.lerp(B, u) - M) * over / m), t)
            z = high + 1 - (high - low + 5) * (1 - (1 - v) ** 1.55) - 4.4 * math.sin(math.pi * u) * v * v
            if k == 0:                         # held up over the entrance
                z += 17 * max(0, math.cos(math.pi * (u - .5) / .56)) ** 1.3 * v ** 3
            return V((p.x, p.y, z + 2.6))
        for v0, v1, tint in bands:
            cloth(lambda u, v: f(u, v0 + (v1 - v0) * v), 4, [tint], o + UP, max(2, round((v1 - v0) * 14)), 5, 0, .06)
        for v0, v1, n, tint in ((.6, .84, 9, blood), (.27, .47, 5, sunny)):   # teeth
            for i in range(n):
                a, b, c = f((i + .06) / n, v1), f((i + .94) / n, v1), f((i + .5) / n, v0)
                w = (b - a).cross(c - a).normalized()
                w = w if w.dot(o + UP) > 0 else -w
                h = V((a + b) / 2).lerp(c, .3)
                piece("cloth", [a + w, b + w, c + w], [(0, 1, 2)], tint=tint, vary=.06)
                if n > 5:
                    piece("cloth", [h + w * 1.5 + (b - a) * .17, h + w * 1.5 + (c - h) * .5, h + w * 1.5 - (b - a) * .17], [(0, 1, 2)], tint=jade, vary=.06)
        # tassels
        for i in range(23):
            p = f((i + .5) / 23, 1)
            blade("straw", p + UP * .6, V((0, 0, -7 * r(.85, 1.1))) + o * .5, 3, o, 0, tint=rnd.choice([(1, 1, 1), (1, .9, .8), (.9, .55, .3)]))
        # the sides: cloth, and in front an entrance
        d = (B - A).normalized()
        if k == 0:
            for q0, q1 in ((.02, .3), (.7, .98)):
                cloth(lambda u, v: A.lerp(B, q0 + (q1 - q0) * u) + UP * low * (1 - v) + o * (1 + 1.3 * math.sin(u * 19)), 3, [ground, blood, ground], o, 5, 6, .8, dirt=.3)
            for q in (.3, .7):
                tube("wood", (A.lerp(B, q) + o * (over + 1), f(q, .97) - UP * 1.5), 1.5, 7, None, .03)
            poly("dark", [A.lerp(B, .29) - o * 4, A.lerp(B, .71) - o * 4, A.lerp(B, .71) - o * 4 + UP * low, A.lerp(B, .29) - o * 4 + UP * low])
        else:
            for v0, v1, tint in ((0, .2, blood), (.2, .32, sunny), (.32, .74, ground), (.74, .84, sunny), (.84, 1, jade)):
                cloth(lambda u, v: A.lerp(B, u) + UP * low * (1 - (v0 + (v1 - v0) * v)) + o * (1 + 1.2 * math.sin(u * 44)), 6, [tint], o, 2, 5, .5, dirt=0)
    for (x, y) in corners:                     # the seams over the corners
        c = V((x, y, 0)) - V((m, m, 0))
        q = [V((m, m, high + 4 - (high - low + 5) * (1 - (1 - v) ** 1.55))) + c * (1 + over / m) * v for v in (i / 14 for i in range(15))]
        tube("cloth", q, 1.7, 6, None, 0, tint=sunny)
    # feathers
    rock("gold", (m, m, high + 6), (5, 5, 5), .9, .1)
    for i in range(15):
        w = -45 + (i - 7) * 13
        d = polar(45 + 180, 0) + polar(135, math.sin(math.radians((i - 7) * 13))) + UP * math.cos(math.radians((i - 7) * 13))
        blade("cloth", V((m, m, high + 7)), d * r(19, 23), 4.2, (-1, -1, .6), .12, tint=[(.06, .62, .34), (.1, .45, .85), (.8, .12, .06)][i % 3])
    jar("clay", -21, 64, 8.5, 21)
    jar("clay", -20, 82, 7.4, 18, tint=(.8, .7, .7))
    basket("wood", "gold", -22, 42, 8, 11)
    heap("straw", -22, 42, 7, 4, 2.2, 40, 9.5)
    torch(-8, -17, 0, "rust", 1.5)
    torch(S + 2, -17, 0, "rust", 1.5)


# ---- Trojans ---------------------------------------------------------------------------------------------------------

def trojan4(frame):
    """A round pavilion of white and blue cloth, a horse of bronze on its top, jars of oil and wine beside it."""
    Q, low, high, n = 46, 36, 93, 16
    way = 250                                  # where one goes in
    yard = YARDS["trojan4-tent"]
    trodden(yard, polar(way, Q)[:2], (1.1, 1.06, .98))
    wattle(yard, "wood", "twig")
    for i in range(n // 2):
        p = polar(way + i * 45 + 22.5, Q - 1)
        pole("wood", p.x, p.y, 0, low, 1.8)
    pole("wood", 0, 0, 0, high + 4, 2.8)
    tube("wood", [polar(w * 15, Q - 1, low) for w in range(25)], 1.7, 6, None, .02)
    if frame:
        for i in range(n // 2):
            tube("wood", (polar(way + i * 45 + 22.5, Q - 1, low), (0, 0, high)), 1.5, 7, None, .04)
        return
    white, blue, gold = (1.0, .97, .92), (.1, .24, .66), (1.4, 1.0, .35)
    over = 8
    turn = 11.25
    out = lambda u: polar(360 * u + turn, 1, .8)
    def turned(p):
        a = math.radians(way - 270)
        return V((p.x * math.cos(a) - p.y * math.sin(a), p.x * math.sin(a) + p.y * math.cos(a), p.z))

    def roof(u, v):                            # held up over the entrance
        w = (360 * u + turn - way + 180) % 360 - 180
        lift = 21 * max(0, math.cos(math.radians(w * 90 / 42))) ** 1.2 * v ** 3 if abs(w) < 42 else 0
        return polar(360 * u + turn, 3 + (Q + over - 3) * v, high + 2 - (high - low + 4) * (1 - (1 - v) ** 1.45) + lift)
    for w in (way - 20, way + 20):
        q = roof(((w - turn) % 360) / 360, .97)
        tube("wood", (V((q.x, q.y, 0)), q - UP * 1.5), 1.5, 7, None, .03)
    cloth(roof, n, [white, blue], out, 14, 5, 1.8)
    edge = lambda u: roof(u, 1)
    tabs(edge, 32, 9, [blue, white], lambda u: polar(360 * u + turn))
    tube("cloth", [edge(i / 64) + polar(360 * i / 64 + turn, .7) for i in range(65)], 1.35, 5, None, 0, tint=gold)
    # the wall, open to the front right
    a0, a1 = way + 24, way + 336
    ang = lambda u: a0 + (a1 - a0) * u
    wall = lambda u, v: polar(ang(u), Q + 1.2 * math.sin(math.radians(ang(u) * 24)) * (.4 + v) + 2.4 * v, low * (1 - v))
    cloth(wall, 26, [white], lambda u: polar(ang(u)), 6, 5, .7, dirt=.28)
    for z, q in ((5, 2.6), (8, 2.4)):
        tube("cloth", [polar(ang(i / 90), Q + 3.1 - z * .06, z) for i in range(91)], .8, 5, None, 0, tint=blue if z == 5 else gold)
    poly("dark", [turned(V((x, 7 - Q, z))) for x, z in ((-20, 0), (20, 0), (20, low + 5), (-20, low + 5))])
    for s in (-1, 1):                          # curtains, tied to the posts
        def f(u, v):
            t = (.16 + .84 * abs(1 - v / .62) ** 1.3) if v < .62 else .16 + .3 * (v - .62)
            q = 22 - 18 * u * t
            return turned(V((s * q, -math.sqrt(max(0, Q * Q - q * q)) - 2.5 - 1.5 * math.sin(u * 25), (low + 1) * (1 - v))))
        cloth(f, 3, [blue], polar(way), 12, 6, .6, dirt=.2)
        q = V((s * 20.4, -Q * .905 - 5, low * .38))
        tube("cloth", [turned(q + V((3.6 * math.cos(w / 8 * 6.28), 2.4 * math.sin(w / 8 * 6.28), 0))) for w in range(9)], 1.1, 5, None, 0, tint=gold)
    for w in (110, 150, 190, 316):
        rope(edge(((w - turn) % 360) / 360) + UP * .5, polar(w, Q + over + 18), "wood", 1.5)
    # the horse on a ball
    rock("brass", (0, 0, high + 5), (4.6, 4.6, 4), 1, .03, tint=(1.3, 1.2, .9))
    horse(V((0, 0, high + 9)), 225, 1.0)
    # what was carried ashore
    for x, y, q, h in ((-66, 16, 8.4, 25), (-69, 34, 7.6, 22), (-64, 51, 7, 20)):
        jar("pot", x, y, q, h, neck=.45, band="brass", turn=r(0, 90))
    crate("wood", "twig", -86, 6, 15, 12, 0, 12)
    for w, tint in ((way + 38, (.5, .7, 1.5)), (way - 38, (1.5, 1.3, .6))):
        shield(polar(w, Q + 6, 11), w, 10.5, tint)
    spears(-78, -22, "wood", 4, 46, "steel", 50)
