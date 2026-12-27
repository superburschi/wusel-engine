# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Tents for the four peoples of The Settlers III: the headquarters of an expedition that has just landed, as the first
mission of The Settlers II has it. The entrance looks to the front right (-y).
blender -b --python tents3.py -- OUT NAME[,NAME] house|frame [times] [samples]"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from heads3 import *

UNIT = dict(tent_roman=1.0, tent_egypt=1.0, tent_asian=1.0, tent_amazon=1.0)


# ---- cloth -----------------------------------------------------------------------------------------------------------

def dyed(name, dark, mid, bright):
    """Cloth: pieces of it differ less than boards and stones do."""
    near = lambda c, k: tuple(int(a + (b - a) * k) for a, b in zip(c, mid))
    m = material(name, [near(dark, .5), mid, near(bright, .35)], (.2, .2, .07), detail=2, bump=.1)
    for n in m.node_tree.nodes:
        if n.type == "MAP_RANGE":
            n.inputs["To Min"].default_value, n.inputs["To Max"].default_value = .93, 1.07
    return m


def canvas():
    return dyed("canvas", (188, 166, 122), (238, 222, 184), (255, 250, 228))


def scarlet():
    return dyed("scarlet", (112, 4, 2), (196, 20, 10), (244, 74, 44))


def brass():
    return shine("shiny", [(170, 96, 0), (250, 184, 30), (255, 240, 150)], .36, .35)


def cloth(f, n, mats, out, rows=8, fine=4, puff=.8):
    """A sheet sewn of n panels: f(u, v) is a point of it, both from 0 to 1, u across the panels; between two seams the cloth
    swells by `puff` to the side of `out` (a direction, or a function of u)."""
    if framed():
        return
    for i in range(n):
        o = Vector(out((i + .5) / n) if callable(out) else out)
        vs = []
        for j in range(rows + 1):
            v = j / rows
            for a in range(fine + 1):
                u = (i + a / fine) / n
                p = Vector(f(u, v))
                w = (Vector(f(min(u + .01, 1), v)) - Vector(f(max(u - .01, 0), v))).cross(Vector(f(u, min(v + .01, 1))) - Vector(f(u, max(v - .01, 0))))
                w = w.normalized() if w.length > 1e-6 else o
                w = w if w.dot(o) > 0 else -w
                vs.append(p + w * puff * math.sin(math.pi * a / fine) * min(1, 5 * v * (1 - v) + .3))
        k = fine + 1
        mesh("cloth", vs, [(j * k + q, j * k + q + 1, (j + 1) * k + q + 1, (j + 1) * k + q) for j in range(rows) for q in range(fine)], mats[i % len(mats)], True)


def tabs(f, n, drop, mats, out):
    """What hangs from an edge f(u): n tongues with round ends."""
    if framed():
        return
    for i in range(n):
        o = Vector(out((i + .5) / n) if callable(out) else out)
        a, b = Vector(f((i + .04) / n)), Vector(f((i + .96) / n))
        pts = [a, b] + [a.lerp(b, .5 + .5 * math.cos(math.radians(w))) - UP * drop * (.5 + .5 * math.sin(math.radians(w))) + o * .7 for w in range(0, 181, 36)]
        mesh("cloth", pts, [tuple(range(len(pts)))], mats[i % len(mats)])


def cord(f, r, mat, n=24):
    if not framed():
        curve([Vector(f(i / n)) for i in range(n + 1)], r, mat, 6, 0)


def rope(a, b, wood, slack=1.5):
    """From a point of the tent down to its peg in the ground."""
    if framed():
        return
    a, b = Vector(a), Vector(b)
    curve([a.lerp(b, i / 6) - UP * slack * 4 * (i / 6) * (1 - i / 6) for i in range(7)], .6, M["rope"], 5, 0)
    d = b - a
    d.z = 0
    d.normalize()
    stick(b + d - UP * .5, b - d * 1.2 + UP * 4.6, 1, wood, n=6)


def dark(*pts):
    if not framed():
        mesh("inside", pts, [tuple(range(len(pts)))], M["dark"])


