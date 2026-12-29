# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Still more houses for the Chinese of The Settlers II - 10th Anniversary, for peoples of the other games: what is dug,
grown, brewed, kept and traded. See `chinese.py` and `chinese_town.py`."""
import math
import numpy as np
from kit import House
import paint
from chinese import END, GLAZE, WOOD, basket, board, crest, gate, hole, jar, lantern, pavilion, plinth, post, rail, swept, tub, vase, walls
from chinese_town import RED, SAND, STONE, SULPHUR, banner, cabbage, panes, sides, stone_lamp, tree
from roman_country import cart, heap, mound, rails
from roman_town import crate

SILKS = [paint.LACQUER.dyed(1.5, .55, .5), paint.CREAM.dyed(.35, .55, .95), paint.CREAM.dyed(1.0, .74, .2), paint.CREAM.dyed(.4, .75, .4), paint.CREAM.dyed(.75, .4, .7)]
RICE = paint.CREAM.dyed(1.05, 1.03, .95)


# Small things

def parasol(h, x, z, high=2.5, r=1.25, tint=SILKS[0], y=0.0, lean=0, sides=10):
    """Of oiled paper, on a pole of bamboo."""
    with h.at(x, y, z, turn=h.rnd(0, 40), lean=lean):
        h.log((0, -.2, 0), (0, high + .1, 0), .055, paint.BAMBOO, paint.GREEN_WOOD, 6)
        h.round([(r, high - .5), (r * .55, high - .16), (.06, high)], tint, sides, repeat=3)
        h.round([(.06, high - .06), (r * .98, high - .52)], tint.dyed(.6, .55, .5), sides, repeat=3)
        h.round([(r * 1.01, high - .57), (r * 1.01, high - .48)], paint.GILT, sides, repeat=4)
        h.ball(0, high + .08, 0, .09, paint.GILT, 6, 4)


def stall(h, x, z, turn, wares, wide=1.9, tint=SILKS[0], y=0.0):
    """A counter with a red cloth, a parasol behind it; `wares`: puts things on it."""
    with h.at(x, y, z, turn=turn):
        h.box((-wide / 2, 0, -.3), (wide / 2, .76, .3), RED, top=paint.FAIR_BOARDS)
        h.box((-wide / 2 - .08, .74, -.38), (wide / 2 + .08, .82, .38), WOOD, top=paint.FAIR_BOARDS, bottom=True)
        with h.on((-wide / 2, .31), (wide / 2, .31)):
            h.flat([(0, .56), (wide, .56), (wide, .74), (0, .74)], paint.GOLD_FRINGE, (0, 0, .01), start=(0, 0))
        parasol(h, 0, -.5, 2.55, 1.3, tint)
        with h.at(0, .82, 0):
            wares()


def silk(h, x, y, z, colour, long=.7, turn=90, r=.11):
    """A roll of cloth."""
    with h.at(x, y, z, turn=turn):
        h.log((-long / 2, r, 0), (long / 2, r, 0), r, colour, colour.dyed(.7, .7, .7), 7)


def junk(h, x, y, z, turn=0.0, size=1.0):
    """A small ship with a high stern and a sail with battens; its bow points to the front."""
    with h.at(x, y, z, turn=turn, size=size):
        hull = paint.FAIR_BOARDS.dyed(.8, .62, .5)
        def shell(k, deep):
            rows = []
            for t in np.linspace(-1, 1, 9):
                w = .82 * k * (1 - .62 * max(t, 0) ** 2.2 - .22 * max(-t, 0) ** 2)
                keel, rim = deep + .5 * max(t, 0) ** 2.5 + .22 * max(-t, 0) ** 2, .95 + .45 * max(t, 0) ** 2 + .6 * max(-t, 0) ** 2.4
                rows.append([(w * a, keel + (rim - keel) * b, t * 2.5 * (k if k < 1 else 1)) for a, b in ((-1, 1), (-.9, .5), (-.45, .08), (.45, .08), (.9, .5), (1, 1))])
            return rows
        out, within = shell(1.0, 0.0), shell(.9, .5)
        h.grid(out, hull)
        h.grid([row[::-1] for row in within], hull.dyed(.6, .55, .5))
        for row, s in ((out[0], -1), (out[-1], 1)):
            flat = [(p[0] * s, p[1]) for p in (row if s > 0 else row[::-1])]
            h.flat(flat, RED if s < 0 else hull.dyed(.8, .8, .8), (0, 0, row[0][2]), (s, 0, 0))
        for e in (0, -1):
            for a, b in zip(out, out[1:]):
                h.beam(a[e], b[e], .1, .1, RED, closed=False)
        # A cabin of mats, the mast and the sail
        rows = [[(math.cos(a) * .66, .62 + math.sin(a) * .85, c) for a in np.linspace(math.pi, 0, 7)] for c in (-1.75, -1.1, -.45)]
        h.grid([row[::-1] for row in rows], paint.BAMBOO_WALL)
        for c, s in ((-1.75, -1), (-.45, 1)):
            h.flat([(math.cos(a) * .64 * s, .62 + math.sin(a) * .83) for a in (np.linspace(0, math.pi, 7) if s > 0 else np.linspace(math.pi, 0, 7))], paint.GLOOM, (0, 0, c + .1 * -s), (s, 0, 0))
        h.log((0, .2, .5), (0, 4.6, .4), .075, WOOD, END, 7)
        cloth = paint.CREAM.dyed(.95, .56, .34)
        line = [(-.95, .95, 1.35), (-1.15, 1.03, 2.15), (-1.3, 1.02, 2.9), (-1.3, .95, 3.6), (-.95, .72, 4.25)]
        with h.at(.1, 0, .45, turn=24):
            points = [[(.08 + .1 * math.sin(math.pi * k / 4), y0 - .1 * (k - 2) * .4, b + (f - b) * k / 4) for b, f, y0 in line] for k in range(5)]
            h.grid(points, cloth)
            h.grid(points[::-1], cloth.dyed(.8, .8, .8))
            for b, f, y0 in line:
                h.beam((.09, y0 + .08, b), (.09, y0 - .08, f), .06, .06, paint.BAMBOO, paint.GREEN_WOOD)


def tuft(h, x, z, y=0.0, size=1.0, tint=(.5, .95, .3)):
    """Young rice."""
    with h.at(x, y, z, turn=h.rnd(0, 90), size=size * h.rnd(.85, 1.15)):
        what = paint.GRAIN.of(fine=110).dyed(*tint)
        for k in range(7):
            a = 2 * math.pi * k / 7 + h.rnd(-.3, .3)
            c, s, far, high = math.cos(a), math.sin(a), h.rnd(.14, .27), h.rnd(.42, .62)
            low, up = [(s * .02 + e * c * .045, -.05, c * .02 - e * s * .045) for e in (-1, 1)], (s * far, high, c * far)
            mid = [(s * far * .55 + e * c * .035, high * .68, c * far * .55 - e * s * .035) for e in (-1, 1)]
            h.face([low[1], low[0], mid[0], up, mid[1]], [what.at(*q) for q in ((.12, 0), (0, 0), (.02, .7), (.06, 1), (.1, .7))], what.picture, what.tint, solid=False)


def field(h, l, r, b, f, rows, tint=(.5, .95, .3), size=1.0):
    """Under water, between low banks of earth."""
    e = .21
    for c in (b, f):
        h.box((l - e, -.3, c - e), (r + e, .23, c + e), paint.MUD)
    for c in (l, r):
        h.box((c - e, -.3, b + e), (c + e, .21, f - e), paint.MUD)
    h.flat([(l, -f), (r, -f), (r, -b), (l, -b)], paint.WATER.of(right=250).dyed(.62, .82, .72), (0, .1, 0), (1, 0, 0), (0, 0, -1))
    n, m = rows
    for i in range(n):
        for k in range(m):
            tuft(h, l + .45 + (r - l - .9) * i / (n - 1) + h.rnd(-.05, .05), b + .45 + (f - b - .9) * k / (m - 1) + h.rnd(-.05, .05), .1, size, tint)


def jars(h, x, z, rows=3, size=.75, y=0.0):
    """One on the other."""
    r = .53 * size
    for k in range(rows):
        for i in range(rows - k):
            jar(h, x + (i - (rows - k - 1) / 2) * r * 2, z, size, y + k * 1.02 * size)


# Dug, grown and brewed

def sulphur_mine():
    """A hill of yellow rock with a red gate and a roof before it; a windlass stands above the shaft."""
    h = House(91)
    rock = paint.GREEN_ROCK.dyed(1.05, .9, .5)
    mound(h, 0, -4.1, 4.0, 3.6, rock, 1.35, 2.5)
    with h.at(0, 0, -.75):
        h.hollow(-1.0, 0, 1.0, 2.4, 2.0, paint.GLOOM)
        for c in (.05, -1.0):
            for s in (-1, 1):
                h.beam((s * 1.08, -.2, c), (s * 1.08, 2.42, c), .24, .24, paint.RED_BEAM, closed=False)
            h.beam((-1.5, 2.52, c), (1.5, 2.52, c), .22, .26, paint.RED_BEAM, END)
        for s in (-1, 1):
            h.beam((s * 1.35, 2.72, -1.2), (s * 1.35, 2.72, .75), .16, .18, WOOD, END)
            h.beam((s * 1.12, 1.95, .1), (s * 1.3, 2.68, .62), .13, .13, WOOD, END)
            # Planks hold back the rock on both sides
            h.box((min(s * 1.15, s * 2.05), -.2, -1.0), (max(s * 1.15, s * 2.05), 2.35, -.82), paint.UPRIGHT)
        with h.on((-1, .18), (1, .18)):
            board(h, .45, 2.36, 1.55, 2.7, paint.HALL_SIGN, .04)
        swept(h, 1.35, .85, 2.75, 4.05, .7, .45, .35, 0, -.2, paint.ROOF_BROWN, r=.14, tail=.2)
        for s in (-1, 1):
            lantern(h, s * 1.55, 1.75, .95, .55, .5)
    rails(h, -2.6, 2.3)
    cart(h, 0, 1.2, 0, SULPHUR, .12)
    # Above the shaft
    with h.at(-.5, 3.15, -4.6):
        plinth(h, .95, .8, .45, top=paint.FAIR_BOARDS, more=.1)
        with h.at(0, .4, 0):
            pavilion(h, 0, 0, .85, .7, 1.75, 2.9, paint.ROOF_BROWN, red=False, over=.4, rise=.28)
            h.box((-.42, .05, -.4), (.42, .07, .4), paint.GLOOM)
            for s in (-1, 1):
                h.beam((s * .62, 0, 0), (s * .62, 1.0, 0), .12, .12, WOOD, END)
            with h.moving("work", "spin", (0, .92, 0), (1, 0, 0), 360, 3.5):
                h.log((-.78, .92, 0), (.78, .92, 0), .1, paint.ROUND_WOOD, END, 8)
                h.log((-.3, .92, 0), (.3, .92, 0), .15, paint.ROPE, paint.ROPE, 8)
                h.beam((.76, .92, 0), (.76, 1.28, 0), .07, .07, WOOD, END)
            h.string((0, .9, .14), (0, .05, .14), .05, paint.ROPE)
    # What came out of it
    heap(h, 2.6, .55, .85, .75, SULPHUR)
    heap(h, 3.35, -.25, .55, .45, SULPHUR.dyed(.9, .9, .9))
    basket(h, -2.1, .75, .42, .5, SULPHUR)
    basket(h, -2.95, .45, .4, .5, SULPHUR)
    basket(h, -2.45, 1.45, .36, .45, None)
    for x, z, r in ((-3.7, -.5, .5), (3.9, -1.3, .6), (1.7, -.35, .35), (-1.75, -.25, .4)):
        h.stone(x, .1, z, r, rock, seed=int(x * 10) + 60)
    with h.at(-3.4, 0, 1.25, turn=25):
        h.beam((0, .03, 0), (0, .06, 1.2), .06, .06, paint.BAMBOO, END)
        h.beam((-.3, .07, 1.2), (.3, .07, 1.2), .07, .07, paint.IRON, END)
    tree(h, 2.6, -5.3, 2.2, 1.75, size=.85)
    h.entry = [0, 0, 2.6]
    return h


def rice_farm():
    """A farmhouse below straw; rice stands in the water before it, which a wheel of bamboo lifts out of the ditch."""
    h = House(92)
    x, z, w, d, low, top = -1.6, -6.3, 2.3, 1.6, .35, 2.75
    plinth(h, w, d, low, x, z)
    walls(h, w, d, low, top, x, z, [hole(2.6, 1.25, 2.0, low)], paint_=paint.WARM_CREAM, frieze=None, posts=(-.55, 1.15))
    s = sides(w, d, x, z)
    with h.on(*s["f"]):
        gate(h, 2.6, 1.25, 2.0, low, paint.PLAIN_DOOR)
        board(h, .45, 1.15, 1.5, 2.2, paint.LATTICE_DOOR.of(bottom=(paint.LATTICE_DOOR.top + paint.LATTICE_DOOR.bottom) / 2))
    for k in "lrb":
        panes(h, s[k], (1.6,), 1.25, 2.15, 1.0, paint.BARS)
    swept(h, w, d, top, 5.6, 1.0, .8, .22, x, z, paint.ROOF_STRAW, paint.STRAW_CREST, .22, 1.25, r=.28, tail=.05, ends=False)
    # The rack where sheaves dry
    with h.at(2.75, 0, -6.6):
        for a in (-1.35, 0, 1.35):
            for e in (-.45, .45):
                h.log((a, -.1, e), (a, 1.75, -.1 * e), .05, paint.BAMBOO, paint.GREEN_WOOD, 5)
        for y in (.9, 1.65):
            h.log((-1.6, y, 0), (1.6, y, 0), .05, paint.BAMBOO, paint.GREEN_WOOD, 5)
        for y in (.92, 1.68):
            for k in range(6):
                with h.at(-1.25 + .5 * k + h.rnd(-.05, .05), y + .06, .02, turn=h.rnd(-15, 15), lean=180 + h.rnd(-4, 4)):
                    h.round([(.07, 0), (.13, .3), (.26, .82)], paint.GRAIN.of(fine=80), 6, repeat=1)
                    h.round([(.09, .02), (.11, .12)], paint.ROPE, 6)
    # Fields and the ditch
    field(h, -4.4, -.35, -3.35, .9, (7, 6))
    field(h, .15, 2.75, -4.9, -2.35, (5, 4), (.95, 1.0, .35), 1.2)
    field(h, .15, 2.75, -1.95, .9, (5, 5), (.6, 1.0, .32), 1.05)
    h.box((3.05, -.3, -5.3), (4.6, .02, 1.3), paint.MUD)
    h.flat([(3.3, -1.25), (4.35, -1.25), (4.35, 5.2), (3.3, 5.2)], paint.WATER.of(right=250).dyed(.75, .95, 1.0), (0, .05, 0), (1, 0, 0), (0, 0, -1))
    # The wheel
    with h.at(3.8, 1.2, -1.9, turn=90):
        with h.moving("work", "spin", (0, 0, 0), (0, 0, 1), 360, 7):
            for s in (-1, 1):
                with h.at(z=s * .22):
                    n = 12
                    for k in range(n):
                        a, b = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
                        h.beam((math.sin(a) * 1.25, math.cos(a) * 1.25, 0), (math.sin(b) * 1.25, math.cos(b) * 1.25, 0), .07, .07, paint.BAMBOO, closed=False)
                    for k in range(4):
                        a = math.pi * k / 4
                        h.beam((math.sin(a) * 1.25, math.cos(a) * 1.25, 0), (-math.sin(a) * 1.25, -math.cos(a) * 1.25, 0), .06, .06, paint.BAMBOO, closed=False)
            for k in range(12):
                a = 2 * math.pi * (k + .5) / 12
                h.log((math.sin(a) * 1.3, math.cos(a) * 1.3, -.32), (math.sin(a + .16) * 1.38, math.cos(a + .16) * 1.38, .32), .085, paint.GREEN_WOOD, paint.GLOOM, 6)
            h.log((0, 0, -.62), (0, 0, .62), .09, paint.ROUND_WOOD, END, 7)
        for s in (-1, 1):
            for e in (-1, 1):
                h.beam((e * .5, -1.4, s * .55), (0, .08, s * .55), .11, .11, WOOD, END)
    with h.at(2.95, 0, -2.15):
        h.beam((.45, 1.9, 0), (-.9, 1.15, 0), .2, .12, paint.BAMBOO, paint.GREEN_WOOD)
        h.beam((-.55, -.1, 0), (-.55, 1.3, 0), .09, .09, paint.BAMBOO, paint.GREEN_WOOD)
    basket(h, 1.3, -5.5, .4, .45, RICE)
    h.sack(.95, -6.5, .36, .7)
    h.sack(1.0, -7.3, .36, .7)
    jar(h, -4.35, -4.3, .7, cover=False)
    tree(h, -4.5, -8.0, 3.0, size=1.0)
    return h


def distillery():
    """Where rice becomes spirit: a great steamer below its own roof, jars in rows, a ball of green twigs over the door."""
    h = House(93)
    x, z, w, d, low, top = -1.7, -4.1, 2.3, 1.9, .35, 3.1
    plinth(h, w, d, low, x, z)
    walls(h, w, d, low, top, x, z, [hole(3.1, 1.35, 2.15, low)], paint_=paint.CREAM, posts=(-.05,), rail=1.15)
    s = sides(w, d, x, z)
    with h.on(*s["f"]):
        gate(h, 3.1, 1.35, 2.15, low, paint.LATTICE_DOOR, two=True)
        board(h, .5, 1.25, 1.9, 2.55, paint.PAPER_WIDE)
    for k in "lb":
        panes(h, s[k], (1.0, 2.8), 1.25, 2.55)
    swept(h, w, d, top, 5.9, .9, .85, .5, x, z, paint.ROOF_PLUM)
    # The sign of a brewer
    a = x - w + 3.1
    h.string((a, 3.2, z + d + .62), (a, 2.95, z + d + .62), .05, paint.ROPE)
    h.ball(a, 2.7, z + d + .62, .28, paint.GRAIN.of(fine=90).dyed(.3, .52, .2), 10, 6)
    # The steamer on its stove
    px, pz = 2.95, -3.9
    h.box((1.0, -.3, -5.75), (4.75, .2, -2.05), paint.RUBBLE, top=paint.PALE_BLOCKS)
    pavilion(h, px, pz, 1.5, 1.5, 3.3, 5.3, paint.ROOF_PLUM, over=.55, rise=.42, half=.35)
    with h.at(px, .2, pz - .1):
        h.round([(1.12, -.1), (1.05, .95), (.8, 1.0)], paint.RUBBLE_FOOT, 12, repeat=4)
        with h.at(0, 0, 1.0):
            h.box((-.38, .02, -.1), (.38, .68, .14), STONE)
            h.panel(-.25, .08, .25, .55, paint.BLAZE, .15, fit=True)
        h.round([(.78, .95), (.88, 1.5)], paint.BANDED, 12, repeat=4)
        h.round([(.92, 1.5), (.92, 1.9)], paint.BAMBOO_WALL.of(fine=80), 12, repeat=3)
        h.round([(.98, 1.88), (.8, 2.12), (.35, 2.34), (.12, 2.38), (.12, 2.5), (0, 2.52)], paint.BAMBOO_WALL.of(fine=80).dyed(.85, .75, .6), 12, repeat=3)
        h.log((.7, 1.75, .25), (1.35, 1.1, 1.25), .06, paint.BAMBOO, paint.GREEN_WOOD, 6)
        h.burst("whitesmoke", (0, 2.5, 0))
    h.burst("fire", (px, .5, pz + 1.05))
    jar(h, px + 1.4, pz + 1.4, .72, .2, cover=False)
    # Jars, full and empty, tubs with what ferments
    jars(h, -2.6, -.95, 3, .74)
    jar(h, -4.15, -.85, .95)
    tub(h, 1.0, -.75, .72, .72, RICE.dyed(.95, .9, .75))
    with h.at(1.0, 0, -.75):
        h.log((.1, .55, .1), (.55, 1.65, .5), .045, paint.BAMBOO, paint.GREEN_WOOD, 5)
    tub(h, 2.65, -.55, .6, .62, paint.CREAM.dyed(.85, .75, .5))
    h.sack(4.1, -1.05, .38, .75)
    h.sack(4.55, -1.75, .38, .72)
    h.pile(4.35, -6.45, 1.5, .13, 4, 3)
    banner(h, -4.75, -.2, 3.9, 0, wide=.75, long=1.8)
    return h


# Kept, traded and shipped

def paved(h, l, r, b, f, high=.12):
    h.box((l, -.3, b), (r, high, f), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)


def market():
    """A paved square behind a red gate with a roof: under parasols they sell porcelain, silk, lanterns and fruit."""
    h = House(94)
    l, r, b, f, y = -4.7, 4.7, -8.6, -.1, .12
    paved(h, l, r, b, f)
    # The gate
    c = f - .55
    for s in (-1, 1):
        post(h, s * 1.55, c, 3.55, y, .19)
        post(h, s * 3.05, c, 2.7, y, .15)
        h.beam((s * 1.3, 2.5, c), (s * 3.35, 2.5, c), .16, .24, paint.RED_BEAM, END)
        swept(h, .72, .12, 2.75, 3.3, .55, .36, .2, s * 2.35, c, paint.ROOF_GREEN, r=.1, tail=.15)
        rail(h, (s * 3.2 if s > 0 else l + .1, c), (r - .1 if s > 0 else s * 3.2, c), y, .72)
        lantern(h, s * 2.3, 1.5, c, .62, .35)
    h.beam((-1.95, 2.72, c), (1.95, 2.72, c), .18, .26, paint.RED_BEAM, END)
    h.beam((-1.95, 3.42, c), (1.95, 3.42, c), .2, .26, paint.RED_BEAM, END)
    with h.on((-1.4, c), (1.4, c)):
        h.flat([(0, 2.85), (2.8, 2.85), (2.8, 3.3), (0, 3.3)], paint.FRIEZE, (0, 0, .05), start=(0, 0))
        board(h, .85, 2.75, 1.95, 3.4, paint.HALL_SIGN, .08)
    with h.on((1.4, c), (-1.4, c)):
        h.flat([(0, 2.85), (2.8, 2.85), (2.8, 3.3), (0, 3.3)], paint.FRIEZE, (0, 0, .05), start=(0, 0))
    swept(h, 1.7, .2, 3.6, 4.6, 1.35, .5, .34, 0, c, paint.ROOF_GREEN, paint.GILT, r=.14, tail=.22)
    for s in (-1, 1):
        rail(h, (s * (r - .1), c if s > 0 else b + .15), (s * (r - .1), b + .15 if s > 0 else c), y, .72)
    # The hall at the end, where the scales hang
    pavilion(h, 0, -7.0, 2.5, 1.15, 2.8, 4.9, paint.ROOF_GREEN, over=.65, rise=.45, half=1.4)
    h.box((-1.9, y, -7.35), (1.9, .95, -6.75), WOOD, top=paint.FAIR_BOARDS)
    for k, x in enumerate((-1.55, -1.2, -.85, -.5)):
        silk(h, x, .95, -7.05, SILKS[k % 5])
    for k, x in enumerate((-1.37, -1.02, -.67)):
        silk(h, x, 1.15, -7.05, SILKS[(k + 3) % 5])
    h.log((.7, .95, -7.05), (.7, 1.9, -7.05), .04, WOOD, END, 6)
    h.beam((.2, 1.86, -7.05), (1.2, 1.86, -7.05), .05, .05, paint.GILT)
    for s in (-1, 1):
        with h.at(.7 + s * .45, 1.25, -7.05):
            h.round([(.05, 0), (.2, .07)], paint.GILT, 8)
            for a in (-1, 1):
                h.string((a * .18, .07, 0), (0, .6, 0), .025, paint.ROPE)
    vase(h, 1.55, -7.05, .6, .95)
    # The stalls
    def porcelain():
        for k, (x, e, s) in enumerate(((-.7, .05, .5), (-.32, -.12, .42), (0, .1, .55), (.36, -.08, .4), (.7, .06, .5))):
            vase(h, x, e, s, area=paint.BLUE_VASE if k % 2 == 0 else paint.RED_VASE)
    def cloths():
        for k in range(5):
            silk(h, -.66 + .33 * k, 0, 0, SILKS[k], .6)
    def fruit():
        for x, c in ((-.6, paint.CREAM.dyed(1.0, .5, .12)), (0, paint.CREAM.dyed(.85, .16, .12)), (.6, paint.CREAM.dyed(.75, .85, .25))):
            basket(h, x, 0, .27, .22, c)
    def sweets():
        for x in (-.55, .1):
            h.round_at((x, 0, 0), [(.26, 0), (.26, .2), (.28, .22), (.28, .4), (0, .5)], paint.BAMBOO_WALL.of(fine=110), 9)
        h.round_at((.62, 0, .05), [(.1, 0), (.17, .1), (.12, .22), (.06, .27), (0, .3)], paint.BLUE_VASE, 8)
    stall(h, -3.35, -5.25, 75, porcelain, tint=SILKS[2], y=y)
    stall(h, -3.25, -2.6, 105, cloths, tint=SILKS[0], y=y)
    stall(h, 3.35, -5.25, -75, fruit, tint=SILKS[1], y=y)
    stall(h, 3.25, -2.6, -105, sweets, tint=SILKS[3], y=y)
    crate(h, 1.7, -5.6, .62, y, 20)
    crate(h, 1.75, -4.95, .55, y, -10, paint.CREAM.dyed(1.0, .5, .12))
    jar(h, -1.75, -5.55, .72, y)
    jar(h, -1.35, -5.0, .6, y)
    h.entry = [0, 0, f + .5]
    return h


def stockyard():
    """A paved place for wares behind fretwork, two green roofs at its end and a crane between them."""
    h = House(95)
    l, r, b, f, y = -4.7, 4.7, -8.4, 0.0, .12
    paved(h, l, r, b, f)
    e = .15
    for p, q in (((l + e, f - e), (-1.5, f - e)), ((1.5, f - e), (r - e, f - e)), ((r - e, f - e), (r - e, b + e)), ((r - e, b + e), (l + e, b + e)), ((l + e, b + e), (l + e, f - e))):
        rail(h, p, q, y, .72)
    for s in (-1, 1):
        h.box((s * 1.5 - .2, -.3, f - .36), (s * 1.5 + .2, 1.15, f + .04), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
        stone_lamp(h, s * 1.5, f - .16, .55, 1.15)
    for s in (-1, 1):
        with h.at(y=y):
            pavilion(h, s * 2.75, -6.6, 1.45, 1.25, 2.6, 4.5, paint.ROOF_GREEN, over=.5, rise=.42, half=.5)
    with h.at(-2.75, y, -6.6):
        for x, z, s in ((-1.0, -.6, .85), (-.1, -.7, .95), (.85, -.6, .8), (-.75, .35, .8), (.3, .3, .9)):
            jar(h, x, z, s)
        basket(h, 1.05, .55, .38, .45, RICE)
    with h.at(2.75, y, -6.6):
        h.box((-1.2, 0, -1.0), (1.2, .12, .2), paint.FAIR_BOARDS)
        for x, z, c in ((-.8, -.6, .12), (0, -.6, .12), (.8, -.6, .12), (-.4, -.62, .82), (.42, -.58, .82)):
            h.sack(x, z, .4, .72, c)
        basket(h, -.85, .65, .4, .48, paint.LUMPS)
        basket(h, .1, .75, .4, .48, SULPHUR)
        basket(h, .95, .6, .38, .48, None)
    # The crane, and what lies ready
    with h.at(0, y, -5.0):
        h.box((-.45, 0, -.45), (.45, .2, .45), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
        h.beam((0, .1, 0), (0, 3.2, 0), .26, .26, paint.RED_BEAM, END)
        with h.moving("work", "swing", (0, 3.2, 0), (0, 1, 0), 28, 5):
            h.beam((0, 3.28, -1.2), (0, 3.28, 2.4), .18, .2, paint.RED_BEAM, END)
            h.beam((0, 2.5, .12), (0, 3.2, 1.3), .12, .12, WOOD, END)
            h.stone(0, 2.7, -1.0, .34, paint.BOULDERS, 1.0, seed=3)
            h.string((0, 3.3, -1.0), (0, 2.95, -1.0), .07, paint.ROPE)
            h.string((0, 3.25, 2.2), (0, 1.75, 2.2), .05, paint.ROPE)
            with h.at(0, .95, 2.2):
                crate(h, 0, 0, .7, 0, 0, None)
                for s in (-1, 1):
                    h.string((s * .34, .5, 0), (0, .85, 0), .05, paint.ROPE)
    h.pile(-3.2, -3.4, 2.0, .14, 4, 4, y=y)
    with h.at(-3.1, y, -1.45):
        for k in range(4):
            h.box((-.95 + .05 * (k % 2), .13 * k, -.42), (.95 - .05 * ((k + 1) % 2), .13 * k + .11, .42), paint.FAIR_BOARDS, bottom=True)
    crate(h, 3.55, -4.0, .8, y, 8)
    crate(h, 2.6, -3.85, .75, y, -6)
    crate(h, 3.15, -3.95, .7, y + .6, 24)
    for i, k in ((0, 0), (1, 0), (2, 0), (.5, 1), (1.5, 1)):
        h.box((2.4 + .62 * i, y + .4 * k, -1.75), (2.97 + .62 * i, y + .4 * k + .39, -1.0), STONE.dyed(1 + .05 * k, 1 + .04 * k, 1))
    h.entry = [0, 0, f + .5]
    return h


def landing():
    """A quay of stone with a warehouse, a crane, a pier, and a junk that lies beside it."""
    h = House(96)
    l, r = -4.5, 4.5
    h.box((l, -.8, -8.0), (r, .16, -.6), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
    for x in (l + .25, -1.55, 1.55, r - .25):
        h.round_at((x, .1, -.85), [(.2, 0), (.17, .42), (.25, .5), (.22, .62), (0, .68)], STONE, 8)
        h.round_at((x, .32, -.85), [(.22, 0), (.23, .1)], paint.ROPE, 8)
    x, z, w, d, low, top = -1.6, -5.3, 2.2, 1.75, .45, 3.1
    plinth(h, w, d, low, x, z)
    walls(h, w, d, low, top, x, z, [hole(2.2, 1.7, 2.15, low)], paint_=paint.CREAM, posts=(-1.15, 1.15))
    s = sides(w, d, x, z)
    with h.on(*s["f"]):
        gate(h, 2.2, 1.7, 2.15, low, paint.IRON_GATE, two=True)
    for k in "lrb":
        panes(h, s[k], (.95, 2.55), 1.35, 2.5, .95, paint.BARS)
    swept(h, w, d, top, 5.8, .95, .85, .5, x, z, paint.ROOF_GREEN)
    for e in (-1, 1):
        lantern(h, x + e * 1.35, 2.2, z + d + .6, .55, .45)
    # The crane
    with h.at(2.75, .16, -2.6):
        for s in (-1, 1):
            h.beam((s * .75, -.1, -.6), (s * .1, 3.3, 0), .17, .17, WOOD, END)
            h.beam((s * .75, -.1, .6), (s * .1, 3.3, 0), .17, .17, WOOD, END)
        with h.moving("work", "swing", (0, 3.35, 0), (0, 1, 0), 24, 5):
            h.beam((0, 2.9, -1.7), (0, 4.6, 3.5), .17, .19, paint.RED_BEAM, END)
            h.stone(0, 2.3, -1.5, .4, paint.BOULDERS, 1.0, seed=6)
            h.string((0, 3.0, -1.5), (0, 2.6, -1.5), .07, paint.ROPE)
            h.string((0, 4.5, 3.35), (0, 2.5, 3.35), .05, paint.ROPE)
            with h.at(0, 1.75, 3.35):
                h.round([(.34, 0), (.44, .5)], paint.BAMBOO_WALL.of(fine=110), 10, repeat=2)
                h.disc(.42, .44, RICE, 10)
                for s in (-1, 1):
                    h.string((s * .42, .5, 0), (0, .78, 0), .04, paint.ROPE)
                    h.string((0, .5, s * .42), (0, .78, 0), .04, paint.ROPE)
    # The pier and the ship
    h.box((-.95, .04, -.65), (.95, .18, 3.1), paint.FAIR_BOARDS, bottom=True)
    for z in (.3, 1.6, 2.9):
        for s in (-1, 1):
            h.log((s * .92, -1.0, z), (s * .92, .75 if z > 2 else .45, z), .12, paint.ROUND_WOOD, END, 7)
    junk(h, -2.75, -.5, 1.85, 0, .92)
    h.string((-1.9, .55, .35), (-.92, .4, .3), .05, paint.ROPE)
    # Wares on the quay
    crate(h, 1.0, -3.6, .75, .16, 12)
    crate(h, 1.15, -4.5, .8, .16, -8)
    crate(h, 1.08, -4.3, .6, .76, 20)
    jar(h, 3.75, -4.9, .85, .16)
    jar(h, 3.0, -5.3, .9, .16)
    jar(h, 3.75, -5.85, .8, .16)
    h.sack(2.1, -5.0, .38, .72, .16)
    h.pile(2.9, -7.2, 2.2, .14, 4, 3, y=.16)
    vase(h, -3.95, -1.6, .75, .16)
    basket(h, -3.2, -1.75, .38, .45, paint.CREAM.dyed(1.0, .5, .12))
    return h


HOUSES = {
    "sulfur-mine": sulphur_mine,
    "rice-farm": rice_farm,
    "distillery": distillery,
    "market": market,
    "stockyard": stockyard,
    "landing": landing,
}
