# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""More houses for the Romans of The Settlers II - 10th Anniversary: those that the third and the fourth game have
besides. See `roman.py`."""
import math
import numpy as np
from kit import House, unit
import paint
from roman import STONE, amphora, arched, cap, chimney, column, cornice, gabled, hipped, lattice, pediment, vine, walls

WOOD = paint.TIMBER.dyed(.9, .85, .8)
CLOTH = paint.PLASTER
BLACK_RIDGE = paint.RIDGE.dyed(.1, .17, .34)
BALL = paint.GREY_ROCK.of(fine=90)
RED, BLUE, WHITE, YELLOW, GREEN = (.78, .2, .14), (.3, .42, .8), (1, 1, 1), (.95, .75, .3), (.45, .6, .3)


# Small things

def flowers(h, x, y, z, wide=1.0, tints=(RED, YELLOW, WHITE), turn=0.0, box=True):
    """Under a window, or a bed of them."""
    with h.at(x, y, z, turn=turn):
        if box:
            h.box((-wide / 2, -.2, 0), (wide / 2, .02, .26), paint.BOARDS)
        n = max(3, round(wide / .28))
        a = paint.LEAVES
        for s, z0 in ((1, .2), (-1, .08)):
            p = [(-wide / 2, -.02, z0), (wide / 2, -.02, z0), (wide / 2 + .06, .34, z0 + .06 * s), (-wide / 2 - .06, .34, z0 + .06 * s)]
            uv = [a.at(0, .1), a.at(min(wide / a.wide * 1.5, 1), .1), a.at(min(wide / a.wide * 1.5, 1), .45), a.at(0, .45)]
            h.face(p if s > 0 else p[::-1], uv if s > 0 else uv[::-1], a.picture, (1, 1, 1), [(0, .7, .7)] * 4, solid=False)
        for k in range(n):
            h.ball((k + .5) / n * wide - wide / 2 + h.rnd(-.05, .05), h.rnd(.16, .34), .2 + h.rnd(-.06, .06), .075, CLOTH.dyed(*tints[k % len(tints)]), 5, 2)


def awning(h, l, r, y, deep, drop=.7, tints=(RED, WHITE), stripes=None, poles=True, foot=0.0, z=0.0):
    """A striped cloth before the wall one works on, held up by two poles."""
    n = stripes or max(4, round((r - l) / .42))
    out = np.array([0, -drop, deep])
    for k in range(n):
        a, b = l + (r - l) * k / n, l + (r - l) * (k + 1) / n
        c = CLOTH.dyed(*tints[k % len(tints)])
        top, sag = np.array([0, y, z]), np.array([0, -.1, 0])
        rows = [top, top + out * .5 + sag, top + out]
        for p, q in zip(rows, rows[1:]):
            quad = [q + (a, 0, 0), q + (b, 0, 0), p + (b, 0, 0), p + (a, 0, 0)]
            uv = [c.at(0, 0), c.at(.25, 0), c.at(.25, .5), c.at(0, .5)]
            h.face(quad, uv, c.picture, c.tint)
            h.face(quad[::-1], uv[::-1], c.picture, tuple(.6 * t for t in c.tint))
        e = rows[2]
        hang = [e + (a, -.26, 0), e + (b, -.26, 0), e + (b, 0, 0), e + (a, 0, 0)]
        uv = [c.at(0, 0), c.at(.25, 0), c.at(.25, .2), c.at(0, .2)]
        h.face(hang, uv, c.picture, tuple(.92 * t for t in c.tint))
        h.face(hang[::-1], uv[::-1], c.picture, tuple(.6 * t for t in c.tint))
    if poles:
        for x in (l + .06, r - .06):
            h.beam((x, foot - .1, z + deep - .04), (x, y - drop, z + deep - .04), .1, .1, WOOD)


def tree(h, x, z, high=2.6, r=1.15, tint=(1, 1, 1), y=0.0):
    """A small one with a round head, as they stand in courts."""
    with h.at(x, y, z):
        h.log((0, -.1, 0), (.08, high * .55, .04), .13, paint.BARK, sides=6, thin=.7)
        h.log((.06, high * .45, .04), (.45, high * .72, .2), .07, paint.BARK, sides=5, thin=.6)
        h.log((.06, high * .45, .04), (-.38, high * .75, -.15), .07, paint.BARK, sides=5, thin=.6)
        a = paint.LEAVES
        for k in range(9):
            up = -.35 + .25 * (k % 4)
            with h.at(0, high * .72 + up * .6, 0, turn=k * 137.5, lean=h.rnd(-12, 28) - up * 30):
                w, t = r * h.rnd(.75, 1.0), r * h.rnd(.8, 1.1)
                p = [(-w, -t * .6, r * .42), (w, -t * .6, r * .42), (w * .9, t * .7, r * .3), (-w * .9, t * .7, r * .3)]
                uv = [a.at(0, 0), a.at(.9, 0), a.at(.9, .9), a.at(0, .9)]
                n = [unit((q[0] * .7, q[1] + .8, q[2] + .5)) for q in p]
                shade = tuple(c * h.rnd(.8, 1) for c in tint)
                h.face(p, uv, a.picture, shade, n, solid=False)
                h.face(p[::-1], uv[::-1], a.picture, tuple(.8 * c for c in shade), n[::-1], solid=False)


def crate(h, x, z, size=.7, y=0.0, turn=0.0, what=None, high=None):
    """With `what` in it, or closed."""
    a, t = size / 2, high or size * .75
    with h.at(x, y, z, turn=turn):
        h.box((-a, 0, -a), (a, t, a), paint.GATE.of(fine=104 / size), top=paint.BOARDS if what is None else paint.HOLLOW.dyed(.4, .35, .3))
        if what is not None:
            for k in range(9):
                h.ball((k % 3 - 1) * a * .56, t + h.rnd(-.03, .06), (k // 3 - 1) * a * .56, a * .32, what, 5, 3)


def basket(h, x, z, what, r=.4, y=0.0, high=.45):
    with h.at(x, y, z):
        h.round([(r * .75, 0), (r, high)], paint.BALE.of(fine=150), 9, repeat=2)
        h.disc(r * .95, high * .85, what.dyed(.6, .6, .6), 9)
        for k in range(6):
            h.ball(math.cos(k * 1.05) * r * .55, high * .98, math.sin(k * 1.05) * r * .55, r * .33, what, 5, 3)
        h.ball(0, high * 1.15, 0, r * .33, what, 5, 3)


def balls(h, x, z, r=.24, rows=4, paint_=BALL, turn=0.0, y=0.0):
    """Stone balls in a pyramid."""
    with h.at(x, y, z, turn=turn):
        for j in range(rows):
            for a in range(rows - j):
                for b in range(rows - j):
                    h.ball((a - (rows - j - 1) / 2) * r * 2, r + j * r * 1.42, (b - (rows - j - 1) / 2) * r * 2, r, paint_, 7, 4)


def bench(h, x, z, turn=0.0, wide=1.5):
    with h.at(x, 0, z, turn=turn):
        h.box((-wide / 2, .42, -.24), (wide / 2, .56, .24), paint.MARBLE)
        for s in (-1, 1):
            h.box((s * wide * .36 - .12, -.1, -.18), (s * wide * .36 + .12, .42, .18), STONE)


def shutters(h, x, y, wide=.85, high=1.0, plants=None):
    """A window with its wings of wood, on the wall one works on."""
    h.panel(x - wide / 2, y, x + wide / 2, y + high, paint.WOOD_WINDOW, .04, fit=True)
    e = .1
    h.box((x - wide / 2 - e, y + high, 0), (x + wide / 2 + e, y + high + .14, .13), STONE)
    h.box((x - wide / 2 - e, y - .13, 0), (x + wide / 2 + e, y, .17), STONE)
    if plants:
        flowers(h, x, y - .06, .05, wide * 1.05, plants)


def low_wall(h, points, high=.85, wide=.3, stone=paint.STONES):
    for k, (a, b) in enumerate(zip(points, points[1:])):
        a, b = np.array([a[0], 0, a[1]], float), np.array([b[0], 0, b[1]], float)
        with h.at(*a, turn=-math.degrees(math.atan2(b[2] - a[2], b[0] - a[0]))):
            long = np.linalg.norm(b - a)
            h.box((-wide / 2, -.3, -wide / 2), (long + wide / 2 - .01 * k, high, wide / 2 - .01 * k), stone)
            h.box((-wide / 2 - .06, high, -wide / 2 - .06), (long + wide / 2 + .06 - .01 * k, high + .1 + .012 * k, wide / 2 + .06 - .01 * k), STONE)


def laundry(h, a, b, y=2.0, tints=(WHITE, RED, WHITE, BLUE)):
    """A line between two places with cloths on it."""
    a, b = np.array([a[0], y, a[1]], float), np.array([b[0], y, b[1]], float)
    h.string(a, b, .05, paint.ROPE)
    long = np.linalg.norm(b - a)
    with h.at(*a, turn=-math.degrees(math.atan2(b[2] - a[2], b[0] - a[0]))):
        x = .25
        for t in tints:
            w, d = h.rnd(.45, .7), h.rnd(.6, .95)
            if x + w > long - .1:
                break
            c = CLOTH.dyed(*t)
            p = [(x, -d, .06), (x + w, -d - .04, .0), (x + w, 0, 0), (x, 0, 0)]
            uv = [c.at(0, 0), c.at(.4, 0), c.at(.4, .5), c.at(0, .5)]
            h.face(p, uv, c.picture, c.tint)
            h.face(p[::-1], uv[::-1], c.picture, tuple(.8 * v for v in c.tint))
            x += w + .14


# Where people live

def cottage():
    """One floor, a kitchen beside it and a garden with a bench."""
    h = House(41)
    walls(h, 2.2, 1.8, 3.0, -.3, -2.3, holes=[h.gap(2.5, 1.15, 2.1)], peaks=(None, 4.6, None, 4.6))
    gabled(h, -2.5, 1.9, 1.8, 3.0, 4.65, z=-2.3)
    with h.on((-2.5, -.5), (1.9, -.5)):
        arched(h, 2.5, 1.15, 2.1)
        shutters(h, .95, 1.25, .9, 1.0, (RED, YELLOW, WHITE))
        lattice(h, 3.85, 1.35, .5)
    with h.on((-2.5, -4.1), (-2.5, -.5)):
        shutters(h, 1.8, 1.25)
        lattice(h, 1.8, 3.1, .45)
    with h.on((1.9, -4.1), (-2.5, -4.1)):
        lattice(h, 1.2, 1.5)
        lattice(h, 3.1, 1.5)
    # The kitchen
    walls(h, .95, 1.3, 2.2, 2.85, -2.7, sides="frb", peaks=(None, None, None, None))
    top, low = (1.75, 3.05), (4.15, 2.05)
    long = math.hypot(low[0] - top[0], top[1] - low[1])
    h.flat([(0, 0), (3.3, 0), (3.3, long), (0, long)], paint.TILES, (low[0], low[1], -1.05), (0, 0, -1), (top[0] - low[0], top[1] - low[1], 0), start=(0, 0))
    h.flat([(0, 0), (3.3, 0), (3.3, long), (0, long)], paint.DARK_ALONG, (low[0], low[1] - .16, -4.35), (0, 0, 1), (top[0] - low[0], top[1] - low[1], 0))
    h.flat([(0, 0), (3.3, 0), (3.3, .18), (0, .18)], paint.TILES.of(top=490).dyed(.8, .75, .7), (low[0], low[1] - .18, -1.05), (0, 0, -1), start=(0, 0))
    for z in (-1.05, -4.35):
        h.beam((low[0], low[1] - .08, z), (top[0], top[1] - .08, z), .16, .22, paint.PLASTER, paint.PLASTER)
    for z in (-1.4, -4.0):
        p = [(1.9, 2.2, z), (3.8, 2.2, z), (1.9, 2.95, z)]
        h.face(p if z > -2 else p[::-1], [STONE.at(0, 0), STONE.at(.8, 0), STONE.at(0, .4)][::1 if z > -2 else -1], STONE.picture, STONE.tint)
    with h.on((3.8, -1.4), (3.8, -4.0)):
        lattice(h, 1.3, 1.0, .5)
    with h.on((1.9, -1.4), (3.8, -1.4)):
        shutters(h, .95, 1.0, .75, .85)
    chimney(h, 3.1, 2.1, -3.5, 1.9, .7)
    # Before it: a wall around the garden, a tree, a bench, jars
    low_wall(h, [(-1.0, .9), (-3.0, .9), (-3.0, -.9)], .55, .26)
    for x, z, t in ((-1.5, .35, (RED, YELLOW)), (-2.3, .35, (WHITE, YELLOW))):
        flowers(h, x, .05, z, .8, t, box=False)
    h.bush(-2.45, -.05, .42)
    tree(h, 3.0, .15, 2.7, 1.0, (.95, 1, .85))
    bench(h, 1.6, .05, 0, 1.3)
    amphora(h, .95, .1, size=.75)
    amphora(h, 3.9, -.9, size=.7)
    h.barrel(2.45, -1.0, .32, .8, open=paint.WATER)
    h.entry = [0, 0, .2]
    return h


def dwelling():
    """Two floors and a wing that comes forward, a court with a tree, a balcony."""
    h = House(42)
    walls(h, 2.9, 1.8, 5.4, -.7, -3.6, holes=[h.gap(3.6, 1.25, 2.3)], peaks=(None, 7.1, None, 7.1))
    gabled(h, -3.6, 2.2, 1.8, 5.4, 7.15, z=-3.6)
    with h.on((-3.6, -1.8), (2.2, -1.8)):
        arched(h, 3.6, 1.25, 2.3)
        shutters(h, 1.35, 1.35, .9, 1.05, (YELLOW, WHITE, RED))
        for x in (.8, 2.2, 3.6):
            shutters(h, x, 3.55, .75, 1.15)
    with h.on((-3.6, -5.4), (-3.6, -1.8)):
        for x in (.9, 2.7):
            lattice(h, x, 3.7)
            lattice(h, x, 1.4)
        lattice(h, 1.8, 5.6, .45)
    with h.on((2.2, -5.4), (-3.6, -5.4)):
        for x in (1.0, 2.9, 4.8):
            lattice(h, x, 3.7)
            lattice(h, x, 1.4)
    # The balcony of wood above the door
    h.box((-3.7, 3.0, -1.8), (1.55, 3.16, -.75), paint.BEAM, top=paint.BOARDS, bottom=True)
    for x in (-3.5, -1.75, 1.3):
        h.beam((x, -.2, -.88), (x, 5.15, -.88), .17, .17, WOOD, closed=False)
    h.beam((-3.75, 3.85, -.88), (1.45, 3.85, -.88), .12, .12, WOOD)
    h.beam((-3.75, 5.1, -.88), (1.45, 5.1, -.88), .16, .18, WOOD)
    for x in np.linspace(-3.3, 1.1, 14):
        h.beam((x, 3.16, -.88), (x, 3.82, -.88), .06, .06, WOOD, closed=False)
    h.beam((-3.62, 3.85, -.88), (-3.62, 3.85, -1.8), .1, .12, WOOD)
    flowers(h, -2.6, 3.95, -.95, 1.3, (RED, WHITE), box=True)
    flowers(h, -.4, 3.95, -.95, 1.5, (RED, YELLOW), box=True)
    # The wing: one gable to the front
    walls(h, 1.35, 2.3, 4.0, 3.15, -2.6, peaks=(5.3, None, None, None), sides="frb")
    gabled(h, -4.9, -.3, 1.35, 4.0, 5.35, x=3.15, along="z", ends=(.2, .35), over=.4)
    h.wall((4.5, -4.9), (1.8, -4.9), 4.0, paint.PLASTER, 3.9, (), 5.3)
    with h.on((1.8, -.3), (4.5, -.3)):
        shutters(h, 1.35, 1.35, .95, 1.1, (WHITE, YELLOW, RED))
        h.panel(1.35 - .42, 3.3, 1.35 + .42, 4.16, paint.ROUND_PANE, .03, fit=True)
    with h.on((4.5, -.3), (4.5, -4.9)):
        for x in (1.1, 2.4, 3.7):
            lattice(h, x, 1.5)
    chimney(h, -2.7, 5.9, -4.2, 2.2, .8)
    chimney(h, 3.9, 3.9, -3.9, 2.1, .7)
    # The court
    low_wall(h, [(-1.2, 1.7), (-4.0, 1.7), (-4.0, -1.5)], .9)
    for x in (-1.2, 1.2):
        h.box((x - .24, -.3, 1.46), (x + .24, 1.5, 1.94), paint.STONES)
        h.box((x - .32, 1.5, 1.38), (x + .32, 1.64, 2.02), STONE)
        h.round_at((x, 1.62, 1.7), [(.12, 0), (.24, .16), (.24, .3), (.0, .46)], paint.WHITE_MARBLE, 8)
    low_wall(h, [(1.2, 1.7), (2.6, 1.7)], .9)
    for k, z in enumerate((1.35, .35, -.65)):
        h.box((-.6, -.2, z - .42), (.6, .05, z + .42), paint.FLAGS)
    tree(h, -2.7, .5, 3.1, 1.25)
    bench(h, -2.6, -.55 + 1.75, 0, 1.4)
    flowers(h, 2.6, .05, .35, 2.4, (RED, YELLOW, WHITE), box=False)
    h.bush(4.0, .35, .5)
    # A well
    with h.at(1.75, 0, .75):
        h.round([(.5, -.2), (.5, .6), (.56, .62), (.56, .74), (.4, .74), (.4, .45)], paint.COBBLES.of(fine=80), 10, repeat=2)
        h.disc(.4, .5, paint.WATER.dyed(.7, .8, .9), 10)
        for s in (-1, 1):
            h.beam((s * .48, .6, 0), (s * .48, 1.6, 0), .09, .09, WOOD)
        h.log((-.56, 1.55, 0), (.56, 1.55, 0), .08, paint.BEAM, sides=6)
        h.string((0, 1.5, .02), (0, .75, .02), .04, paint.ROPE)
    amphora(h, -.95, -.3, size=.8)
    h.entry = [0, 0, -1.2]
    return h


def insula():
    """Three floors around a stair tower: shops below, a balcony, a gallery under the roof."""
    h = House(43)
    x, z, w, d = -.5, -4.2, 3.7, 2.7
    l, r, f, b = x - w, x + w, z + d, z - d
    walls(h, w, d, 7.9, x, z, holes=[h.gap(-l, 1.35, 2.4)])
    hipped(h, w, d, 8.0, 10.0, 1.0, x, z, over=.55)
    cornice(h, w, d, 2.95, x, z, .2, .14)
    cornice(h, w, d, 5.45, x, z, .2, .14)
    cornice(h, w, d, 7.56, x, z, .2, .16)
    with h.on((l, f), (r, f)):
        arched(h, -l, 1.35, 2.4)
        # The shops: open fronts, a counter, an awning
        for m, tints, what in ((1.65, (RED, WHITE), CLOTH.dyed(.8, .3, .12)), (6.15, (BLUE, WHITE), CLOTH.dyed(.5, .6, .2))):
            h.panel(m - .85, .1, m + .85, 2.2, paint.HOLLOW.dyed(.6, .5, .45), .02, fit=True)
            h.box((m - 1.02, -.1, 0), (m - .85, 2.35, .12), STONE)
            h.box((m + .85, -.1, 0), (m + 1.02, 2.35, .12), STONE)
            h.box((m - 1.1, 2.2, 0), (m + 1.1, 2.42, .16), STONE)
            h.box((m - .85, -.1, .02), (m + .85, .85, .42), paint.PLANK_GATE.of(fine=110), top=paint.BOARDS)
            awning(h, m - 1.15, m + 1.15, 2.75, 1.25, .65, tints, z=.12)
            for k in range(3):
                basket(h, m - .5 + k * .5, .24, (what, CLOTH.dyed(*YELLOW), CLOTH.dyed(.55, .2, .4))[k], .2, .85, .2)
        for k, m in enumerate((1.0, 2.45, 4.95, 6.4)):
            shutters(h, m, 3.6, .8, 1.2, (RED, WHITE, YELLOW) if k in (0, 3) else None)
        # The balcony
        h.box((3.05, 3.15, 0), (4.35, 3.3, .85), STONE, bottom=True)
        for s in (3.2, 4.2):
            h.beam((s, 2.75, .08), (s, 3.15, .7), .16, .16, STONE)
        h.panel(3.3, 3.3, 4.1, 5.05, paint.PLANK_DOOR, .03, fit=True)
        for q in np.linspace(3.12, 4.28, 7):
            h.round_at((q, 3.3, .76), [(.05, 0), (.08, .2), (.04, .5)], paint.WHITE_MARBLE, 6)
        h.box((3.03, 3.8, .66), (4.37, 3.92, .86), STONE)
        # The gallery: arches side by side
        for k in range(5):
            m = .92 + k * 1.39
            h.panel(m - .62, 5.75, m + .62, 7.45, paint.ARCADE.of(left=2, right=66, top=244), .03, fit=True)
    for (a, c, long) in (((l, b), (l, f), 2 * d), ((r, b), (l, b), 2 * w), ((r, f), (r, b), 2 * d)):
        with h.on(a, c):
            n = 3 if long < 6 else 4
            for k in range(n):
                q = (k + .5) * long / n
                lattice(h, q, 1.2, .55)
                shutters(h, q, 3.6, .75, 1.15)
                lattice(h, q, 6.0, .55)
    for a, c in ((l, f), (r, f), (r, b), (l, b)):
        h.box((a - .2, 0, c - .2), (a + .2, 7.7, c + .2), paint.PILASTER.of(fine=42))
    # The tower with the stairs
    tx, tz, t = 3.9, -4.9, 1.25
    walls(h, t, 1.5, 9.4, tx, tz, sides="frb", band=paint.BAND)
    hipped(h, t, 1.5, 9.5, 11.0, 0, tx, tz, over=.4)
    cornice(h, t, 1.5, 9.08, tx, tz, .2, .14)
    with h.on((tx - t, tz + 1.5), (tx + t, tz + 1.5)):
        for y in (1.4, 4.2, 7.2):
            lattice(h, t, y, .55)
    with h.on((tx + t, tz + 1.5), (tx + t, tz - 1.5)):
        for y in (1.4, 4.2):
            lattice(h, 1.5, y, .55)
        for q in (.85, 2.15):
            h.panel(q - .5, 7.0, q + .5, 8.7, paint.ARCADE.of(left=2, right=66, top=244), .03, fit=True)
    chimney(h, -2.6, 8.4, -5.4, 2.3, .85)
    # What lies before it
    h.box((-4.3, -.3, -1.5), (3.3, .06, -.1), paint.FLAGS)
    crate(h, 3.9, -2.4, .8, turn=12)
    crate(h, 4.0, -2.45, .6, .6, turn=-15, what=CLOTH.dyed(.8, .3, .12))
    h.barrel(4.6, -1.7, .4, .95)
    amphora(h, 3.75, -1.5)
    tree(h, -4.75, -.9, 2.9, 1.1, (.9, 1, .8))
    laundry(h, (r + .1, -2.1), (tx + t, -3.3), 5.2)
    h.entry = [0, 0, -.6]
    return h


# Temples and healers

def snake(h, x, z, high=3.2, y=0.0, size=1.0):
    """The healers' sign: a staff with a snake around it."""
    gold = paint.PLASTER.dyed(.95, .72, .25)
    with h.at(x, y, z, size=size):
        h.box((-.42, -.2, -.42), (.42, .3, .42), STONE)
        h.box((-.3, .3, -.3), (.3, .5, .3), STONE)
        h.log((0, .4, 0), (0, high, 0), .075, paint.BEAM, sides=6)
        h.ball(0, high + .1, 0, .15, gold, 7, 4)
        last = None
        for k in range(29):
            a, t = k * .62, k / 28
            r = .2 + .05 * math.sin(k * .5)
            q = np.array([math.sin(a) * r, .62 + t * (high - 1.0), math.cos(a) * r])
            if last is not None:
                h.log(last, q, .07 - .035 * (1 - t) ** 2, gold, gold, 5)
            last = q
        out = unit((math.sin(28 * .62), .25, math.cos(28 * .62)))
        h.log(last, last + out * .26, .085, gold, gold, 5, .6)