def gable(x0, x1, y, low, high, wide, top, mats, lining, n=2, curl=7):
    """The front of a tent with a ridge, as two halves that are drawn aside; behind them it is dark."""
    m, half = (x0 + x1) / 2, (x1 - x0) / 2
    dark((m - wide - 2, y + 4, 0), (m + wide + 2, y + 4, 0), (m, y + 4, top + 3))
    edge = lambda z: half if z < low else half * max(0, (high - z) / (high - low))
    gap = lambda z: wide * max(0, 1 - z / top) ** .7
    for s in (-1, 1):
        def f(u, v):
            z = high * (1 - v)
            return m + s * (gap(z) + (max(edge(z), gap(z)) - gap(z)) * u), y + math.sin(u * n * 6.28) * v, z
        cloth(f, n, mats, (0, -1, 0), 12, 4, .7)

        def g(u, v):                          # the edge, turned back
            z = top * (1 - v)
            return m + s * (gap(z) + curl * (.2 + .8 * v) * .5 * (1 - math.cos(math.pi * u))), y - 1.6 - 2.6 * v * math.sin(math.pi * u), z + 1.6 * u
        cloth(g, 1, [lining], (0, -1, 0), 8, 6, 0)


def knob(at, mat, q=2.6):
    lathe(at, fine([(q * .5, 0), (q, q * .9), (q * .6, q * 1.9), (.2, q * 3)]), mat, 12)


# ---- Romans ----------------------------------------------------------------------------------------------------------

def scutum(x, y, red, gold, h=19, w=11):
    """The curved shield of the legion against a side that looks to -x."""
    if framed():
        return
    f = lambda a, b, o: (x - 2.8 * math.cos(a * 1.25) + b * 3.4 - o, y + a * w * .5, b * h)
    for a, b0, b1, mat, o in ((1, 0, 1, gold, 0), (.8, .06, .94, red, .5), (.12, .12, .88, gold, .9), (.6, .45, .55, gold, 1)):
        v = [f(-a + 2 * a * i / 7, b, o) for b in (b0, b1) for i in range(8)]
        mesh("shield", v, [(i, i + 1, 9 + i, 8 + i) for i in range(7)], mat, True)


def tent_roman():
    """The commander's tent: canvas with red stripes over a ridge, upright sides, standards at both sides of the way in."""
    wood, gold, shiny = works3.trim(), works3.goldwood(), brass()
    white, red = canvas(), scarlet()
    W, D, low, high = 60, 74, 24, 58
    m, half, over, fr = W / 2, W / 2, 5, 5
    for y in (0, D):
        stick((m, y - 1, 0), (m, y - 1, high + 6), 2, wood, n=9)
        knob((m, y - 1, high + 6), shiny)
        for x in (0, W):
            stick((x, y, 0), (x, y, low), 1.8, wood, n=8)
            if framed():
                stick((x, y, low), (m, y, high), 1.5, wood, n=8)
    for x in (0, W):
        beam((x, -2, low), (x, D + 2, low), 2.6, wood)
    beam((m, -3, high - 1), (m, D + 3, high - 1), 3, wood)
    if framed():
        for x in (0, W):
            stick((x, D / 2, 0), (x, D / 2, low), 1.8, wood, n=8)
            stick((x, D / 2, low), (m, D / 2, high), 1.5, wood, n=8)
    slope_ = (high - low) / half
    for s in (1, -1):
        def f(u, v, s=s):
            q = v * (half + over)
            return (m + s * q, u * (D + 2 * fr) - fr, high + 2 - q * slope_ * (1 - .1 * v) - 11 * v * (1 - v) - 2 * math.sin(math.pi * u) * (1 - v) - 3 * abs(math.sin(math.pi * 2 * u)) ** 1.5 * v ** 3)
        cloth(f, 9, [red, white, white] if s > 0 else [white, red, white], (s, 0, 1), 10, 4, 1.2)
        e = lambda u: Vector(f(u, 1)) + Vector((s * .5, 0, 0))
        tabs(e, 14, 6, [red], (s, 0, 0))
        cord(e, .9, shiny)
        cloth(lambda u, v: (m + s * (half + .5 + 2.4 * v + .8 * v * math.sin(u * 50)), u * D, low * (1 - v)), 6, [white], (s, 0, 0), 5, 5, .6)
    cord(lambda u: Vector(f(u, 0)) + UP * .5, 1.9, red)
    gable(0, W, 0, low, high, 18, 46, [white], red)
    for s in (-1, 1):
        a, b = Vector((m, -fr - .5, high + 1.6)), Vector((m + s * (half + over), -fr - .5, low - over * slope_ * .7))
        g = lambda u: a.lerp(b, u) - UP * 11 * u * (1 - u)
        tabs(g, 7, 5.4, [red], (0, -1, 0))
        cord(lambda u: g(u) - Vector((0, .6, 0)), .95, shiny, 10)
    for y in (-2, D / 2, D + 2):
        rope((-over, y, low - 4), (-over - 13, y - 2, 0), wood)
    rope((W + 4, -4, low - 4), (W + 8, -18, 0), wood)
    if not framed():
        box((m, -10, 0), (17, 20, 1), red, wear=.3)
        for s in (-1, 1):
            box((m + s * 8.4, -10, 0), (1.8, 20, 1.4), shiny, wear=.2)
    cloth_ = material("cloth", [(120, 0, 4), (196, 12, 12), (240, 60, 40)], (.6, .6, .1), bump=.2)
    banner((-4, -13, 0), 48, (1, -.4), 12, cloth_, gold, shiny, 18, shiny)
    banner((W + 3, -13, 0), 48, (1, -.4), 12, cloth_, gold, shiny, 18, shiny)
    scutum(-11, 23, red, shiny)
    scutum(-11, 38, red, shiny)
    cask((-24, 52, 0), 5.8, 13, (M["plank"], M["beam"]), M["iron"])
    crate((-23, 66, 0), (12, 12, 10), M["plank"], .2, M["cut"])
    sacks((-28, 32, 0), 4, dyed("sack", (120, 92, 50), (190, 156, 100), (236, 212, 158)))
    planks((12, -40, 0), M["plank"], 4)


