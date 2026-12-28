# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The castle of `first.py` in the manner of The Settlers IV: `iv.py` renders it as `one4-castle`."""
from first import BRIDGE, FRONT, GATE, GROUND, HALL, HILL, INNER, ROCKS, SIDE, SLITS, TOWERS, TURRETS, radius
from heads4 import *

U, H4 = 1.3, 1.3 * 1.2                           # lengths, and heights: seen from higher up, walls look lower
WHITE = [(1.1, 1.1, 1.1), (1.05, 1.06, 1.08), (1.15, 1.15, 1.13), (1, 1.02, 1.05), (1.12, 1.09, 1.03)]
MORTAR = (1.02, 1.03, 1.05)
JOINT = dict(gap=.06, bevel=.12, vary=.08)        # the joints are only hinted at: the mortar lies almost flush with the stones
SCARLET = [(1.1, .72, .7), (1.24, .8, .72), (.92, .58, .6), (1.16, .66, .6)]


def P(x, y, z=0):
    return U * x, U * y, H4 * z


def merlons(x, y, q, z, n):
    q *= U
    with at(U * x, U * y, H4 * z):
        lathe("pale", [(q - 4, -8), (q, -5), (q, .4), (q - 3, .4)], 32, tint=WHITE[0])
        for i in range(n):
            o, d = polar(360 * i / n + 12), polar(360 * i / n + 112)
            w = 2 * math.pi * q / n * .58
            box("pale", o * (q - 2.8) - d * w / 2, o * 3, UP * 5, d * w, .7, .3, tint=rnd.choice(WHITE))


def spire(x, y, z, q, h):
    cap("tile", None, U * x, U * y, U * q, H4 * z, H4 * (z + h), max(5, round(H4 * h / 5)), 4.6, SCARLET, belly=-U * q * .12, top=.4)


def tower(x, y, sections, roof):
    low = 0
    for i, (q, top) in enumerate(sections):
        z0, z1 = H4 * (GROUND - 4 if i == 0 else GROUND + low), H4 * (GROUND + top)
        with at(U * x, U * y):
            lathe("lime", [(U * (q + (i == 0)) - .15, z0), (U * q - .15, z1)], 24, vary=0, tint=MORTAR)
            drum("lime", U * (q + (i == 0)), U * q, z0, z1, 6.4, 10, 3, None, WHITE, **JOINT, stand=.3)
        merlons(x, y, q + 2.2, GROUND + top, 11 if q > 6 else 8)
        low = top
    spire(x, y, GROUND + low + 2, *roof)


def started():
    """Half built: low walls, beams where the house and the towers will stand."""
    lay = lambda a, b, z0, z1, s: ashlar("lime", a, b, z0, z1, 6.6, 11, 4, s, WHITE, **JOINT, out=.3)
    with at(0, 0, H4 * GROUND):
        site(lay, "beam", [(*P(x0, y0)[:2], *P(x1, y1)[:2], 0, H4 * z, H4 * h, "y") for x0, y0, x1, y1, z, h in (HALL, GATE)])
    for x, y, sections, _ in TOWERS.values():
        r, top = U * sections[0][0], H4 * sections[0][1]
        with at(U * x, U * y, H4 * GROUND):
            drum("lime", r, r, 0, 26, 6.4, 10, 3, lambda w, z: z > 14 + 8 * math.sin(math.radians(w * 2 + x * 9)), WHITE, **JOINT, stand=.3)
            timbers("beam", -r * .6, -r * .6, r * .6, r * .6, top, 0, frame=True, between=0)