def healer():
    """A hall with a portico, a pool beside it and beds of herbs."""
    h = House(44)
    x, z, w, d = -.6, -3.7, 2.4, 2.1
    f = z + d
    h.box((x - w - .5, -.3, z - d - .3), (x + w + .5, .2, .55), paint.FLAGS, top=paint.MARBLE)
    h.box((-1.3, -.3, .55), (1.3, .1, 1.0), paint.FLAGS)
    with h.at(0, .2, 0):
        walls(h, w, d, 4.3, x, z, holes=[h.gap(w - x, 1.35, 2.4)], band=paint.BLUE_BAND, low=0)
        with h.on((x - w, f), (x + w, f)):
            arched(h, w - x, 1.35, 2.4, step=False)
            for q in (.95, 4.3):
                h.panel(q - .42, 1.5, q + .42, 2.9, paint.BLUE_PANES, .03, fit=True)
                h.box((q - .54, 2.9, 0), (q + .54, 3.04, .12), STONE)
                h.box((q - .54, 1.36, 0), (q + .54, 1.5, .16), STONE)
        for a, c, long in (((x - w, z - d), (x - w, f), 2 * d), ((x + w, f), (x + w, z - d), 2 * d), ((x + w, z - d), (x - w, z - d), 2 * w)):
            with h.on(a, c):
                for q in (long * .27, long * .73):
                    h.panel(q - .36, 1.6, q + .36, 2.8, paint.BLUE_PANES, .03, fit=True)
                    h.box((q - .46, 2.8, 0), (q + .46, 2.93, .12), STONE)
                    h.box((q - .46, 1.47, 0), (q + .46, 1.6, .15), STONE)
        for a, c in ((x - w, z - d), (x + w, z - d)):
            h.box((a - .2, 0, c - .2), (a + .2, 4.3, c + .2), paint.PILASTER.of(fine=48))
        # The portico
        for k in range(4):
            column(h, x - w + .1 + k * (2 * w - .2) / 3, .1, 3.9, .24)
        h.box((x - w - .3, 3.9, f - .1), (x + w + .3, 4.3, .5), paint.WAVES.of(fine=115), ends=paint.WAVES.of(fine=115), bottom=True)
        h.box((x - w - .42, 4.3, z - d - .15), (x + w + .42, 4.45, .62), STONE)
        high = pediment(h, x - w - .45, x + w + .45, 4.45, paint.VASES, .6, .4)
        gabled(h, z - d, .25, w + .35, 4.6, 4.45 + high - .2, x=x, along="z", ends=(.15, 0), over=.3)
        h.face([(x + w + .3, 4.4, z - d), (x - w - .3, 4.4, z - d), (x, 4.4 + high - .3, z - d)], [STONE.at(0, 0), STONE.at(1, 0), STONE.at(.5, .7)], STONE.picture, STONE.tint)
    # The pool with its warm water
    with h.at(3.55, 0, -2.0):
        for r0, r1, y in ((1.02, 1.42, .62),):
            h.round([(r1 + .1, -.2), (r1 + .1, .06), (r1, .1), (r1, y - .12), (r1 + .08, y - .08), (r1 + .08, y), (r0, y), (r0, .1)], paint.WHITE_MARBLE, 16, repeat=3)
        h.disc(1.04, .44, paint.WATER.dyed(.75, .95, 1.0), 16)
        h.round([(.3, .1), (.16, .3), (.12, .9), (.44, 1.12), (.46, 1.2), (.3, 1.16)], paint.WHITE_MARBLE, 10, repeat=2)
        h.disc(.4, 1.17, paint.WATER.dyed(.85, 1, 1), 10)
        h.burst("smoke", (0, .8, 0))
    # Herbs
    for a, c, t in ((3.0, .55, (WHITE, YELLOW)), (4.35, .55, ((.6, .35, .75), WHITE)), (3.0, 1.55, (YELLOW, RED)), (4.35, 1.55, ((.6, .35, .75), (.4, .5, .85)))):
        h.box((a - .58, -.2, c - .36), (a + .58, .22, c + .36), paint.BOARDS, top=paint.HOLLOW.dyed(.35, .25, .18))
        flowers(h, a, .2, c - .02, 1.05, t, box=False)
        flowers(h, a, .2, c + .02, 1.05, t[::-1], box=False, turn=180)
    snake(h, -3.1, 1.4, 3.4)
    amphora(h, 1.75, .75, .2, .7, (.75, .8, .95))
    amphora(h, 2.15, 1.25, 0, .85)
    bench(h, -3.75, -.6, 90, 1.5)
    h.bush(-3.7, -2.4, .5)
    h.bush(-3.6, -4.3, .6)
    h.entry = [0, .1, .8]
    return h


