# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Still more houses for the Africans of The Settlers II - 10th Anniversary, for the Egyptians and Amazons of the third
game: gems, honey, mead and what is brewed from stranger things. See `african.py`."""
import math
import numpy as np
from kit import House
import paint
from african import CLAY, WOOD, basket, drum, jar, leaves, mask, on, pole, porch, sheet, shutter, skull, thatch, tub
from african_town import BREW, DARK, SULPHUR, canopy, kettle, mud_wall, terrace
from roman_country import cart, mound, rails

GEMS = [paint.PLASTER.dyed(*c) for c in ((.25, .85, .8), (.95, .3, .55), (.55, .4, 1.0), (.4, .95, .35))]
HONEY = paint.PLASTER.dyed(1.15, .6, .08)
MEAD = paint.PLASTER.dyed(1.05, .74, .22)
FLOWERS = [paint.PLASTER.dyed(*c) for c in ((1.1, .3, .35), (1.15, .95, .2), (.8, .4, 1.0), (1.1, 1.05, 1.0))]


# Small things

def crystals(h, x, y, z, size=1.0, colour=0, many=5, turn=0.0, lean=0.0, spread=38):
    """Six-sided, they grow out of one place."""
    with h.at(x, y, z, turn=turn, lean=lean, size=size):
        for k in range(many):
            r, high = (.17, 1.15) if k == 0 else (h.rnd(.08, .13), h.rnd(.5, .85))
            with h.at(turn=360 * k / max(many - 1, 1) + h.rnd(-15, 15), lean=0 if k == 0 else h.rnd(spread * .6, spread)):
                h.round([(r * .85, -.12), (r, high * .72), (0, high)], GEMS[(colour + (k == 3)) % 4], 6, repeat=1, smooth=False)


def flowers(h, x, z, size=1.0, many=5, colour=0):
    """A tuft of leaves with blossoms on stalks."""
    leaves(h, x, -.02, z, .75 * size, .6 * size, h.rnd(0, 180), tint=(.85, 1, .7))
    for k in range(many):
        a, r = h.rnd(0, 6.3), h.rnd(.05, .3) * size
        px, pz, y = x + math.sin(a) * r, z + math.cos(a) * r, h.rnd(.5, .85) * size
        h.round_at((px, y - .02, pz), [(.03, 0), (.12 * size, .09), (0, .1)], FLOWERS[(colour + k % 2) % 4], 5)
        h.string((px, 0, pz), (px, y, pz), .03, paint.GRAIN.dyed(.4, .7, .25))


def log_hive(h, x, y, z, long=1.5, r=.27, turn=0.0):
    """A hollow piece of a trunk, closed with straw; the bees go in by a hole in its end."""
    with h.at(x, y, z, turn=turn):
        h.log((0, 0, -long / 2), (0, 0, long / 2), r, paint.BARK, paint.RINGS, 9)
        for c in (-.32, .32):
            with h.at(z=c * long, lean=90):
                h.round([(r + .015, -.06), (r + .03, 0), (r + .015, .06)], paint.ROPE.of(bottom=paint.ROPE.top + 8), 9)
        with h.at(z=long / 2 + .012):
            hole = paint.HOLLOW.dyed(.3, .25, .2)
            line = [(math.cos(2 * math.pi * k / 7) * .08, math.sin(2 * math.pi * k / 7) * .08 - .05) for k in range(7)]
            h.face([(a, b, 0) for a, b in line], [hole.at(.5 + a * 3, .5 + b * 3) for a, b in line], hole.picture, hole.tint, solid=False)


def flask(h, x, y, z, size, colour, long=1.0):
    """Round, with a narrow neck."""
    with h.at(x, y, z, size=size):
        h.round([(.12, 0), (.3, .1), (.36, .3), (.27, .5), (.09, .62), (.08, .62 + .3 * long), (.13, .68 + .3 * long)], colour, 9, repeat=1)
        h.disc(.12, .66 + .3 * long, colour.dyed(.5, .5, .5), 9)


def table(h, x, z, wide, deep, high=.72, turn=0.0):
    with h.at(x, 0, z, turn=turn):
        h.box((-wide / 2, high - .1, -deep / 2), (wide / 2, high, deep / 2), paint.OLD_BOARDS, bottom=True)
        for a in (-1, 1):
            for c in (-1, 1):
                h.log((a * (wide / 2 - .12), -.1, c * (deep / 2 - .1)), (a * (wide / 2 - .12), high - .08, c * (deep / 2 - .1)), .06, WOOD, sides=5)


# The houses

def gem_mine():
    """A red hill where crystals look out of the rock; a mask watches the way in, on a table they are sorted."""
    h = House(77)
    rock = paint.GREEN_ROCK.dyed(1.25, .82, .66)
    mound(h, 0, -4.0, 4.0, 3.7, rock, 1.35, 2.5)
    clay = paint.MUD_BRICKS.dyed(1.0, .9, .82)
    # The way in, of bricks
    with h.at(0, 0, -.65):
        h.hollow(-.95, 0, .95, 2.3, 2.0, paint.DARK_UP.dyed(.5, .42, .36))
        for s in (-1, 1):
            h.box((min(s * .95, s * 1.95), -.3, -.9), (max(s * .95, s * 1.95), 2.3, .12), clay)
            h.round_at((s * 1.45, 2.95, -.35), [(.42, 0), (.3, .35), (.3, .5), (.46, .75)], CLAY, 9)
            with h.at(s * 1.45, 3.64, -.35):
                h.disc(.42, 0, paint.EMBERS, 9)
                h.burst("fire", (0, .05, 0))
        h.box((-1.95, 2.3, -.9), (1.95, 2.95, .12), clay)
        h.box((-2.1, 2.88, -1.0), (2.1, 3.02, .22), paint.STONES)
        with h.on((-1.95, .12), (1.95, .12)):
            h.flat([(0, 2.34), (3.9, 2.34), (3.9, 2.62), (0, 2.62)], paint.ZIGZAG, (0, 0, .02), start=(0, 0))
        mask(h, 0, 2.55, .12, 1.45, lean=6)
        for s in (-1, 1):
            h.log((s * .88, -.2, .0), (s * .88, 2.3, .0), .11, WOOD, sides=7)
        h.log((-.95, 2.24, .0), (.95, 2.24, .0), .11, WOOD, sides=7)
    rails(h, -2.4, 2.3)
    cart(h, 0, 1.45, 3)
    for k, (x, z) in enumerate(((-.2, 1.1), (.22, 1.55), (-.12, 1.9))):
        crystals(h, x, .55, z, .62, k, 5, 40 * k)
    # What grows out of the hill
    for x, y, z, s, c, turn, lean in ((-2.5, 1.75, -1.9, 1.25, 0, -45, 42), (2.45, 2.2, -2.3, 1.45, 2, 48, 38), (-1.2, 3.55, -3.7, 1.2, 1, -30, 18), (1.0, 3.6, -4.6, 1.0, 0, 60, 14),
                                      (-3.45, .9, -3.7, 1.1, 2, -80, 52), (3.6, .8, -3.4, 1.0, 1, 75, 55), (-.6, 2.4, -7.2, 1.3, 3, 180, 45), (2.5, .15, -.7, .8, 1, 20, 12)):
        crystals(h, x, y, z, s, c, 6, turn, lean)
    # The table below a cloth, where they are sorted
    with h.at(-3.2, 0, .85, turn=12):
        table(h, 0, 0, 1.7, .85)
        for k, (x, z) in enumerate(((-.55, .05), (-.05, -.12), (.45, .1))):
            with h.at(x, .72, z):
                h.round([(.18, 0), (.25, .1), (.2, .1)], CLAY, 9)
                crystals(h, 0, .04, 0, .32, k, 5, 30 * k)
        for x, z, y in ((-1.0, .75, 2.05), (1.0, .75, 2.0), (-1.0, -.8, 2.6), (1.0, -.8, 2.65)):
            h.log((x, -.2, z), (x, y, z), .07, WOOD, sides=6)
        sheet(h, ((-1.2, 1.95, 1.0), (1.2, 1.9, 1.0), (1.2, 2.72, -1.0), (-1.2, 2.68, -1.0)), paint.CLOTHS[1], rows=3, sag=.12)
    basket(h, 2.6, .85, .44, .5)
    crystals(h, 2.6, .3, .85, .6, 3, 6)
    basket(h, 3.5, .45, .42, .5)
    crystals(h, 3.5, .3, .45, .6, 0, 6)
    for x, z, r in ((-4.0, -.9, .5), (4.05, -.9, .55), (1.75, 1.75, .3)):
        h.stone(x, r * .4, z, r, rock, seed=int(x * 10) + 70)
    h.log((2.2, 1.1, .15), (2.35, -.05, .35), .045, WOOD, sides=5)
    h.beam((1.9, 1.08, .1), (2.5, 1.12, .2), .08, .08, paint.IRON)
    h.entry = [0, 0, -.2]
    return h


def beekeeper():
    """A hut among flowers; the bees live in hollow logs that hang between posts, below little roofs of straw."""
    h = House(78)
    with h.at(-1.6, 0, -4.6):
        out = drum(h, 2.05, 2.9, foot=paint.GREEN_FOOT, sides=16)
        with h.at(roll=3):
            thatch(h, 3.05, 2.45, 6.3, out(2.6), sides=10, bend=1.25, tip=.1)
        for a in (-70, 90, 180):
            with on(h, out, a, 1.85):
                shutter(h, 0, 0, .8)
    porch(h, -2.25, 1.2, 2.05, 1.0, top=2.65, broad=1.95)
    # Three stands with logs; the hut itself is left of the middle and leaves them room
    for x, z, turn, n in ((2.6, -5.0, 0, 2), (2.9, -1.6, 0, 2), (-3.35, .25, 0, 2)):
        with h.at(x, 0, z, turn=turn):
            for s in (-1, 1):
                for c in (-.62, .62):
                    h.log((s * 1.35, -.2, c), (s * 1.3, 2.3, c * .8), .085, WOOD, sides=6)
                for y in (.85, 1.62):
                    h.log((s * 1.33, y, -.75), (s * 1.33, y, .75), .06, WOOD, sides=5)
            for y in (.92, 1.69):
                for c in (-.36, .36):
                    h.log((-1.55, y, c), (1.55, y, c), .06, WOOD, sides=5)
            for j in range(n):
                for k in range(3):
                    log_hive(h, -.82 + .82 * k + .08 * (j % 2), 1.24 + .77 * j, 0, 1.45 + h.rnd(-.1, .1), .28, h.rnd(-3, 3))
            # The little roof
            for s in (1, -1):
                up = np.array([0, .72, -1.15 * s])
                long = float(np.linalg.norm(up))
                o, right = ((-1.85, 2.38, 1.12), (1, 0, 0)) if s > 0 else ((1.85, 2.38, -1.12), (-1, 0, 0))
                h.flat([(0, 0), (3.7, 0), (3.7, long), (0, long)], paint.STRAW_WALL.of(fine=52), o, right, tuple(up / long))
                h.flat([(0, 0), (3.7, 0), (3.7, long), (0, long)], DARK, (o[0] + 3.7 * right[0], o[1] - .1, o[2]), (-right[0], 0, 0), tuple(up / long))
                h.flat([(0, 0), (3.7, 0), (3.7, .12), (0, .12)], paint.STRAW_WALL.dyed(.7, .6, .5), (o[0], o[1] - .1, o[2]), right)
            h.log((-1.95, 3.1, 0), (1.95, 3.1, 0), .14, paint.STRAW_WALL.dyed(.85, .7, .5), paint.GRAIN, 7)
    # Honey, and what one needs to get it
    table(h, .55, -.9, 1.3, .8)
    jar(h, .2, -.95, .4, .72, (.95, .7, .4), HONEY, band=False)
    jar(h, .65, -.8, .34, .72, (.85, .55, .35), HONEY, band=False)
    with h.at(1.0, .72, -1.0):
        h.round([(.18, 0), (.18, .16)], paint.CLOTHS[0].dyed(1.2, .9, .4), 8)
        h.disc(.18, .16, HONEY, 8)
    for x, z, s in ((-.55, 1.15, .85), (.2, 1.55, .75), (.95, 1.1, .8)):
        jar(h, x, z, s, tint=(.95, .7, .45), what=HONEY)
    with h.at(-1.45, 0, 1.75):
        h.round([(.2, 0), (.26, .3), (.2, .36)], CLAY, 8)
        h.burst("whitesmoke", (0, .5, 0))
    for k, (x, z) in enumerate(((4.55, -.1), (3.5, .5), (2.5, .9), (4.6, -3.2), (1.0, -3.3), (1.25, -6.4), (4.4, -6.5), (-4.6, -1.3), (-4.8, 1.5), (-3.3, 1.75), (-2.2, 2.1), (-4.6, -3.0), (1.95, 1.7))):
        flowers(h, x, z, h.rnd(.9, 1.2), 5, k)
    return h


def meadery():
    """Honey and water ferment in great pots of clay below a roof of straw; the jars of mead stand in the sun."""
    h = House(79)
    with h.at(-1.5, 0, -3.9):
        out = drum(h, 2.5, 3.5, foot=paint.STONE_FOOT, sides=16, gap=(19, 2.08))
        with h.at(roll=-3, lean=1):
            thatch(h, 3.55, 3.0, 7.6, out(3.1), sides=10, bend=1.2, tip=.1)
        for a in (-60, -120, 180):
            with on(h, out, a, 2.2):
                shutter(h, 0, 0, .88)
        porch(h, 2.85, 1.35, 2.15, 1.2, top=2.85, broad=2.2)
        skull(h, 0, 2.7, 2.98, .6)
    door = list(h.entry)
    # The pots below their own roof
    with h.at(3.15, 0, -4.0):
        canopy(h, 2.35, 2.75, 5.3, 6, sides=9, skirts=2, tip=.12, thick=.12)
        pot = CLAY.of(fine=70)
        for x, z, s in ((-.75, -.55, 1.0), (.85, -.5, 1.05), (.05, .8, .95)):
            with h.at(x, 0, z, turn=h.rnd(0, 90), size=s):
                h.round([(.55, -.2), (.82, .55), (.8, 1.05), (.55, 1.45), (.5, 1.52), (.6, 1.6), (.48, 1.6)], pot, 12, repeat=3)
                h.round([(.835, .62), (.835, .9)], paint.ZIGZAG, 12, repeat=3)
                h.disc(.48, 1.55, MEAD, 12)
        h.log((.1, 1.3, .85), (.35, 2.35, 1.15), .05, WOOD, sides=5)
    kettle(h, 1.75, .55, HONEY, 1.05)
    # Honey that waits, mead that is ready
    for x, z, s in ((-4.2, -.2, 1.1), (-3.35, .15, 1.0), (-4.0, .95, .95), (-3.1, 1.05, .85)):
        jar(h, x, z, s)
    tub(h, 3.75, -.3, .8, .7, MEAD)
    h.log((3.75, .5, -.2), (4.15, 1.45, .2), .045, WOOD, sides=5)
    for x, z in ((-.05, 1.65), (.7, 2.05)):
        basket(h, x, z, .42, .5, what=paint.PLASTER.dyed(1.1, .75, .2))
    mud_wall(h, [(4.75, -1.6), (4.8, 1.3), (3.4, 2.1)], .75, .34, knobs=False)
    pole(h, -2.75, -.55, 2.0, .55, 10)
    h.entry = door
    return h


def laboratory():
    """A round tower of mud with a terrace on it; there and before it stand pots, flasks and stones of all colours."""
    h = House(80)
    x, z = -1.3, -4.2
    with h.at(x, 0, z):
        out = drum(h, 2.6, 4.1, foot=paint.DROPS, sides=16, lean=.86)
        floor = terrace(h, out, 4.1)
        for a, y in ((-62, 2.0), (62, 2.0), (180, 2.0), (-120, 3.0), (120, 3.0)):
            with on(h, out, a, y):
                shutter(h, 0, 0, .85)
        # What stands on the roof
        with h.at(0, 4.1, 0):
            for k in range(5):
                a = 2 * math.pi * (k + .5) / 5
                h.log((math.sin(a) * 1.5, -.1, math.cos(a) * 1.5), (math.sin(a) * 1.4, 2.05, math.cos(a) * 1.4), .09, WOOD, sides=6)
            thatch(h, 2.15, 1.85, 4.2, 1.7, skirts=2, sides=10, bend=1.2, tip=.12)
            h.round([(.55, 0), (.6, .5), (.5, .55)], paint.MUD_BRICKS, 10, repeat=3)
            h.round([(.42, .5), (.62, .85), (.5, 1.15), (.42, 1.2)], CLAY, 10, repeat=2)
            h.disc(.44, 1.16, paint.LAKE.dyed(.9, .35, 1.3), 10)
            h.burst("whitesmoke", (0, 1.3, 0))
        for a, c in ((25, 0), (150, 1), (-140, 2)):
            q = math.radians(a)
            crystals(h, math.sin(q) * (out(4.1) - .12), 4.5, math.cos(q) * (out(4.1) - .12), .6, c, 5)
    with h.at(x, 0, 0):
        porch(h, z + 3.0, 1.3, 2.1, 1.1, top=2.8, broad=2.1, picture=paint.SKULL_DOOR)
        mask(h, 0, 2.35, z + 3.06, 1.35, lean=4)
    door = list(h.entry)
    # The place of work: a still, flasks, stones
    for c, y in ((.6, 2.3), (-1.9, 2.3), (-4.4, 2.4)):
        h.log((5.15, -.3, c), (5.15, y, c), .11, WOOD, sides=7)
    sheet(h, ((5.35, 2.2, .95), (5.35, 2.3, -4.75), (.2, 3.8, -5.9), (.2, 3.78, -1.9)), paint.SEWN.dyed(.95, .8, .9), rows=4, sag=.22)
    with h.at(3.5, 0, -3.3):
        clay = paint.MUD_BRICKS.dyed(.85, .72, .64)
        h.round([(1.0, -.3), (.92, .8), (.6, .84)], clay, 12, repeat=4)
        h.box((-.36, 0, .68), (.36, .62, 1.08), clay, top=paint.STONES)
        h.panel(-.24, .05, .24, .48, paint.EMBERS, 1.09, fit=True)
        h.burst("fire", (0, .3, 1.1))
        h.round([(.55, .8), (.72, 1.1), (.55, 1.45), (.3, 1.6), (.3, 1.72)], paint.LIME.dyed(.95, .55, .3), 11, repeat=2)
        h.round([(.36, 1.7), (.3, 1.95), (0, 2.1)], paint.LIME.dyed(.8, .45, .25), 11, repeat=2)
        h.log((.1, 1.95, .1), (.9, 1.75, .75), .06, paint.LIME.dyed(.9, .5, .28), sides=6)
        h.log((.88, 1.78, .72), (1.05, .95, 1.05), .055, paint.LIME.dyed(.9, .5, .28), sides=6)
    table(h, 3.45, -.75, 2.6, .95, .78)
    for a, c, s, colour, long in ((2.5, -.8, .72, GEMS[0], 1), (2.95, -.55, .55, GEMS[1], .6), (3.4, -.9, .85, FLOWERS[1], 1.2), (3.85, -.6, .6, GEMS[3], .8), (4.3, -.85, .75, GEMS[2], 1)):
        flask(h, a, .78, c, s, colour, long)
    kettle(h, 2.2, 1.95, BREW, .85)
    crystals(h, 4.35, 0, 1.45, .85, 1, 6)
    crystals(h, 3.75, 0, 1.75, .65, 0, 5, 30)
    for a, c, s, tint, what in ((-3.95, -.75, .9, (.5, .62, .75), BREW), (-3.45, .15, .8, (.9, .45, .35), paint.LAKE.dyed(.9, .35, 1.3)), (-4.25, .35, .7, (.75, .75, .45), SULPHUR)):
        jar(h, a, c, s, tint=tint, what=what)
    basket(h, .85, .55, .42, .5, what=SULPHUR)
    pole(h, .35, -.7, 2.3, .6, -10)
    h.entry = door
    return h


HOUSES = {"gem-mine": gem_mine, "beekeeper": beekeeper, "meadery": meadery, "laboratory": laboratory}
