# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The castle of `first.py` in the manner of The Settlers III.
blender -b --python first3.py -- OUT castle_roman house|frame [times] [samples]"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import works3
from heads3 import *
from first import BRIDGE, FRONT, GATE, GROUND, HALL, HILL, INNER, ROCKS, SIDE, SLITS, TOWERS, TURRETS, radius

U, V_ = 1.3, 1.3 * 1.2                           # lengths, and heights: seen from higher up, walls look lower


def P(x, y, z=0):
    return U * x, U * y, V_ * z


def merlons(x, y, r, z, n, white):
    a, b, c = P(x, y, z)
    q = U * r
    lathe((a, b, c), [(q - 4, -8), (q, -5), (q, 0), (q - 3, 0)], white[1], 40, .2)
    for i in range(n):
        w = 2 * math.pi * i / n + .2
        box((a + (q - 1.3) * math.cos(w), b + (q - 1.3) * math.sin(w), c), (2.6, 2 * math.pi * q / n * .58, 4.4), white[0], w, wear=.3)


def spire(x, y, z, r, h, tile):
    """A pointed roof of small tiles, a little curved."""
    a, b, c = P(x, y, z)
    q, h = U * r, V_ * h
    prof = lambda t: q * ((1 - t) * .72 + .28 * (1 - t) ** 2.4)
    rows = max(5, round(h / 4))
    lathe((a, b, c), [(prof(i / 8) - .8, h * i / 8) for i in range(8)] + [(.2, h)], M["dark"], 24)
    for k in range(rows):
        t0, t1 = k / rows, min((k + 1.3) / rows, 1)
        p, s = prof(t0), prof(t1)
        n = max(6, round(2 * math.pi * p / 3.6))
        for i in range(n):
            w = 2 * math.pi * (i + .5 * (k % 2)) / n
            f = lambda q_, t: Vector((a + q_ * math.cos(w), b + q_ * math.sin(w), c + h * t))
            stick(f(p + .5, t0), f(s, t1), math.pi * p / n * 1.05, tile, math.pi * max(s, .4) / n * 1.05, .04, 7)


def tower(x, y, sections, roof, white, tile):
    a, b, _ = P(x, y)
    low = 0
    for i, (r, top) in enumerate(sections):
        z0, z1 = (GROUND - 4 if i == 0 else GROUND + low), GROUND + top
        bricks((a, b), [(U * (r + (i == 0)), V_ * z0), (U * r, V_ * z1)], white, 6, 9.5, 2.4, wear=.35, filled=False, gap=.3)
        lathe((a, b, 0), [(U * (r + (i == 0)) - .7, V_ * z0), (U * r - .7, V_ * z1)], M["mortar"], name="inside")
        merlons(x, y, r + 2.2, z1, 11 if r > 6 else 8, white)
        low = top
    spire(x, y, GROUND + low + 2, *roof, tile)


def started(white, wood):
    """Half built: the lowest courses, beams where the house and the towers will stand."""
    for x0, y0, x1, y1, z, h in (HALL, GATE):
        for s in shaft(*P(x0, y0)[:2], *P(x1, y1)[:2], V_ * GROUND, V_ * (GROUND + z)):
            blocks(s, white, 6.2, 10, 1.6, even=.4, gap=.04)
        skeleton(*P(x0, y0)[:2], *P(x1, y1)[:2], [V_ * GROUND, V_ * (GROUND + z * .5), V_ * (GROUND + z)], 2.6, wood)
    for x, y, sections, _ in TOWERS.values():
        r, top = sections[0]
        bricks(P(x, y)[:2], [(U * r, V_ * GROUND), (U * r, V_ * (GROUND + top))], white, 6, 9.5, 2.4, wear=.35, filled=False, gap=.3)
        q = r * .7
        skeleton(*P(x - q, y - q)[:2], *P(x + q, y + q)[:2], [V_ * GROUND, V_ * (GROUND + top * .5), V_ * (GROUND + top)], 2.4, wood)