def round_temple():
    """A round hall in a ring of columns; the fire in it burns under an open roof."""
    h = House(45)
    z, steps = -5.0, ((5.3, .22), (4.95, .44), (4.6, .66))
    with h.at(0, 0, z):
        low = -.3
        for k, (r, y) in enumerate(steps):
            h.round([(r, low), (r, y)], paint.FLAGS, 26, repeat=9)
            h.ring(steps[k + 1][0] if k < 2 else 0.0, r, y, paint.MARBLE if k == 2 else paint.FLAGS, 26)
            low = y - .05
    y = .66
    # The stairs to its door
    for k in range(4):
        h.box((-1.6, -.3, -.6), (1.6, y - .165 * k, .15 + .32 * k), paint.FLAGS, top=paint.MARBLE)
    for s in (-1, 1):
        h.box((s * 1.95 - .35, -.3, -1.0), (s * 1.95 + .35, y + .25, 1.2), paint.WHITE_MARBLE, ends=paint.WHITE_MARBLE)
        with h.at(s * 1.95, y + .25, .8):
            h.round([(.22, 0), (.12, .14), (.1, .5), (.36, .74), (.38, .84), (.28, .8)], paint.IRON.dyed(1, .82, .45), 10)
            h.disc(.32, .81, paint.FIRE.of(bottom=110), 8)
            h.burst("fire", (0, .86, 0))
    with h.at(0, y, z):
        # The hall: a wall all around but for the door
        r, high, gate = 2.75, 4.3, 19
        for s in ((gate, 360 - gate),):
            h.round([(r, 0), (r, .06)], paint.COBBLES, 26, half=s, repeat=8)
            h.round([(r, .06), (r, .06 + paint.BAND.high)], paint.BAND, 26, half=s, repeat=9)
            h.round([(r, .06 + paint.BAND.high), (r, high)], paint.PLASTER, 26, half=s, repeat=7)
        half, front = r * math.sin(math.radians(gate)), r * math.cos(math.radians(gate))
        with h.on((-half - .02, front), (half + .02, front)):
            m = half + .02
            h.panel_hole((0, 0, 2 * m, high), h.gap(m, 1.3, 2.5), paint.PLASTER)
            arched(h, m, 1.3, 2.5, step=False)
            h.panel(m - .5, 2.95, m + .5, 3.85, paint.EAGLE, .06, fit=True)
        for turn in range(50, 341, 40):
            with h.at(turn=turn):
                lattice_at = r * math.cos(math.radians(7)) + .02
                with h.at(z=lattice_at):
                    lattice(h, 0, 1.8, .6)
        # The ring of columns, but none before the door
        for k in range(12):
            a = math.radians(30 * k + 15)
            with h.at(math.sin(a) * 4.05, 0, math.cos(a) * 4.05, turn=30 * k + 15):
                column(h, 0, 0, high, .27, sides=8)
        # What they carry
        h.round([(3.75, high), (4.38, high)], STONE, 26, repeat=8)
        h.round([(4.38, high), (4.38, high + .46)], paint.WAVES.of(fine=100), 26, repeat=16)
        h.round([(3.75, high + .46), (3.75, high)], paint.WAVES.of(fine=100), 26, repeat=14)
        h.round([(4.38, high + .46), (4.58, high + .54), (4.58, high + .66)], STONE, 26, repeat=8)
        h.round([(4.72, high + .5), (4.72, high + .66)], paint.TILES.of(top=490).dyed(.8, .75, .7), 26, repeat=8)
        roof = paint.TILES
        slope = math.hypot(4.72 - 2.6, 1.15)
        h.round([(4.72, high + .66), (2.6, high + 1.81)], roof.of(top=roof.bottom - slope * roof.fine), 26, repeat=8)
        h.round([(4.7, high + .5), (2.7, high + 1.5)][::-1], paint.DARK_ALONG.dyed(.6, .6, .6), 20)
        # A band of windows above it, then the upper roof with its eye
        upper = high + 1.6
        h.round([(2.62, upper), (2.62, upper + 1.25)], paint.PLASTER, 26, repeat=6)
        for k in range(12):
            with h.at(turn=30 * k + 15):
                h.panel(-.34, upper + .3, .34, upper + 1.08, paint.LATTICE, 2.66, fit=True)
                h.box((-.76, upper, 2.5), (-.6, upper + 1.2, 2.74), STONE)
        h.round([(2.7, upper + 1.2), (2.86, upper + 1.28), (2.86, upper + 1.42)], STONE, 26, repeat=6)
        h.round([(3.05, upper + 1.3), (3.05, upper + 1.45)], paint.TILES.of(top=490).dyed(.8, .75, .7), 26, repeat=6)
        h.round([(3.05, upper + 1.45), (.72, upper + 2.95)], roof.of(top=roof.bottom - 2.77 * roof.fine), 26, repeat=6)
        crown = upper + 2.95
        for k in range(8):
            with h.at(turn=45 * k):
                h.box((-.08, crown - .1, .56), (.08, crown + .62, .74), STONE)
        h.disc(.74, crown, paint.HOLLOW.dyed(.4, .3, .25), 14)
        h.round([(.84, crown + .6), (.9, crown + .7), (.9, crown + .8)], paint.IRON.dyed(1, .82, .4), 14, repeat=3)
        h.round([(.9, crown + .8), (.62, crown + 1.15), (.2, crown + 1.42), (.08, crown + 1.5), (.16, crown + 1.66), (.05, crown + 1.85), (0, crown + 1.9)], paint.GILDED, 14, repeat=3)
        h.burst("smoke", (0, crown + .5, 0))
    # Offerings and trees
    for x, c, t in ((-3.4, .5, None), (-3.95, 0.0, (.8, .62, .4)), (3.5, .35, None)):
        amphora(h, x, c, size=1.0, tint=t or (.86, .5, .34))
    basket(h, 2.95, .9, CLOTH.dyed(*YELLOW), .36)
    basket(h, 3.7, 1.0, CLOTH.dyed(.8, .25, .15), .36)
    for s in (-1, 1):
        cypress(h, s * 5.4, -.9, 4.2 + s * .2)
    h.entry = [0, .1, 1.3]
    return h