# ---- Egyptians --------------------------------------------------------------------------------------------------------

def tent_egypt():
    """A pavilion for a hot land: a high striped roof with a flat top on painted poles, its sides rolled up at the front; jars
    and a throne-like chest in the shade."""
    mats, trim, teeth = egypt()
    teal, paint, shiny = teals(), reds(), brass()
    white, red = canvas(), scarlet()
    blue = dyed("azure", (8, 22, 84), (28, 64, 160), (90, 140, 220))
    sand = dyed("sandy", (170, 104, 10), (236, 170, 40), (255, 222, 116))
    W, D, H, Z, F = 70, 62, 27, 47, 15
    wood = M["beam"]
    xs = (0, W / 3, 2 * W / 3, W)
    for x in xs:
        for y in (0, D):
            stick((x, y, 0), (x, y, H), 1.9, paint[0] if not framed() else wood, 1.6, .04, 9)
            if not framed():
                hoop((x, y), 2.4, 4, 1.4, shiny, 14)
                hoop((x, y), 2.2, H - 4, 1.4, shiny, 14)
    for y in (0, D):
        beam((-2, y, H), (W + 2, y, H), 2.6, wood)
    for x in (0, W):
        beam((x, -2, H), (x, D + 2, H), 2.6, wood)
    top = ((F, F), (W - F, F), (W - F, D - F), (F, D - F))
    low = ((0, 0), (W, 0), (W, D), (0, D))
    for (a, b), (c, d) in zip(top, low):
        stick((c, d, H), (a, b, Z), 1.6, wood, n=8)
    for i in range(4):
        beam((*top[i], Z), (*top[(i + 1) % 4], Z), 2.2, wood)
    over = 6
    for i in range(4):
        A, B = Vector((*top[i], Z + 1.6)), Vector((*top[(i + 1) % 4], Z + 1.6))
        d = (B - A).normalized()
        o = Vector((d.y, -d.x, 0))
        C, E = Vector((*low[i], H - 3)) + (o - d) * over, Vector((*low[(i + 1) % 4], H - 3)) + (o + d) * over

        def f(u, v):
            p = A.lerp(B, u).lerp(C.lerp(E, u), v)
            return p - UP * (15 * v * (1 - v) * .8 + 2.2 * abs(math.sin(3 * math.pi * u)) * v ** 3)
        cloth(f, 9, [blue, white, sand, white], o + UP, 7, 4, .7)
        e = lambda u: Vector(f(u, 1)) + o * .4
        tabs(e, 14, 5.6, [sand, blue], o)
        cord(e, .95, shiny)
        cord(lambda v: Vector(f(0, v)) + UP * .6, 1.2, sand, 8)
    cloth(lambda u, v: (F + (W - 2 * F) * u, F + (D - 2 * F) * v, Z + 1.8 + 2.4 * math.sin(math.pi * u) * math.sin(math.pi * v)), 6, [blue, white, sand, white], UP, 6, 4, .4)
    if not framed():
        knob((W / 2, D / 2, Z + 3), shiny, 4)
    # the sides: closed at the left and behind, curtains in front
    cloth(lambda u, v: (.8 - 2 * v - .8 * math.sin(u * 40), D * u, H * (1 - v)), 8, [white, white, sand], (-1, 0, 0), 5, 5, .6)
    cord(lambda u: (-1.4 - .6 * math.sin(u * 40), D * u, 5), .9, blue, 40)
    cloth(lambda u, v: (W, D * u, H * (1 - v)), 5, [white], (1, 0, 0), 3, 3, .3)
    cloth(lambda u, v: (W * u, D, H * (1 - v)), 5, [white], (0, 1, 0), 3, 3, .3)
    dark((0, 5, 0), (W, 5, 0), (W, 5, H), (0, 5, H))
    for x0, x1, s in ((2, 22, 1), (W - 2, W - 22, -1)):
        def f(u, v):
            t = .2 + .8 * abs(1 - v / .6) ** 1.4 if v < .6 else .2 + .35 * (v - .6)
            return x0 + (x1 - x0) * u * t, -1.4 - math.sin(u * 22), H * (1 - v)
        cloth(f, 3, [red], (0, -1, 0), 10, 5, .5)
        cord(lambda u: (x0 + s * (2.2 + 3.4 * math.cos(6.28 * u)), -2 + 2.4 * math.sin(6.28 * u), H * .4), .9, shiny, 8)
    if not framed():
        for i in range(5):
            box((W / 2, -4 - 5 * i, 0), (17, 4.7, .9), [blue, sand][i % 2], wear=.3)
    for x in (-over, W + over):
        rope((x, -over, H - 5), (x + (9 if x > 0 else -9), -over - 9, 0), wood)
    rope((-over, D + 3, H - 5), (-over - 13, D + 3, 0), wood)
    rope((-over, D / 2, H - 5), (-over - 13, D / 2 - 2, 0), wood)
    jar((-15, 18, 0), 1.0, paint[1], shiny)
    jar((-25, 25, 0), .85, teal[0], shiny)
    jar((-16, 5, 0), .75, paint[0], None)
    fires((-6, -16, 0), 6, shiny, 12)
    fires((W + 5, -16, 0), 6, shiny, 12)
    lumber((-24, 50, 0), 3, 17, (M["plank"], M["beam"]))
    planks((16, -40, 0), M["plank"], 4)