def castle_roman():
    _, clay, ridge, brick, slate, red = rome()
    wood = works3.trim()
    white = [material(f"pale{i}", c, (.9, .9, .9), detail=5, bump=.2) for i, c in enumerate((
        [(206, 212, 220), (230, 236, 242), (250, 254, 255)], [(190, 199, 210), (216, 225, 235), (240, 248, 255)], [(208, 210, 212), (234, 236, 236), (255, 255, 252)]))]
    M["mortar"] = material("mortar", [(158, 166, 176), (186, 194, 202), (206, 212, 218)], detail=4, bump=.1)
    clay = straw_colors("scarlet", [(96, 10, 0), (176, 28, 6), (232, 52, 14), (255, 104, 50)], (.5, .5, .5), .8, 3)
    cone_ = material("spire", [(150, 16, 4), (222, 40, 14), (255, 90, 50)], (.4, .4, .4), detail=4, bump=.4)
    turf = material("turf", [(36, 70, 8), (80, 124, 22), (140, 170, 50)], (.3, .3, .3), detail=6, bump=.6)
    rocks = material("crag", [(70, 56, 40), (136, 116, 88), (206, 186, 150)], (.2, .2, .2), detail=7, bump=.9)
    lathe((0, 0, 0), fine([(U * r, V_ * z) for r, z in HILL] + [(U * 20, V_ * GROUND), (.5, V_ * GROUND)]), turf, 60, 1.6)
    for i in range(34):
        w = math.radians(i * 137.5)
        if near(w % (2 * math.pi), math.radians(276), .26):
            continue
        q = U * (ROCKS + 2 * math.sin(i * 2.1))
        boulder((q * math.cos(w), q * math.sin(w), -1), (11 + 4 * math.sin(i), 9, 11 + 4 * math.sin(i * 1.7)), rocks, i)
    for i, (w, q, s) in enumerate(INNER):
        a, b, c = P(q * math.cos(math.radians(w)), q * math.sin(math.radians(w)), GROUND)
        boulder((a, b, c), (9 * s, 7 * s, 9 * s), rocks, i + 50)
    if framed():
        return started(white, wood)
    for (x0, y0, x1, y1, z, h), rows in ((HALL, 8), (GATE, 4)):
        for s in shaft(*P(x0, y0)[:2], *P(x1, y1)[:2], V_ * 3, V_ * (GROUND + z)):
            back(s, M["mortar"], .2)
            blocks(s, white, 6.2, 10, 1.6, even=.4, gap=.04)
        a, b, c = P((x0 + x1) / 2, y0, GROUND + z)
        half, top = U * (x1 - x0) / 2, V_ * h
        mesh("gable", [(a - half, b, c), (a + half, b, c), (a, b, c + top)], [(0, 1, 2)], white[0])
        clay_roof((a, b - 4, c + top), (a, U * y1 + 2, c + top), (1, 0, 0), half, top, 3, rows, clay, wood, pitch=4)
    x0, y0, x1, y1, z, h = HALL
    dark = M["dark"]
    for k in FRONT[0]:
        a, b, c = P(x0 + (x1 - x0) * k, y0, GROUND + FRONT[1])
        mesh("hole", [(a, b - 2.8, c), (a + 5, b - 2.8, c), (a + 5, b - 2.8, c + 11), (a, b - 2.8, c + 11)], [(0, 1, 2, 3)], dark)
    for k in SIDE[0]:
        for q in SIDE[1]:
            a, b, c = P(x0, y0 + (y1 - y0) * k, GROUND + q)
            mesh("hole", [(a - 2.8, b, c), (a - 2.8, b + 5, c), (a - 2.8, b + 5, c + 11), (a - 2.8, b, c + 11)], [(0, 1, 2, 3)], dark)
    for t in TOWERS.values():
        tower(*t, white, cone_)
    for name, w, z in SLITS:
        x, y, r = *TOWERS[name][:2], radius(name, z) + 1.4
        (a, b, c), (d, e, f) = [P(x + r * math.cos(math.radians(w + g)), y + r * math.sin(math.radians(w + g)), GROUND + z + (g > 0) * 7) for g in (-11, 11)]
        mesh("hole", [(a, b, c), (d, e, c), (d, e, f), (a, b, f)], [(0, 1, 2, 3)], dark)
    for x, y, r, low, top, roof in TURRETS.values():
        a, b, _ = P(x, y)
        lathe((a, b, 0), [(.6, V_ * (GROUND + low - 7)), (U * r, V_ * (GROUND + low))], white[1], 20, .2)
        bricks((a, b), [(U * r, V_ * (GROUND + low)), (U * r, V_ * (GROUND + top))], white, 6, 6, 2, wear=.35, gap=.3)
        spire(x, y, GROUND + top, *roof, cone_)
    a, b, c = P((GATE[0] + GATE[2]) / 2, GATE[1], GROUND)
    pts = [(a - 7, b - 3, c), (a + 7, b - 3, c)] + [(a + 7 * math.cos(math.pi * i / 10), b - 3, c + 16 + 7 * math.sin(math.pi * i / 10)) for i in range(11)]
    mesh("gate", pts, [tuple(range(len(pts)))], dark)
    x0, x1, way = BRIDGE
    boards_ = 9
    for i in range(boards_):
        k = x0 + (x1 - x0) * i / boards_
        m = P(k + .6, 0)[0]
        for (u, z), (v, s) in zip(way, way[1:]):
            beam((m, U * u, V_ * z), (m, U * v, V_ * s), U * (x1 - x0) / boards_ - .3, M["plank"], 1.6)


UNIT = dict(castle_roman=1.04)

if __name__ == "__main__":
    import heads3
    heads3.SIZE3 = (400, 420)
    heads3.CORNER = (150, 310)
    main(globals(), UNIT)