def cypress(h, x, z, high=4.0, r=.62):
    with h.at(x, 0, z):
        h.log((0, -.2, 0), (0, .6, 0), .13, paint.BARK, sides=6)
        a = paint.LEAVES
        for k in range(6):
            with h.at(turn=60 * k + h.rnd(-8, 8)):
                line = [(.35, r * .75), (high * .3, r), (high * .65, r * .72), (high, .06)]
                for (y0, q0), (y1, q1) in zip(line, line[1:]):
                    p = [(-q0 * .72, y0, q0 * .6), (q0 * .72, y0, q0 * .6), (q1 * .72, y1, q1 * .6), (-q1 * .72, y1, q1 * .6)]
                    k0, k1 = y0 / high, y1 / high
                    uv = [a.at(.5 - q0 * .5, k0 * .9), a.at(.5 + q0 * .5, k0 * .9), a.at(.5 + q1 * .5, k1 * .9), a.at(.5 - q1 * .5, k1 * .9)]
                    h.face(p, uv, a.picture, (.55, .72, .5), [unit((v[0], .5, v[2])) for v in p], solid=False)
                    h.face(p[::-1], uv[::-1], a.picture, (.4, .55, .38), [unit((v[0], .5, v[2])) for v in p[::-1]], solid=False)


# Soldiers and what they fight with