# ---- Asians ----------------------------------------------------------------------------------------------------------

def tent_asian():
    """The tent of a general: two roofs of blue-green cloth, one over the other, with raised corners and red poles, screens
    of white cloth around it, long banners."""
    _, gold, lattice, _, white_, chalk = cathay()
    maroon, shiny = crimson(), brass()
    white, red = canvas(), scarlet()
    sea = dyed("sea", (4, 40, 40), (18, 96, 88), (74, 164, 142))
    leaf_ = dyed("sea2", (8, 56, 50), (36, 124, 108), (110, 190, 160))
    W, H, S, Z = 62, 33, 27, 49
    m = W / 2
    for x, y in ((0, 0), (W, 0), (W, W), (0, W), (m - 11, 0), (m + 11, 0), (0, m)):
        stick((x, y, 0), (x, y, H), 1.9, maroon, n=9)
    for i in range(4):
        p, q = ((0, 0), (W, 0), (W, W), (0, W))[i], ((W, 0), (W, W), (0, W), (0, 0))[i]
        beam((*p, H - 5), (*q, H - 5), 2.4, maroon)
    for x, y in ((m - S / 2, m - S / 2), (m + S / 2, m - S / 2), (m + S / 2, m + S / 2), (m - S / 2, m + S / 2)):
        stick((x, y, 0 if framed() else 30), (x, y, Z + 3), 1.7, maroon, n=8)
    stick((m, m, 0 if framed() else 50), (m, m, 78), 2, maroon, n=9)

    def roof(half, tip, z0, z1, n, horn):
        """Four sides that hang through; their corners rise."""
        for k in range(4):
            a = math.radians(90 * k)
            o, d = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0))

            def f(u, v):
                q = tip + (half - tip) * v
                rise = horn * abs(2 * u - 1) ** 3 * v ** 2
                return Vector((m, m, z1 - (z1 - z0) * (1 - (1 - v) ** 1.7) + rise)) + o * q + d * q * (2 * u - 1)
            cloth(f, n, [sea, leaf_], o + UP, 8, 4, .9)
            e = lambda u: f(u, 1) + o * .4
            tabs(e, n + 3, 5, [red], o)
            cord(e, 1.0, shiny, 20)
            cord(lambda v: f(0, v) + UP * .5, 1.5, red, 10)
            if not framed():
                p, q = f(0, .93), f(0, 1)
                stick(q, q + (q - p).normalized() * 5 + UP * 3, 1.3, shiny, .5, .04, 7)
    if framed():
        for x, y in ((0, 0), (W, 0), (W, W), (0, W)):
            stick((x, y, H), (m + (x - m) * .42, m + (y - m) * .42, Z), 1.6, maroon, n=8)
            stick((m + (x - m) * .42, m + (y - m) * .42, Z), (m, m, 74), 1.5, maroon, n=8)
    roof(m + 5, S / 2 - 1, H - 1, Z - 3, 8, 6)
    if not framed():
        for n, s in enumerate(shaft(m - S / 2, m - S / 2, m + S / 2, m + S / 2, Z - 8, Z + 4)):
            c = [Vector(p) for p in s]
            cloth(lambda u, v: c[3].lerp(c[2], u).lerp(c[0].lerp(c[1], u), v), 5, [white], (c[1] - c[0]).cross(UP), 3, 3, .4)
    roof(S / 2 + 8, 1.2, Z + 1, 74, 6, 6)
    knob((m, m, 74), shiny, 3.6)
    # screens
    cloth(lambda u, v: (.6 - 1.6 * v - .6 * math.sin(u * 44), W * u, H * (1 - v)), 8, [white], (-1, 0, 0), 5, 5, .6)
    cord(lambda u: (-1.5 - .6 * math.sin(u * 44), W * u, 5), 1.1, red, 40)
    cloth(lambda u, v: (W, W * u, H * (1 - v)), 5, [white], (1, 0, 0), 3, 3, .3)
    cloth(lambda u, v: (W * u, W, H * (1 - v)), 5, [white], (0, 1, 0), 3, 3, .3)
    dark((m - 12, 4, 0), (m + 12, 4, 0), (m + 12, 4, H), (m - 12, 4, H))
    for a, b in ((0, m - 11), (m + 11, W)):
        cloth(lambda u, v: (a + (b - a) * u, -.4 - .8 * v - .5 * math.sin(u * 20), H * (1 - v)), 3, [white], (0, -1, 0), 5, 5, .6)
        cord(lambda u: (a + (b - a) * u, -1.8 - .5 * math.sin(u * 20), 5), 1.1, red, 16)
        if not framed():
            disc(((a + b) / 2, -2.4, 14), (0, -1, 0), 4.2, red, None, False, .5)
    for s in (-1, 1):
        cloth(lambda u, v: (m + s * (11 - (3 + 5 * (1 - v) ** 3) * u), -1.6 - math.sin(u * 12), H * (1 - v)), 2, [red], (0, -1, 0), 8, 5, .4)
    if not framed():
        pave(m - 11, -20, m + 11, -4, [white_, chalk])
    cloth_ = material("cloth", [(120, 0, 4), (196, 12, 12), (240, 60, 40)], (.6, .6, .1), bump=.2)
    banner((-9, -8, 0), 50, (1, -.4), 10, cloth_, maroon, shiny, 27, shiny)
    banner((W + 4, -17, 0), 46, (1, -.4), 10, cloth_, maroon, shiny, 27, shiny)
    cask((-22, 44, 0), 5.6, 13, (M["plank"], M["beam"]), M["iron"])
    crate((-22, 28, 0), (12, 12, 9), M["plank"], .15, M["cut"])
    jar((-18, 13, 0), .8, sea, None)
    planks((16, -42, 0), M["plank"], 4)