def castle(frame=False):
    material("pale", [(176, 180, 182), (212, 214, 211), (244, 244, 238)], (.26, .26, .26), 7, (.28, .72), .8)
    material("lime", [(176, 180, 182), (212, 214, 211), (244, 244, 238)], (.26, .26, .26), 7, (.28, .72), .5, crevice=.4)
    lay = lambda a, b, z0, z1, s: ashlar("lime", a, b, z0, z1, 6.6, 11, 4, s, WHITE, **JOINT, out=.3)
    profile = [(U * a, H4 * b) for a, b in HILL]
    lathe("grass", profile + [(U * 20, H4 * GROUND), (.5, H4 * GROUND)], 60, lambda a, i: 2 * math.sin(a * 5 + i), tint=(.75, .8, .7))
    for i in range(60):
        w = i * 137.5 % 360
        if abs(w - 276) < 14:
            continue
        o = polar(w, U * (ROCKS + 2 * math.sin(i * 2.1)))
        rock("pale", (o.x, o.y, 1), (8 + 3 * math.sin(i), 7, 9 + 4 * math.sin(i * 1.7)), .7, .3, tint=(.8, .66, .5))
    for i, (w, q, s) in enumerate(INNER):
        o = polar(w, U * q)
        rock("pale", (o.x, o.y, H4 * GROUND), (7 * s, 6 * s, 7 * s), .7, .3, tint=(.8, .66, .5))
    if frame:
        return started()
    for x0, y0, x1, y1, z, h in (HALL, GATE):
        a, b, c = P(x0, y0, GROUND + z)
        d, e, top = P(x1, y1, h)
        core("lime", a + .15, b + .15, d - .15, e - .15, 4, c - 1)
        walls(lay, a, b, d, e, H4 * 3, c, (), 0)
        m, half = (a + d) / 2, (d - a) / 2
        for i in range(5):
            w = half * (1 - (i + .4) / 5)
            ashlar("lime", (m - w, b), (m + w, b), c + top * i / 5, c + top * (i + 1) / 5, 6.6, 11, 4, None, WHITE, **JOINT, out=.3)
        for s in (-1, 1):
            q = half + 4
            corner, along, down = V((m, b - 4, c + top + 2)), V((0, e - b + 6, 0)), V((s * q, 0, -q * top / half))
            sheet("dark", corner, along, down)
            tiles("tile", corner, along, down, max(4, round((e - b) / 5)), max(4, round(down.length / 5)), 1.6, SCARLET, askew=1)
    x0, y0, x1, y1, z, h = HALL
    a, b, c = P(x0, y0, GROUND)
    d, e, _ = P(x1, y1)
    for k in FRONT[0]:
        q = a + (d - a) * k
        poly("dark", [(q, b - 2.6, c + H4 * FRONT[1]), (q + 5, b - 2.6, c + H4 * FRONT[1]), (q + 5, b - 2.6, c + H4 * FRONT[1] + 11), (q, b - 2.6, c + H4 * FRONT[1] + 11)])
    for k in SIDE[0]:
        for g in SIDE[1]:
            q = b + (e - b) * k
            poly("dark", [(a - 2.6, q, c + H4 * g), (a - 2.6, q + 5, c + H4 * g), (a - 2.6, q + 5, c + H4 * g + 11), (a - 2.6, q, c + H4 * g + 11)])
    for t in TOWERS.values():
        tower(*t)
    for name, w, z in SLITS:
        x, y, q = *TOWERS[name][:2], radius(name, z) + 1.2
        (a, b, c), (d, e, f) = [P(x + q * math.cos(math.radians(w + g)), y + q * math.sin(math.radians(w + g)), GROUND + z + (g > 0) * 7) for g in (-11, 11)]
        poly("dark", [(a, b, c), (d, e, c), (d, e, f), (a, b, f)])
    for x, y, q, low, top, roof in TURRETS.values():
        with at(U * x, U * y):
            lathe("pale", [(.6, H4 * (GROUND + low - 7)), (U * q, H4 * (GROUND + low))], 20, tint=WHITE[1])
            lathe("lime", [(U * q - .15, H4 * (GROUND + low)), (U * q - .15, H4 * (GROUND + top))], 16, vary=0, tint=MORTAR)
            drum("lime", U * q, U * q, H4 * (GROUND + low), H4 * (GROUND + top), 6.4, 7, 2.4, None, WHITE, **JOINT, stand=.3)
        spire(x, y, GROUND + top, *roof)
    a, b, c = P((GATE[0] + GATE[2]) / 2, GATE[1], GROUND)
    poly("dark", [(a - 7, b - 2.8, c), (a + 7, b - 2.8, c)] + [(a + 7 * math.cos(math.pi * i / 10), b - 2.8, c + 16 + 7 * math.sin(math.pi * i / 10)) for i in range(11)])
    x0, x1, way = BRIDGE
    for (u, z), (v, s) in zip(way, way[1:]):
        planks("board", P(x0, u, z), (0, U * (v - u), H4 * (s - z)), (U * (x1 - x0), 0, 0), 5, 1.6, ((.62, .4, .26), (.74, .48, .3), (.52, .34, .22)))


one4 = castle