def standard(h, x, z, y=0.0, high=3.6, turn=0.0):
    """The eagle on its pole."""
    with h.at(x, y, z, turn=turn):
        h.log((0, -.2, 0), (0, high, 0), .06, paint.BEAM, sides=6)
        e = paint.EAGLE
        for flip in (False, True):
            p = [(-.55, high - .25, .02), (.55, high - .25, .02), (.55, high + .95, .02), (-.55, high + .95, .02)]
            uv = [e.at(0, .1), e.at(1, .1), e.at(1, 1), e.at(0, 1)]
            h.face(p[::-1] if flip else p, uv[::-1] if flip else uv, e.picture, (1, 1, 1), solid=False)
        # A cloth hangs from a bar below it
        h.beam((-.42, high - .42, .06), (.42, high - .42, .06), .07, .07, paint.BEAM)
        c = CLOTH.dyed(*RED)
        p = [(-.36, high - 1.5, .1), (0, high - 1.62, .12), (.36, high - 1.5, .1), (.36, high - .45, .06), (-.36, high - .45, .06)]
        uv = [c.at(0, .1), c.at(.25, 0), c.at(.5, .1), c.at(.5, .8), c.at(0, .8)]
        h.face(p, uv, c.picture, c.tint)
        h.face([(a, b, d - .03) for a, b, d in p[::-1]], uv[::-1], c.picture, tuple(.8 * v for v in c.tint))