# ---- Amazons ---------------------------------------------------------------------------------------------------------

def tent_amazon():
    """A round tent of green cloth between bent ribs that cross at the top, its sides of hides; horns over the way in."""
    red = material("redrib", [(110, 6, 6), (190, 24, 18), (246, 92, 66)], (.6, .6, .1), detail=4, bump=.3)
    gold = shine("gold", [(196, 120, 0), (255, 200, 24), (255, 246, 150)], .34, .35)
    wood = material("bentwood", [(82, 34, 4), (170, 84, 18), (240, 150, 52)], (.6, .6, .1), detail=5, bump=.4)
    green_ = dyed("green", (8, 50, 24), (30, 112, 50), (104, 184, 92))
    moss = dyed("green2", (16, 70, 24), (58, 142, 56), (150, 206, 104))
    tan = dyed("tan", (130, 86, 40), (206, 158, 92), (248, 214, 150))
    hide = dyed("hide", (84, 44, 16), (150, 92, 44), (212, 156, 92))
    scarlet_ = scarlet()
    c, R, H, Z, n = Vector((34, 34, 0)), 34, 26, 66, 12
    ray = lambda u: Vector((math.cos(2 * math.pi * u), math.sin(2 * math.pi * u), 0))
    off = .5 / n
    lift = lambda u, v: UP * (13 * max(0, math.cos(math.pi * (u % 1 - .75) / .26)) ** 1.2 * v ** 3 if abs(u % 1 - .75) < .13 else 0)    # over the entrance
    for i in range(n):                        # ribs outside, crossing at the top
        d = ray(i / n + off)
        stick(c + d * (R + 2), c + d * (R + 1) + UP * H, 1.9, wood, n=8)
        pts = [c + d * ((R + 7) * (1 - t) ** .86 + 1.6 - 5 * t ** 6) + UP * (H - 5 + (Z - H + 5) * (t ** 1.18)) + lift(i / n + off, 1 - t) for t in (k / 9 for k in range(10))]
        curve(pts, 1.6, red if i % 3 == 0 else wood, 8, 0)
        stick(pts[-1], pts[-1] + (pts[-1] - pts[-2]).normalized() * 9 - d * 4, 1.4, red if i % 3 == 0 else wood, .7, .06, 7)
    roof = lambda u, v: c + ray(u + off) * (1.6 + (R + 5) * v ** 1.16) + UP * (Z - 2 - (Z - H + 3) * v ** .85) + lift(u + off, v)
    cloth(roof, n, [green_, moss], lambda u: ray(u + off) + UP, 10, 5, 1.7)
    e = lambda u: roof(u, 1) + ray(u + off) * .5
    tabs(e, 24, 6, [scarlet_, tan], lambda u: ray(u + off))
    cord(e, 1.1, gold, 48)
    gap = .085
    a0 = .75 + gap
    wall = lambda u, v: c + ray(a0 + (1 - 2 * gap) * u) * (R + 1.5 * v + .5 * math.sin(u * 90)) + UP * H * (1 - v)
    cloth(wall, 14, [tan, hide, tan], lambda u: ray(a0 + (1 - 2 * gap) * u), 5, 5, .7)
    dark(c + ray(.75 - gap) * R * .93, c + ray(.75 + gap) * R * .93, c + ray(.75 + gap) * R * .93 + UP * (H + 5), c + ray(.75 - gap) * R * .93 + UP * (H + 5))
    for s in (-1, 1):
        d = lambda u, v: .75 + s * (gap - (.012 + .05 * (1 - v) ** 3) * u)
        cloth(lambda u, v: c + ray(d(u, v)) * (R + 2.4 + math.sin(u * 14)) + UP * H * (1 - v), 2, [scarlet_], (0, -1, 0), 8, 5, .4)
        stick(c + ray(.75 + s * (gap + .008)) * (R + 3), c + ray(.75 + s * (gap + .008)) * (R + 4) + UP * (H + 12), 2.1, wood, n=8)
    x, y = c.x, c.y - R - 4.6
    beam((x - 19, y, H + 11), (x + 19, y, H + 11), 3, wood)
    if not framed():
        horns((x, y - 1.6, H + 14), 1.0, M["bone"], (1, 0, 0), (0, -1, 0))
        pave(x - 9, -19, x + 9, -6, [M["block"], M["edge"]])
        knob(c + UP * (Z + 1), gold, 3)
        for k, (w, col) in enumerate(((.5, scarlet_), (.56, green_), (.62, tan))):
            p = c + ray(w) * (R + 3.4) + UP * 8.6
            disc(p, ray(w), 6.4, col, gold, True, 1.4)
    for w in (.44, .53, .64, .9):
        rope(roof(w - off, 1), c + ray(w) * (R + 19), wood)
    fires((x + 23, -16, 0), 5.6, gold, 12)
    jar((-16, 40, 0), .9, hide, red)
    cask((-20, 26, 0), 5.6, 13, (M["plank"], M["beam"]), M["iron"])
    cask((-13, 15, 0), 5.2, 12, (M["plank"], M["beam"]), M["iron"])
    planks((14, -42, 0), M["plank"], 4)


if __name__ == "__main__":
    main(globals(), UNIT)