def dummy(h, x, z, turn=0.0, spin=False):
    """A man of straw to hit."""
    def body():
        h.round([(.16, .95), (.34, 1.15), (.38, 1.6), (.3, 1.95), (.12, 2.02)], paint.BALE.of(fine=130), 8, repeat=2)
        h.round([(.39, 1.3), (.39, 1.38)], paint.ROPE.of(bottom=paint.ROPE.top + 8), 8)
        h.round([(.1, 2.0), (.2, 2.12), (.22, 2.3), (.14, 2.46), (0, 2.5)], paint.SACK, 8, repeat=2)
        h.beam((-.85, 1.78, 0), (.85, 1.78, 0), .1, .1, paint.BEAM)
        with h.at(-.78, 1.5, .1):
            h.shield(0, 0, .36, .02, ((.75, .2, .12), (.9, .75, .4)))
        h.log((.78, 1.2, .1), (.8, 2.5, .1), .05, paint.BRIGHT, sides=5)
    with h.at(x, 0, z, turn=turn):
        h.log((0, -.2, 0), (0, 1.1, 0), .1, paint.BARK, sides=6)
        for a in (0, 90):
            with h.at(turn=a + 45):
                h.beam((-.45, .04, 0), (.45, .04, 0), .12, .12, paint.BEAM)
        if spin:
            with h.moving("work", "spin", (0, 0, 0), (0, 1, 0), 360, 5):
                body()
        else:
            body()


def target(h, x, z, turn=0.0):
    with h.at(x, 0, z, turn=turn, lean=-10):
        for s in (-1, 1):
            h.beam((s * .55, -.1, -.05), (s * .35, 2.0, -.05), .1, .1, paint.BEAM)
        with h.at(0, 1.25, 0, lean=90):
            h.round([(.8, -.02), (.8, .16)], paint.BALE.of(fine=120), 14, repeat=4)
            h.disc(.8, .16, paint.BALE_END, 14)
            for r, y, t in ((.58, .175, RED), (.38, .185, WHITE), (.18, .195, RED)):
                h.disc(r, y, CLOTH.dyed(*t), 12)
        for a, b in ((.12, 1.42), (-.25, 1.1), (.05, 1.18)):
            h.beam((a, b, .15), (a + .08, b + .12, .85), .035, .035, paint.BRIGHT)
    with h.at(x, 0, z, turn=turn):
        h.beam((0, -.1, -1.0), (0, 1.75, -.3), .1, .1, paint.BEAM)


def weapons(h, x, z, turn=0.0, wide=2.0):
    """A rack with spears and shields."""
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.beam((s * wide / 2, -.1, 0), (s * wide / 2, 1.5, 0), .12, .12, paint.BEAM)
            h.beam((s * wide / 2, .04, -.4), (s * wide / 2, .04, .4), .12, .1, paint.BEAM)
        for y in (.55, 1.4):
            h.beam((-wide / 2 - .1, y, 0), (wide / 2 + .1, y, 0), .09, .09, paint.BEAM)
        for k in range(5):
            a = (k - 2) * wide * .2
            h.log((a, .05, .22), (a + h.rnd(-.05, .05), 2.35, -.12), .035, paint.BRIGHT, sides=5)
            h.round_at((a, 2.3, -.12), [(.03, 0), (.08, .1), (0, .4)], paint.IRON, 4)
        for k in range(3):
            with h.at((k - 1) * wide * .32, .62, .3, lean=-12):
                h.shield(0, 0, .34, .02, (((.75, .2, .12), (.9, .75, .4)), ((.3, .42, .8), (.95, .95, .9)), ((.75, .2, .12), (.9, .75, .4)))[k])


def training():
    """A hall for recruits between two low towers; they practise before it."""
    h = House(46)
    x, z, w, d = -.4, -4.0, 2.7, 1.7
    f = z + d
    stone = paint.STONES
    walls(h, w, d, 3.9, x, z, holes=[h.gap(w - x, 1.4, 2.4)], paint_=paint.PLASTER, band=paint.CAMP_BOARDS.of(top=406, fine=78))
    gabled(h, x - w, x + w, d, 4.0, 5.9, z=z, ends=(-.1, -.1), paint_=paint.BLACK_TILES, over=.5, crest=BLACK_RIDGE)
    with h.on((x - w, f), (x + w, f)):
        h.door(w - x, 1.4, 2.4, paint.GREAT_GATE)
        for q in (1.2, 4.95):
            h.shield(q, 2.75, .42, .05)
            h.window(q, 1.35, .75, .85, paint.GRATE)
    with h.on((x + w, z - d), (x - w, z - d)):
        for q in (1.3, 2.7, 4.1):
            lattice(h, q, 2.0)
    # The towers
    for s, high in ((-1, 5.6), (1, 6.6)):
        with h.at(x + s * (w + .75), 0, z + .3):
            r = 1.15
            for a, b in (((-r, r), (r, r)), ((r, r), (r, -r)), ((r, -r), (-r, -r)), ((-r, -r), (-r, r))):
                h.wall(a, b, high - 1.7, stone, -.3)
                with h.on(a, b):
                    lattice(h, r, 1.6, .5)
            h.box((-r - .12, high - 1.72, -r - .12), (r + .12, high - 1.5, r + .12), STONE)
            for a in (-1, 1):
                for c in (-1, 1):
                    h.beam((a * (r - .1), high - 1.5, c * (r - .1)), (a * (r - .1), high - .2, c * (r - .1)), .2, .2, paint.BEAM, closed=False)
            for turn in (0, 90, 180, 270):
                with h.at(turn=turn):
                    h.box((-r, high - 1.5, r - .14), (r, high - .85, r), paint.BOARDS)
                    h.beam((-r - .1, high - .32, r - .1), (r + .1, high - .32, r - .1), .18, .18, paint.BEAM)
            hipped(h, r, r, high, high + 1.35, 0, over=.45, paint_=paint.BLACK_TILES, crest=BLACK_RIDGE)
            h.round_at((0, high + 1.3, 0), [(.1, 0), (.16, .16), (.05, .32), (0, .7)], paint.IRON, 7)
    # The court: a palisade on both sides, open to the front
    for a, b in (((-4.5, -2.6), (-4.5, 1.6)), ((4.3, -2.6), (4.3, 1.6)), ((-4.5, 1.6), (-3.2, 2.1)), ((4.3, 1.6), (3.0, 2.1))):
        a, b = np.array(a), np.array(b)
        n = max(2, round(np.linalg.norm(b - a) / .36))
        for k in range(n + 1):
            q = a + (b - a) * k / n
            high = h.rnd(1.15, 1.35)
            h.log((q[0], -.2, q[1]), (q[0], high, q[1]), .17, paint.BARK, sides=6)
            h.round_at((q[0], high, q[1]), [(.17, 0), (0, .3)], paint.LOG_END.dyed(.95, .9, .8), 6)
    dummy(h, -2.9, .1, 20)
    dummy(h, -1.75, 1.7, 35, spin=True)
    target(h, 3.0, -.6, -18)
    weapons(h, 2.5, 1.35, -14, 1.7)
    standard(h, -1.35, -1.6)
    standard(h, 1.35, -1.6)
    h.entry = [0, 0, -1.6]
    return h


def powder_mill():
    """Balls for catapults and what makes them fly: a mortar works, a kettle boils, barrels wait far from the fire."""
    h = House(47)
    x, z, w, d = -.8, -2.9, 2.2, 2.0
    f = z + d
    for a, b, holes, peak in (((x - w, f), (x + w, f), [h.gap(w - x, 1.3, 2.2)], None), ((x + w, f), (x + w, z - d), [], 5.6), ((x + w, z - d), (x - w, z - d), [], None), ((x - w, z - d), (x - w, f), [], 5.6)):
        h.wall(a, b, 1.5, paint.STONES, -.3, holes)
        h.wall(a, b, 3.5, paint.PLASTER.dyed(.92, .88, .82), 1.5, holes, peak)
        with h.on(a, b):
            long = 2 * (w if a[1] == b[1] else d)
            h.beam((0, 1.5, .02), (long, 1.5, .02), .2, .2, paint.BEAM) if not holes else None
    for a, b in ((x - w, f), (x + w, f), (x + w, z - d), (x - w, z - d)):
        h.beam((a, -.2, b), (a, 3.5, b), .28, .28, paint.BEAM, closed=False)
    with h.on((x - w, f), (x + w, f)):
        h.door(w - x, 1.3, 2.2, paint.PLANK_DOOR)
        h.beam((0, 3.4, .02), (2 * w, 3.4, .02), .22, .22, paint.BEAM)
        h.window(1.05, 1.75, .8, .8, paint.GRATE)
    with h.on((x - w, z - d), (x - w, f)):
        h.window(2.0, 1.9, .8, .8, paint.GRATE)
        h.beam((2.0, 3.5, .02), (2.0, 5.3, .02), .18, .18, paint.BEAM)
    gabled(h, x - w, x + w, d, 3.5, 5.5, z=z, paint_=paint.TILES.dyed(.8, .7, .68), board=paint.BEAM)
    chimney(h, x - 1.2, 4.0, z - .9, 2.7, 1.0, paint.STONES)
    # The open shed: roof of iron plates
    for a, c in ((4.6, -.4), (4.6, -4.2), (1.9, -.4)):
        h.beam((a, -.3, c), (a, 2.7, c), .24, .24, WOOD, closed=False)
    h.beam((1.4, 2.75, -.4), (4.9, 2.75, -.4), .22, .22, WOOD)
    h.beam((4.6, 2.75, -4.5), (4.6, 2.75, .1), .22, .22, WOOD)
    top, low = (1.4, 3.75), (5.1, 2.7)
    long = math.hypot(low[0] - top[0], top[1] - low[1])
    plate = paint.RUST.of(fine=60)
    up = (top[0] - low[0], top[1] - low[1], 0)
    h.flat([(0, 0), (4.9, 0), (4.9, long), (0, long)], plate, (low[0], low[1] + .08, .2), (0, 0, -1), up, start=(0, 0))
    h.flat([(0, 0), (4.9, 0), (4.9, long), (0, long)], paint.DARK_ALONG, (low[0], low[1] - .08, -4.7), (0, 0, 1), up)
    for c in (.2, -4.7):
        h.beam((low[0], low[1], c), (top[0], top[1], c), .12, .2, WOOD)
    h.beam((low[0], low[1], .25), (low[0], low[1], -4.75), .12, .2, WOOD)
    for c in np.linspace(-4.4, 0, 5):
        h.beam((low[0], low[1] + .13, c), (top[0], top[1] + .13, c), .08, .06, paint.IRON.dyed(.7, .6, .55))
    # In it the kettle over its fire and the mortar whose pestle goes up and down
    with h.at(3.3, 0, -3.2):
        h.round([(.85, -.2), (.8, .75), (.62, .8)], paint.STONES, 11, repeat=2)
        with h.at(turn=-25):
            h.panel(-.28, .08, .28, .6, paint.FIRE, .84, fit=True)
        h.round([(.5, .78), (.68, 1.0), (.7, 1.35), (.62, 1.4), (.56, 1.2)], paint.IRON.dyed(.75, .7, .68), 12, repeat=3)
        h.disc(.6, 1.28, CLOTH.dyed(.75, .66, .2), 12)
        h.burst("smoke", (0, 1.5, 0))
    with h.at(3.3, 0, -1.3):
        h.round([(.42, -.1), (.5, .7), (.36, .7), (.3, .45)], paint.PALE, 10, repeat=2)
        for s in (-1, 1):
            h.beam((s * .72, -.1, 0), (s * .72, 2.4, 0), .16, .16, WOOD, closed=False)
        h.beam((-.85, 2.35, 0), (.85, 2.35, 0), .18, .18, WOOD)
        h.beam((-.75, 1.5, 0), (-.12, 1.5, 0), .1, .12, WOOD)
        h.beam((.12, 1.5, 0), (.75, 1.5, 0), .1, .12, WOOD)
        with h.moving("work", "slide", (0, 0, 0), (0, 1, 0), .55, 1.2):
            h.log((0, .5, 0), (0, 2.2, 0), .1, paint.BRIGHT, sides=7)
            h.round([(.19, .42), (.19, .8)], paint.IRON, 8, repeat=2)
            h.disc(.19, .8, paint.IRON, 8)
    # Balls, barrels, yellow and black heaps
    balls(h, 2.7, 1.25, .3, 4, BALL, 14)
    balls(h, 4.35, 1.0, .22, 3, paint.IRON.dyed(.7, .7, .75), -20)
    for a, c, t in ((-3.5, .1, None), (-2.6, .15, None), (-3.1, .95, paint.PLASTER.dyed(.16, .15, .17))):
        h.barrel(a, c, .42, 1.0, open=t)
    h.barrel(-3.05, .12, .4, .95, 1.0)
    for a, c, t, r in ((-1.75, 1.2, (.95, .84, .3), .62), (4.5, -.3 + 2.8, (.2, .19, .21), .55)):
        with h.at(a, 0, c):
            h.round([(r, 0), (r * .7, r * .42), (r * .25, r * .74), (0, r * .8)], CLOTH.dyed(*t), 9, repeat=2, wild=.1)
            for k in range(6):
                h.stone(math.cos(k * 1.1) * r * .95, .05, math.sin(k * 1.1) * r * .95, .12, paint.GREY_ROCK.dyed(*t), seed=k)
    crate(h, 1.3, .35, .75, turn=10, what=BALL)
    h.entry = [0, 0, -.4]
    return h


def catapult(h, x, z, turn=0.0, arm=True, wheels=(0, 1, 2, 3), wood=paint.BEAM):
    """Half or wholly built."""
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.beam((s * .75, .62, -1.6), (s * .75, .62, 1.6), .24, .28, wood)
            h.beam((s * .75, .7, -.1), (s * .75, 1.95, .35), .2, .2, wood)
            h.beam((s * .75, .7, 1.2), (s * .75, 1.95, .35), .16, .16, wood)
        for c in (-1.45, -.4, 1.45):
            h.beam((-.75, .66, c), (.75, .66, c), .2, .2, wood)
        h.beam((-.95, 1.98, .35), (.95, 1.98, .35), .22, .22, wood)
        for c in (-1.05, 1.05):
            h.beam((-1.15, .52, c), (1.15, .52, c), .13, .13, paint.IRON)
        for k, (a, c) in enumerate(((-1.05, -1.05), (1.05, -1.05), (-1.05, 1.05), (1.05, 1.05))):
            if k in wheels:
                h.wheel(a, .52, c, .52, turn=90 if a > 0 else -90, wood=wood)
        if arm:
            h.log((0, .82, .0), (0, 1.85, -2.0), .11, paint.BRIGHT, sides=6)
            h.round_at((0, 1.86, -2.12), [(.12, 0), (.32, .16), (.27, .16), (.0, .06)], paint.BOARDS, 8)
            h.log((-.7, .85, 0), (.7, .85, 0), .17, paint.ROPE.of(fine=60), sides=7)


def works():
    """The great hall where catapults are built; one is, before its gate."""
    h = House(48)
    x, z, w, d = -.3, -5.0, 3.5, 2.9
    f, b, l, r = z + d, z - d, x - w, x + w
    walls(h, w, d, 4.3, x, z, holes=[h.gap(-l, 2.7, 3.1)], paint_=paint.PLASTER)
    # Its gable of planks looks to the front
    p = [(l, 4.3), (r, 4.3), (x, 7.6)]
    for q, side in ((f, 1), (b, -1)):
        h.flat([(a * side, c) for a, c in (p if side > 0 else [p[1], p[0], p[2]])], paint.UP.dyed(.95, .85, .75), (0, 0, q), (side, 0, 0))
    gabled(h, b, f, w, 4.3, 7.5, x=x, along="z", ends=(.35, .7), over=.5, board=paint.BEAM)
    with h.on((l, f), (r, f)):
        h.hollow(-l - 1.35, 0, -l + 1.35, 3.1, 1.6, floor=paint.BOARDS)
        # Two wings of the gate stand open
        for s in (-1, 1):
            with h.at(-l + s * 1.4, 0, .1, turn=s * 62):
                a, c = (0, 1.3) if s > 0 else (-1.3, 0)
                h.box((a, .02, -.05), (c, 3.0, .05), paint.PLANK_GATE.of(fine=52))
                for y in (.5, 2.4):
                    h.box((a, y, .05), (c, y + .16, .09), paint.IRON)
        h.beam((-l - 1.75, 3.24, .06), (-l + 1.75, 3.24, .06), .26, .3, paint.BEAM)
        h.beam((0, 4.3, .06), (2 * w, 4.3, .06), .28, .3, paint.BEAM)
        for s in (-1, 1):
            h.beam((w + s * w * .5, 4.4, .06), (w, 5.9, .06), .2, .2, paint.BEAM)
            h.beam((-l + s * 1.55, -.2, .06), (-l + s * 1.55, 3.2, .06), .3, .24, paint.BEAM, closed=False)
        # The hook with which the parts are lifted
        h.beam((w, 6.35, -.6), (w, 6.35, 1.7), .22, .26, paint.BEAM)
        h.round_at((w, 6.0, 1.45), [(.0, 0), (.16, .05), (.16, .2), (0, .25)], paint.IRON, 8)
        h.string((w, 6.1, 1.45), (w, 4.5, 1.45), .05, paint.ROPE)
        h.log((w - .5, 4.45, 1.45), (w + .5, 4.4, 1.45), .13, paint.BARK, sides=6)
        for q in (.75, 2 * w - .75):
            h.window(q, 1.7, .7, .9, paint.GRATE)
    for a, c in (((l, b), (l, f)), ((r, f), (r, b))):
        with h.on(a, c):
            for q in (1.0, 2.9, 4.8):
                shutters(h, q, 1.9, .85, 1.1)
            for q in (0.1, 1.95, 3.85, 5.7):
                h.box((q - .2, -.2, 0), (q + .2, 3.3, .35), STONE)
                h.box((q - .16, 3.3, 0), (q + .16, 3.8, .2), STONE)
    # A smithy leans on the right side
    with h.at(r, 0, -5.6):
        for c in (1.3, -1.3):
            h.beam((1.55, -.2, c), (1.55, 2.2, c), .2, .2, WOOD, closed=False)
        up, long = (-1.9, 1.0, 0), math.hypot(1.9, 1.0)
        h.flat([(0, 0), (3.2, 0), (3.2, long), (0, long)], paint.TILES, (1.9, 2.15, 1.6), (0, 0, -1), up, start=(0, 0))
        h.flat([(0, 0), (3.2, 0), (3.2, long), (0, long)], paint.DARK_ALONG, (1.9, 2.0, -1.6), (0, 0, 1), up)
        h.box((.1, -.1, -1.2), (1.0, 1.0, -.2), paint.STONES, top=paint.FIRE.of(top=60, bottom=110))
        h.log((.95, -.1, .7), (.95, .5, .7), .26, sides=7)
        h.box((.6, .5, .52), (1.3, .72, .88), paint.IRON)
        chimney(h, .5, 1.0, -.7, 3.2, .7, paint.PALE)
        h.burst("fire", (.55, 1.05, -.45))
    # Before it
    catapult(h, 0, .55, 180, arm=True, wheels=(0, 1, 2))
    h.wheel(1.72, .52, 1.75, .52, turn=70, lean=-14)
    h.pile(-3.4, -.2, 2.6, .19, 4, 4, turn=80, paint=paint.BARK)
    for k in range(4):
        h.box((2.7, .02 + .16 * k, -1.55 + .05 * k), (4.9, .15 + .16 * k, -.35 - .04 * k), paint.BOARDS, ends=paint.PLANK_ENDS)
    balls(h, 3.6, .75, .24, 3)
    h.wheel(-3.62, .5, 1.45, .5, turn=-25, lean=-16)
    h.wheel(-2.95, .5, 1.62, .5, turn=-12, lean=-20)
    h.entry = [0, 0, -1.6]
    return h


HOUSES = {
    "small-residence": cottage, "residence": dwelling, "large-residence": insula, "healer": healer, "large-temple": round_temple,
    "training": training, "ammo-maker": powder_mill, "vehicle-hall": works,
}
