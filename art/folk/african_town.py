# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""More houses for the Africans of The Settlers II - 10th Anniversary, for the peoples of the other games that are shown
as Africans: where they live, pray, heal and arm themselves. See `african.py`."""
import math
import numpy as np
from kit import House
import paint
from african import CLAY, WOOD, basket, drum, jar, leaves, mask, on, pole, porch, sheet, shield, shutter, skin, skull, thatch
from roman_town import catapult

SULPHUR = paint.WHITE_MARBLE.dyed(.95, .74, .12)
BREW = paint.LAKE.dyed(.55, 1.0, .25)
STICKS = paint.OLD_BEAM.dyed(1.05, .95, .85)
DARK = paint.STRAW_WALL.dyed(.42, .38, .34)
SAND = paint.MUD.dyed(1.0, .86, .66)


# Small things

def mud_wall(h, points, high=1.0, wide=.4, band=True, knobs=True, mud=paint.MUD):
    """A low wall with a round top, a painted line on its outer side: to the right of whoever sees it from outside."""
    for a, b in zip(points, points[1:]):
        a, b = np.array([a[0], 0, a[1]], float), np.array([b[0], 0, b[1]], float)
        long = float(np.linalg.norm(b - a))
        with h.at(*a, turn=-math.degrees(math.atan2(b[2] - a[2], b[0] - a[0]))):
            line = [(wide * .62, -.3), (wide * .5, high * .8), (wide * .28, high), (-wide * .28, high), (-wide * .5, high * .8), (-wide * .62, -.3)]
            for (z0, y0), (z1, y1) in zip(line, line[1:]):
                s = math.hypot(z1 - z0, y1 - y0)
                h.flat([(0, 0), (long, 0), (long, s), (0, s)], mud, (0, y0, z0), (1, 0, 0), (0, y1 - y0, z1 - z0))
            if band and high > .7:
                h.flat([(.2, 0), (long - .2, 0), (long - .2, .26), (.2, .26)], paint.ZIGZAG.of(fine=110), (0, high * .42, wide * .575), (1, 0, 0), (0, 1, -.1))
    for x, z in points:
        r = wide * .72
        h.round_at((x, 0, z), [(r * 1.15, -.3), (r, high + .12), (r * .6, high + .26), (0, high + .3)], mud, 9)
        if knobs:
            h.ball(x, high + .42, z, .15, paint.BONE, 7, 4)


def palisade(h, points, high=1.8, every=.34, r=.12, ropes=(.5, .85)):
    """Pointed stakes beside each other, tied together."""
    for (ax, az), (bx, bz) in zip(points, points[1:]):
        long = math.hypot(bx - ax, bz - az)
        n = max(1, round(long / every))
        for k in range(n + 1):
            t = k / n
            x, z, y = ax + (bx - ax) * t, az + (bz - az) * t, high * h.rnd(.88, 1.1)
            with h.at(x, 0, z, turn=h.rnd(0, 360), lean=h.rnd(-3, 3)):
                h.round([(r, -.3), (r * .92, y - .3), (0, y)], STICKS.of(fine=60), 5, repeat=1)
        for q in ropes:
            h.beam((ax, high * q, az), (bx, high * q, bz), r * 2.3, .1, paint.ROPE, closed=False)


def kettle(h, x, z, brew=paint.LAKE, size=1.0, smoke=True):
    """A pot that hangs from three sticks over a fire."""
    with h.at(x, 0, z, size=size):
        for k in range(7):
            a = 2 * math.pi * k / 7
            h.stone(math.sin(a) * .62, .06, math.cos(a) * .62, .19, paint.STONES, seed=k)
        h.disc(.55, .04, paint.EMBERS, 9)
        for k in range(3):
            a = 2 * math.pi * (k + .25) / 3
            h.log((math.sin(a) * .95, -.1, math.cos(a) * .95), (-math.sin(a) * .1, 2.05, -math.cos(a) * .1), .055, WOOD, sides=5)
        h.string((0, 1.9, 0), (0, 1.12, 0), .05, paint.ROPE)
        iron = paint.IRON.dyed(.6, .58, .6)
        h.round([(.0, .34), (.32, .4), (.5, .66), (.46, .95), (.52, 1.04), (.45, 1.04), (.42, .9)], iron, 11, repeat=2)
        h.disc(.44, .94, brew, 11)
        h.burst("fire", (0, .1, 0))
        if smoke:
            h.burst("smoke", (0, 1.2, 0))


def cloths(h, a, b, long=.95, wide=.62, first=0):
    """A line between two places, painted cloths hang on it."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    h.string(a, b, .05, paint.ROPE)
    d = b - a
    far = float(np.linalg.norm(d))
    n = max(1, int((far - .3) / (wide + .12)))
    with h.at(*a, turn=-math.degrees(math.atan2(d[2], d[0]))):
        for k in range(n):
            x = .2 + k * (wide + .12)
            t = (x + wide / 2) / far
            y = d[1] * t
            c, deep = paint.CLOTHS[(k + first) % 3], long * h.rnd(.8, 1.1)
            p = [(x, y - deep, .07), (x + wide, y - deep, .0), (x + wide, y, 0), (x, y, 0)]
            uv = [c.at(*q) for q in ((0, 0), (1, 0), (1, 1), (0, 1))]
            h.face(p, uv, c.picture, c.tint)
            h.face([(u, v, w - .02) for u, v, w in p[::-1]], uv[::-1], c.picture, tuple(.7 * v for v in c.tint))


def granary(h, x, z, size=1.0, turn=0.0):
    """A little round store that stands on feet, out of the way of the mice."""
    with h.at(x, 0, z, turn=turn, size=size):
        for k in range(4):
            a = math.pi * (k + .5) / 2
            h.log((math.sin(a) * .72, -.2, math.cos(a) * .72), (math.sin(a) * .66, .75, math.cos(a) * .66), .12, WOOD, sides=6)
            h.round_at((math.sin(a) * .66, .62, math.cos(a) * .66), [(.1, 0), (.26, .06), (.1, .12)], paint.STONES, 7)
        h.disc(1.02, .74, paint.OLD_BOARDS.dyed(.6, .55, .5), 12, down=True)
        with h.at(0, .74, 0):
            h.round([(1.02, 0), (1.02, .12), (.9, .12)], paint.OLD_BOARDS, 12, repeat=3)
            out = drum(h, .92, 1.45, foot=None, wall=paint.MUD.of(fine=80), sides=12, lean=.94, low=.1)
            h.round([(out(.75) + .015, .72), (out(.98) + .015, .98)], paint.ZIGZAG.of(fine=110), 12, repeat=6)
            with h.at(roll=-4):
                thatch(h, 1.42, 1.2, 2.85, out(1.3), skirts=2, sides=7, bend=1.2, tip=.16, knob=False)
            with on(h, out, 0, .28, 2):
                h.panel(-.24, 0, .24, .5, paint.OLD_BOARDS.dyed(.6, .5, .45), .03, fit=True)
        for s in (-1, 1):
            h.log((s * .16, -.1, 1.55), (s * .16, 1.0, .98), .05, WOOD, sides=5)
        for k in range(3):
            t = .25 + .25 * k
            h.log((-.2, -.1 + 1.1 * t, 1.55 - .57 * t), (.2, -.1 + 1.1 * t, 1.55 - .57 * t), .04, WOOD, sides=5)


def beams(h, out, high, n, skip=(), long=.5):
    """Ends of beams that look out of a round wall below its top."""
    for k in range(n):
        a = 360 * (k + .5) / n
        if any(abs((a - s + 180) % 360 - 180) < 180 / n for s in skip):
            continue
        a, e = math.radians(a), out(high)
        h.log((math.sin(a) * (e - .1), high, math.cos(a) * (e - .1)), (math.sin(a) * (e + long), high - .03, math.cos(a) * (e + long)), .1, WOOD, paint.RINGS, 6)


def terrace(h, out, high, floor=paint.FLAGS.dyed(.9, .8, .7), edge=.45, sides=16):
    """A flat roof with a rim of mud; returns the height one stands at."""
    e = out(high)
    h.round([(e, high), (e + .06, high + edge), (e - .22, high + edge + .03), (e - .3, high - .1)], paint.MUD, sides, repeat=sides // 2)
    h.disc(e - .1, high - .08, floor, sides)
    return high - .08


def canopy(h, r, low, top, posts, sides=10, bend=1.15, far=.78, skirts=3, gate=0.0, thick=.13, tip=.11):
    """A roof of straw on posts, open below; `gate`: half of the gap between the posts at its front, in degrees."""
    thatch(h, r, low, top, r * .96, skirts=skirts, sides=sides, bend=bend, tip=tip)
    # What one sees when one stands below it
    n = sides * 2
    h.round([(r * .14, top - (top - low) * .22), (r * .6, low + (top - low) * .42), (r * .97, low + .06)], DARK, n, repeat=sides // 2)
    for k in range(posts):
        a = math.radians(gate + (360 - 2 * gate) * k / (posts - 1 if gate else posts))
        x, z = math.sin(a) * r * far, math.cos(a) * r * far
        h.log((x, -.3, z), (x * .98, low + (top - low) * (1 - far) * .8, z * .98), thick, WOOD, sides=7, thin=.9)


# Where people live

def cottage():
    """One hut, a kitchen in the open and a garden behind stakes."""
    h = House(61)
    with h.at(0, 0, -2.3):
        out = drum(h, 1.95, 2.5, foot=paint.GREEN_FOOT, sides=14, gap=(21, 2.02))
        with h.at(roll=-3, lean=1):
            thatch(h, 2.9, 2.1, 5.7, out(2.3), sides=9, bend=1.3, tip=.11)
        for a in (-62, 118, 180):
            with on(h, out, a, 1.6):
                shutter(h, 0, 0, .78)
    porch(h, -.1, 1.15, 2.0, 1.0, top=2.45, broad=1.9)
    # The garden: gourds between stakes
    palisade(h, [(-1.7, .95), (-3.6, .95), (-3.6, -1.6)], .85, .42, .08, (.55,))
    h.box((-3.4, -.2, -1.5), (-1.95, .06, .7), paint.MUD.dyed(.5, .4, .34))
    for x, z in ((-3.0, .3), (-2.35, -.1), (-3.05, -.65), (-2.4, -.95)):
        for t in (0, 75, 150):
            leaves(h, x, .0, z, .75, .55, turn=t + h.rnd(-20, 20), lean=h.rnd(-30, -10))
        h.ball(x + .22, .2, z + .25, .2, CLAY.dyed(1.2, .8, .3), 8, 4, .85)
    # The kitchen
    kettle(h, 2.5, .15, paint.MEAL.dyed(1, .85, .6))
    jar(h, 3.4, -.7, .95)
    jar(h, 2.75, -1.25, 1.1)
    basket(h, 3.55, .55, .36, .42, what=paint.MEAL)
    cloths(h, (1.75, 2.35, -2.9), (4.0, 1.95, -2.5))
    h.log((4.05, -.2, -2.5), (4.0, 2.05, -2.5), .08, WOOD, sides=6)
    h.entry = [0, 0, .4]
    return h


def kraal():
    """Two huts and a store on feet around a court, a wall of mud before it."""
    h = House(62)
    with h.at(-.6, 0, -4.4):
        out = drum(h, 2.35, 3.7, sides=16)
        with h.at(roll=2, lean=1):
            thatch(h, 3.45, 3.2, 7.7, out(3.3), sides=10, bend=1.25, tip=.1)
        for a in (-58, -118, 180, 118):
            with on(h, out, a, 2.35):
                shutter(h, 0, 0, .85)
        for a in (-28, 30):
            with on(h, out, a, 2.55):
                shutter(h, 0, 0, .62)
        with on(h, out, 14, 0, 0):
            # Its own door looks into the court
            porch(h, .55, 1.15, 1.95, .9, top=2.35, broad=1.8)
    with h.at(3.35, 0, -3.3):
        o = drum(h, 1.6, 2.4, foot=paint.BOARD_FOOT, sides=14)
        with h.at(roll=-4):
            thatch(h, 2.4, 2.0, 4.9, o(2.2), skirts=2, sides=8, bend=1.3, tip=.13)
        for a in (25, 95, 180):
            with on(h, o, a, 1.4):
                shutter(h, 0, 0, .72)
        with on(h, o, -46, 0, 4):
            h.panel(-.42, 0, .42, 1.55, paint.WEAVE.dyed(.9, .8, .7), .04, fit=True)
    granary(h, -4.25, -2.6, 1.0, 30)
    # The court
    mud_wall(h, [(-4.9, -.7), (-4.4, .9), (-3.0, 1.75), (-1.1, 1.95)], 1.05)
    mud_wall(h, [(1.1, 1.95), (3.1, 1.75), (4.5, .8), (5.0, -1.4)], 1.05)
    for s in (-1, 1):
        # Two posts of mud at its gate, a skull on the beam above it
        h.round_at((s * 1.1, 0, 1.95), [(.42, -.3), (.34, 2.2), (.4, 2.45), (0, 2.6)], paint.MUD, 9)
    h.log((-1.55, 2.62, 1.95), (1.6, 2.68, 1.95), .13, WOOD, sides=7)
    skull(h, 0, 2.45, 2.1, .6)
    for s in (-1, 1):
        h.string((s * .75, 2.6, 2.0), (s * .75, 1.9, 2.0), .05, paint.ROPE)
        h.ball(s * .75, 1.85, 2.0, .1, paint.BONE, 6, 3)
    kettle(h, -2.45, -.35, paint.MEAL.dyed(1, .85, .6), .9)
    for x, z, s in ((2.35, .55, 1.05), (3.05, .15, .9), (1.75, -.1, .8)):
        jar(h, x, z, s)
    basket(h, -3.6, .1, .4, .45, what=paint.MEAL)
    cloths(h, (1.6, 2.75, -4.4), (4.6, 2.45, -.75), 1.0, .66, 1)
    h.log((4.65, -.2, -.7), (4.6, 2.55, -.75), .09, WOOD, sides=6)
    h.entry = [0, 0, 1.7]
    return h


def tower_house():
    """A tower of mud with three floors, two terraces and stairs outside; two round wings lean on it."""
    h = House(63)
    z = -4.3
    with h.at(0, 0, z):
        out = drum(h, 2.95, 4.2, sides=18, gap=(20, 2.3), lean=.9)
        terrace(h, out, 4.2, sides=18)
        beams(h, out, 3.85, 14)
        for a in (-52, 52, 128, 180, -128):
            with on(h, out, a, 2.6):
                shutter(h, 0, 0, .9)
        with h.at(-.35, 4.1, -.45):
            up = drum(h, 1.95, 2.75, foot=None, sides=14, lean=.9, low=0)
            h.round([(up(1.95) + .02, 1.95), (up(2.35) + .02, 2.35)], paint.ZIGZAG, 14, repeat=7)
            terrace(h, up, 2.75, edge=.35, sides=14)
            beams(h, up, 2.52, 10, long=.4)
            for a in (-70, 100, 180):
                with on(h, up, a, 1.2):
                    shutter(h, 0, 0, .7)
            with on(h, up, 18, 0, 3):
                h.panel(-.42, 0, .42, 1.6, paint.WEAVE.dyed(.95, .8, .65), .05, fit=True)
                for s in (-1, 1):
                    h.log((s * .5, 0, .05), (s * .5, 1.72, .02), .08, WOOD, sides=6)
                h.log((-.65, 1.72, .05), (.65, 1.72, .05), .09, WOOD, sides=6)
            with h.at(-.1, 2.65, -.15):
                top = drum(h, 1.05, 1.35, foot=None, sides=12, lean=.95, low=0)
                with h.at(roll=-4):
                    thatch(h, 1.75, 1.1, 3.4, top(1.2), skirts=2, sides=8, bend=1.25, tip=.14)
                with on(h, top, 25, .7):
                    shutter(h, 0, 0, .55)
        for x, c, s in ((1.75, 1.05, .95), (1.2, 1.6, .75), (2.05, .3, .8)):
            jar(h, x, c, s, 4.12)
        # Cloths over the rim, to dry or to be seen
        for a, c in ((-34, 0), (62, 1), (36, 2)):
            with on(h, out, a, 3.35, 5):
                c = paint.CLOTHS[c]
                p = [(-.42, -.35, .1), (.42, -.35, .1), (.42, 1.32, .12), (-.42, 1.32, .12)]
                h.face(p, [c.at(*q) for q in ((0, 0), (1, 0), (1, 1), (0, 1))], c.picture)
    porch(h, -.95, 1.4, 2.25, 1.2, top=3.05, broad=2.4)
    skull(h, 0, 2.85, -.88, .62)
    # The wings
    with h.at(-3.75, 0, -3.0):
        o = drum(h, 1.7, 3.3, foot=paint.GREEN_FOOT, sides=14, lean=.9)
        with h.at(roll=4):
            thatch(h, 2.5, 2.85, 6.0, o(3.0), sides=8, bend=1.25, tip=.12)
        for a in (-20, -90, 180):
            with on(h, o, a, 2.1):
                shutter(h, 0, 0, .75)
    with h.at(3.7, 0, -3.6):
        o = drum(h, 1.65, 2.5, foot=paint.BOARD_FOOT, sides=14, lean=.92)
        terrace(h, o, 2.5, sides=14, edge=.3)
        beams(h, o, 2.25, 9, skip=(0, 40), long=.4)
        with on(h, o, 75, 1.4):
            shutter(h, 0, 0, .75)
        with on(h, o, 180, 1.4):
            shutter(h, 0, 0, .75)
        # Between four sticks a cloth gives shade
        for x, c in ((-.9, -.9), (.95, -.9), (.95, .9), (-.9, .9)):
            h.log((x, 2.4, c), (x, 4.0 if c > 0 else 4.35, c), .07, WOOD, sides=5)
        sheet(h, ((-1.15, 3.95, 1.15), (1.2, 3.95, 1.15), (1.2, 4.4, -1.1), (-1.15, 4.4, -1.1)), paint.SEWN.dyed(1.1, .85, .6), rows=3, sag=.14)
        jar(h, .3, .5, .7, 2.45)
    # Stairs along the front of the right wing, up to its roof
    for k in range(8):
        x, y = 1.85 + k * .36, .3 * (k + 1)
        h.box((x, -.3, -1.75), (x + .4, y, -1.0), paint.MUD_BRICKS, top=paint.FLAGS.dyed(.9, .8, .7))
    # Before it
    for x, c, s in ((-1.9, .1, 1.05), (-2.55, .35, .9), (-2.1, .85, .75)):
        jar(h, x, c, s)
    kettle(h, 3.1, .75, paint.MEAL.dyed(1, .85, .6), .85)
    basket(h, 1.75, .35, .4, .45, what=paint.MEAL)
    cloths(h, (-4.75, 2.25, -.9), (-1.75, 2.25, -.75))
    for x, c in ((-4.8, -.9), (-1.7, -.75)):
        h.log((x, -.2, c), (x, 2.35, c), .08, WOOD, sides=6)
    h.entry = [0, 0, -.2]
    return h


# Where they are healed, and where they pray

def snake(h, x, z, high=2.7, turn=0.0):
    """Wound around a stake, its head looks to the front."""
    with h.at(x, 0, z, turn=turn):
        h.log((0, -.2, 0), (0, high, 0), .11, WOOD, sides=7)
        n, winds = 26, 3.2
        last = None
        for k in range(n + 1):
            t = k / n
            a, r = t * winds * 2 * math.pi, .19
            now = np.array([math.sin(a) * r, .25 + t * (high - .5), math.cos(a) * r])
            if last is not None:
                green = (paint.MUD if k % 4 else paint.PLASTER).of(fine=100).dyed(*((.32, .52, .16) if k % 4 else (.85, .72, .2)))
                h.log(last, now, .05 + .07 * math.sin(math.pi * min(t * 1.25 + .06, 1) ** .7) if t < .92 else .08, green, green, 6)
            last = now
        h.ball(last[0] * 1.2, last[1] + .08, last[2] + .16, .16, paint.MUD.dyed(.32, .52, .16), 7, 4, .7)


def healer():
    """The medicine man's crooked hut with its mask, his kettle, his herbs and a place where a sick one lies."""
    h = House(64)
    with h.at(-.2, 0, -3.1):
        out = drum(h, 2.3, 3.2, foot=paint.GREEN_FOOT, sides=16, gap=(20, 2.08), lean=.84)
        with h.at(roll=7, lean=2):
            thatch(h, 3.35, 2.75, 7.8, out(2.9), sides=10, bend=1.05, tip=.08)
        for a in (-60, 120, 180, -120):
            with on(h, out, a, 2.05):
                shutter(h, 0, 0, .82)
    porch(h, -.1, 1.2, 2.05, 1.1, top=3.2, broad=2.05, picture=paint.SKULL_DOOR)
    mask(h, 0, 2.15, -.02, 1.3, lean=4)
    for s in (-1, 1):
        snake(h, s * 1.65, .55, 2.6, turn=s * 40)
    # The one who is ill lies here, below a roof of leather
    with h.at(3.55, 0, -2.6):
        for x, c, y in ((-1.0, 1.55, 2.7), (1.35, 1.5, 2.1), (1.35, -1.6, 2.2)):
            h.log((x, -.3, c), (x + h.rnd(-.06, .06), y, c), .11, sides=7)
        sheet(h, ((1.75, 2.0, 1.95), (1.75, 2.1, -2.0), (-1.55, 3.2, -1.8), (-1.45, 3.1, 1.8)), paint.SEWN.dyed(1.0, .95, .85), rows=4, sag=.22)
        h.box((-.35, .38, -1.35), (.85, .5, 1.05), paint.WICKER, bottom=True)
        for x in (-.25, .75):
            for c in (-1.2, .9):
                h.log((x, -.1, c), (x, .6, c), .07, WOOD, sides=6)
        skin(h, paint.LEOPARD, .25, .54, .85, 1.9, lean=-90, sag=0)
        h.log((-.2, .64, -1.1), (.7, .64, -1.1), .14, paint.CLOTHS[1], paint.CLOTHS[1], 7)
        jar(h, -.75, .75, .6)
    # The kettle, and herbs that hang to dry
    kettle(h, -2.75, 1.25, BREW, 1.1)
    for x in (-4.65, -2.75):
        h.log((x, -.2, -.75), (x, 2.15, -.75), .09, WOOD, sides=6)
    h.log((-4.9, 2.05, -.75), (-2.5, 2.1, -.75), .07, WOOD, sides=6)
    for k in range(5):
        with h.at(-4.4 + k * .36, 1.98, -.72, turn=h.rnd(-25, 25), roll=180):
            leaves(h, 0, 0, 0, .42, .75 + h.rnd(-.1, .2), tint=((1, 1, .8), (.8, .95, .6), (1.1, .8, .5))[k % 3])
    # What he mixes
    h.box((-4.75, .66, .0), (-3.6, .78, .75), paint.OLD_BOARDS, bottom=True)
    for x in (-4.6, -3.75):
        for c in (.12, .63):
            h.log((x, -.1, c), (x, .68, c), .06, WOOD, sides=5)
    for x, c, s, t, w in ((-4.5, .3, .4, (.9, .4, .3), BREW), (-4.15, .5, .34, (.4, .6, .7), paint.LAKE.dyed(1, .4, .3)), (-3.85, .28, .42, (.85, .75, .5), SULPHUR)):
        jar(h, x, c, s, .78, t, w, band=False)
    for x, c, s, t in ((1.0, 1.55, .7, (.5, .62, .7)), (1.6, 1.85, .85, (.92, .62, .44)), (2.3, 1.6, .65, (.75, .7, .4))):
        jar(h, x, c, s, tint=t, what=BREW)
    pole(h, -1.2, 2.15, 1.7, .55, -12)
    h.entry = [0, 0, .5]
    return h


def step_temple():
    """The great sanctuary: three round steps of brick, a stair between masks, the shrine and its fires on top."""
    h = House(65)
    z = -4.1
    tiers = ((5.2, 4.95, 0.0, 1.15), (4.45, 4.25, 1.15, 2.25), (3.7, 3.5, 2.25, 3.3))
    with h.at(0, 0, z):
        for k, (r0, r1, y0, y1) in enumerate(tiers):
            sides = 24 - 4 * k
            h.round([(r0 * (1.02 if k == 0 else 1), y0 - (.3 if k == 0 else .05)), (r1, y1)], paint.MUD_BRICKS, sides, repeat=sides // 4)
            line = r0 + (r1 - r0) * .72 + .02
            h.round([(line + .02, y0 + .62 * (y1 - y0)), (line, y0 + .62 * (y1 - y0) + .3)], paint.ZIGZAG, sides, repeat=sides // 2)
            h.round([(r1 + .1, y1 - .14), (r1 + .1, y1), (r1 - .1, y1 + .02)], paint.STONES, sides, repeat=sides // 2)
            h.ring(tiers[k + 1][0] - .2 if k < 2 else 0, r1 + .02, y1 + .01, paint.FLAGS.dyed(.95, .85, .75), sides)
    top = tiers[-1][3]
    # The shrine
    with h.at(0, top, z):
        out = drum(h, 2.1, 2.7, sides=16, gap=(21, 2.05), low=0)
        with h.at(roll=-1.5):
            thatch(h, 2.95, 2.3, 6.6, out(2.4), sides=12, bend=1.12, tip=.09)
        for a in (-70, 70, 180):
            with on(h, out, a, 1.75):
                shutter(h, 0, 0, .75)
        porch(h, 3.0, 1.35, 2.0, 1.4, top=3.9, broad=2.35, picture=paint.SKULL_DOOR, half=True, step=False)
        mask(h, 0, 2.2, 3.05, 1.6, lean=4)
        for s in (-1, 1):
            h.round_at((s * 1.85, 0, 2.55), [(.3, 0), (.2, .3), (.2, .62), (.42, .92)], CLAY, 9)
            with h.at(s * 1.85, .86, 2.55):
                h.disc(.38, 0, paint.EMBERS, 9)
            h.burst("fire", (s * 1.85, .95, 2.55))
    # The stair, with cheeks of brick
    n, front, back = 11, 2.4, z + 3.4
    for k in range(n):
        y1 = top * (k + 1) / n
        c0 = front - (front - back) * k / n
        h.box((-1.15, -.3 if k == 0 else top * k / n - .1, back - .1), (1.15, y1, c0), paint.STONES, top=paint.FLAGS)
    for s in (-1, 1):
        a, b = sorted((s * 1.15, s * 1.6))
        side = [(front + .1, -.3), (front + .1, .35), (back, top + .3), (back, -.3)]
        clay = paint.MUD_BRICKS
        # Both sides, its slope and its front
        for x, w in ((b, 1), (a, -1)):
            p = [(x, y, c) for c, y in side]
            uv = [clay.at(min(1, (front + .1 - c) / 5), min(1, max(0, (y + .3) / 5))) for c, y in side]
            h.face(p if w > 0 else p[::-1], uv if w > 0 else uv[::-1], clay.picture, clay.tint)
        long = math.hypot(front + .1 - back, top - .05)
        h.flat([(0, 0), (b - a, 0), (b - a, long), (0, long)], paint.MUD, (a, .35, front + .1), (1, 0, 0), (0, top - .05, back - front - .1))
        h.flat([(0, 0), (b - a, 0), (b - a, .65), (0, .65)], clay, (a, -.3, front + .1), (1, 0, 0))
        # A mask at the foot, skulls on the way up
        h.box((s * 2.05 - .5, -.3, front - .75), (s * 2.05 + .5, .55, front + .15), paint.STONES, top=paint.FLAGS)
        mask(h, s * 2.05, .5, front - .25, 1.75, lean=-4, turn=s * 8)
        for t in (.36, .7):
            c, y = front + .1 + (back - front - .1) * t, .35 + (top - .05) * t
            with h.at(s * 1.375, y + .02, c):
                h.round([(.2, -.1), (.17, .16)], paint.STONES, 7, repeat=1)
                skull(h, 0, .1, .1, .42, turn=0)
    # Fires on the lowest step, jars with gifts
    for s in (-1, 1):
        for a in (58, 118):
            q = math.radians(a * s)
            x, c = math.sin(q) * 4.72, z + math.cos(q) * 4.72
            h.log((x, 1.1, c), (x, 2.6, c), .09, WOOD, sides=6)
            h.round_at((x, 2.55, c), [(.1, 0), (.26, .2), (.2, .24)], paint.IRON, 7)
            h.ball(x, 2.82, c, .17, paint.EMBERS, 6, 3)
            if a == 58:
                h.burst("fire", (x, 2.85, c))
        for k, (a, q) in enumerate(((40, 1.0), (47, .8), (52, .9))):
            a = math.radians(a * s)
            jar(h, math.sin(a) * 4.62, z + math.cos(a) * 4.62, q * .7, 1.16, what=(SULPHUR, paint.MEAL, None)[k])
    h.entry = [0, 0, 2.8]
    return h


# Where they arm themselves

def dummy(h, x, z, turn=0.0, tint=(.9, .7, .5), spin=False):
    """One of straw and leather against whom they fight."""
    with h.at(x, 0, z, turn=turn):
        def whole():
            h.round([(.3, .85), (.38, 1.2), (.4, 1.6), (.2, 1.85)], paint.HIDE.dyed(*tint), 9, repeat=2)
            h.round([(.43, 1.08), (.42, 1.24)], paint.ROPE, 9, repeat=1)
            h.log((-.95, 1.62, 0), (.95, 1.6, 0), .075, WOOD, sides=6)
            h.ball(0, 2.08, 0, .24, paint.WICKER.of(fine=140), 8, 5, 1.15)
            h.round([(.3, 2.12), (.18, 2.32), (0, 2.42)], paint.STRAW_WALL.of(fine=120), 9, repeat=2)
            shield(h, -.72, 1.3, .95, .16)
            h.log((.86, .75, .12), (.92, 2.5, .12), .04, WOOD, sides=5)
            h.round_at((.922, 2.45, .12), [(.02, 0), (.085, .1), (0, .4)], paint.IRON, 5)
        h.log((0, -.3, 0), (0, 1.0, 0), .11, WOOD, sides=7)
        if spin:
            with h.moving("work", "swing", (0, 0, 0), (0, 1, 0), 38, 1.6):
                whole()
        else:
            whole()


def target(h, x, z, turn=0.0, r=.78):
    """Of woven straw, on three legs."""
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.log((s * .75, -.15, .1), (s * .12, 2.3, -.12), .07, WOOD, sides=6)
        h.log((0, -.15, -1.0), (0, 2.25, -.14), .07, WOOD, sides=6)
        with h.at(0, 1.25, .08, lean=80):
            h.round([(r, -.1), (r, .1)], paint.ROPE, 14, repeat=2)
            for k, (a, c) in enumerate(((1, (1, .95, .85)), (.72, (.75, .22, .14)), (.44, (1, .95, .85)), (.2, (.75, .22, .14)))):
                h.disc(r * a, .1 + .012 * k, paint.STRAW_WALL.of(fine=80).dyed(*c), 14)
            h.disc(r, -.1, paint.STRAW_WALL.dyed(.7, .6, .5), 14, down=True)
        for a, b in ((.2, 1.45), (-.28, 1.1), (.05, 1.2)):
            h.log((a, b, .15), (a + .05, b + .2, .95), .022, WOOD, sides=4)
            leaves(h, a + .05, b + .1, .93, .14, .24, lean=-60, tint=(1.4, .5, .4))


def spears(h, x, z, turn=0.0, wide=1.7, many=6):
    """They lean on a bar, shields below them."""
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.log((s * wide / 2, -.2, 0), (s * wide / 2, 1.35, 0), .09, WOOD, sides=6)
        h.log((-wide / 2 - .2, 1.28, 0), (wide / 2 + .2, 1.28, 0), .07, WOOD, sides=6)
        for k in range(many):
            a = (k - (many - 1) / 2) * wide / many
            y = h.rnd(2.2, 2.6)
            h.log((a, 0, .42), (a + h.rnd(-.05, .05), y, -.28), .035, WOOD, sides=4)
            with h.at(a, y - .05, -.27, lean=-16):
                h.round([(.02, 0), (.08, .1), (0, .4)], paint.IRON, 5, repeat=1)
        for s in (-1, 1):
            shield(h, s * wide * .27, .62, 1.05, .52, s * 6)


def training():
    """The warriors' ring of stakes, their hall behind it."""
    h = House(66)
    with h.at(0, 0, -5.2):
        out = drum(h, 2.75, 3.4, foot=paint.STONE_FOOT, sides=18, gap=(20, 2.2), lean=.9)
        with h.at(roll=-1):
            thatch(h, 3.95, 2.85, 7.9, out(3.0), sides=12, bend=1.25, tip=.09)
        for a in (-34, 34):
            with on(h, out, a, 1.85):
                shield(h, 0, 0, 1.45, .1)
        for a in (-72, 72, 130, 180, -130):
            with on(h, out, a, 2.0):
                shutter(h, 0, 0, .85)
    porch(h, -2.05, 1.5, 2.15, 1.1, top=3.2, broad=2.6, picture=paint.SKULL_DOOR, half=True)
    # The ring
    ring = [(math.sin(math.radians(a)) * 5.3, -2.6 + math.cos(math.radians(a)) * 5.0) for a in (24, 46, 68, 90, 112)]
    palisade(h, ring, 1.7, .4, .13)
    palisade(h, [(-x, z) for x, z in ring], 1.7, .4, .13)
    h.round_at((0, 0, -1.0), [(4.3, -.15), (4.1, .05)], paint.STONES, 20)
    with h.at(0, 0, -1.0):
        h.disc(4.12, .05, SAND, 20)
    for s in (-1, 1):
        # Two towers of stakes at its gate
        x, z = s * 2.15, 1.95
        for a in range(5):
            q = 2 * math.pi * a / 5
            h.log((x + math.sin(q) * .3, -.3, z + math.cos(q) * .3), (x + math.sin(q) * .26, 2.7 + .12 * (a % 2), z + math.cos(q) * .26), .15, WOOD, sides=6)
        for y in (.7, 1.9):
            h.round_at((x, y, z), [(.47, 0), (.47, .16)], paint.ROPE, 8)
        skull(h, x, 2.45, z + .38, .75)
        h.log((x, 2.6, z), (x, 3.9, z), .06, WOOD, sides=5)
        c = paint.CLOTHS[0 if s < 0 else 2]
        p = [(x, 2.95, z + .02), (x + s * .85, 3.05, z + .14), (x + s * .85, 3.7, z + .14), (x, 3.82, z + .02)]
        h.face(p if s > 0 else p[::-1], [c.at(*q) for q in ((0, 0), (1, 0), (1, 1), (0, 1))][::1 if s > 0 else -1], c.picture)
    dummy(h, -2.3, -.9, 24, spin=True)
    dummy(h, -1.0, -1.35 + .1, 8, (.75, .5, .4))
    target(h, 2.95, -1.5, -34)
    target(h, 1.75, -1.7, -16, .66)
    spears(h, -3.5, .55, 62, 1.6, 5)
    with h.at(2.6, .05, .75):
        # Stones to lift
        for x, z, s in ((0, 0, .34), (.62, .25, .27), (.2, .6, .22)):
            h.stone(x, s * .6, z, s, paint.BOULDERS)
    h.entry = [0, .05, -1.3]
    return h


def powder_mill():
    """Sulphur and coal become powder here: a mill pushed by hand, a hut with thick walls, pots with a fuse."""
    h = House(67)
    clay = paint.MUD_BRICKS.dyed(.95, .85, .75)
    with h.at(0, 0, -3.6):
        # A dome of bricks: when it blows up, only its lid flies away
        h.round([(2.55, -.3), (2.5, .9)], paint.STONES, 18, repeat=6)
        out = drum(h, 2.45, 3.0, foot=None, wall=clay, sides=18, gap=(20, 2.1), lean=.9, low=0)
        h.round([(out(3.0), 3.0), (2.0, 3.75), (1.45, 4.3), (.95, 4.55)], clay, 18, repeat=6)
        h.round([(.95, 4.55), (1.1, 4.62), (1.1, 4.85), (.75, 4.9), (.7, 4.3)], paint.MUD, 14, repeat=7)
        h.disc(.75, 4.55, paint.HOLLOW.dyed(.35, .3, .3), 12)
        for k in range(4):
            a = math.pi * (k + .5) / 2
            h.log((math.sin(a) * .9, 4.7, math.cos(a) * .9), (math.sin(a) * .85, 5.6, math.cos(a) * .85), .08, WOOD, sides=6)
        with h.at(roll=3):
            thatch(h, 1.65, 5.35, 7.2, 1.2, skirts=2, sides=8, bend=1.2, tip=.13)
        h.burst("smoke", (0, 5.1, 0))
        for y in (1.15, 2.6):
            h.round([(out(y) + .03, y), (out(y + .18) + .03, y + .18)], paint.ROPE, 18, repeat=6, half=(22, 338) if y < 2 else None)
        for a in (-62, 62, 180):
            with on(h, out, a, 1.9):
                shutter(h, 0, 0, .7)
    porch(h, -.75, 1.3, 2.1, 1.2, top=2.8, broad=2.3)
    skull(h, 0, 2.62, -.7, .65)
    # The mill: a stone runs around in a basin
    with h.at(3.35, 0, -.9):
        h.round([(1.5, -.25), (1.45, .55), (1.25, .55), (1.2, .35)], paint.STONES, 16, repeat=8)
        h.disc(1.25, .38, paint.CARBON.dyed(1.1, 1.05, 1.0), 16)
        h.log((0, 0, 0), (0, 1.6, 0), .13, WOOD, sides=7)
        with h.moving("work", "spin", (0, 0, 0), (0, 1, 0), 360, 7):
            h.log((-.1, 1.0, 0), (2.15, .96, 0), .07, WOOD, sides=6)
            with h.at(.78, .95, 0, roll=-90):
                h.round([(.0, -.16), (.55, -.16), (.55, .16), (0, .16)], paint.GREY_MARBLE.of(fine=90), 14, repeat=4, smooth=False)
            h.round_at((0, .85, 0), [(.2, 0), (.2, .32)], paint.ROPE, 8)
    # Sulphur and coal
    for x, z, what in ((-2.35, .35, SULPHUR), (-3.35, .05, paint.CARBON)):
        with h.at(x, 0, z):
            h.round([(.5, -.1), (.62, .55), (.54, .55), (.5, .4)], paint.WICKER.of(fine=80), 11, repeat=3)
            h.round([(.55, .42), (.36, .68), (0, .82)], what, 9, repeat=2, wild=.08)
    for k in range(6):
        h.stone(-2.9 + h.rnd(-.35, .35), .12, 1.05 + h.rnd(-.25, .25), h.rnd(.13, .22), SULPHUR if k % 2 else paint.CARBON, seed=k + 3)
    # What is ready: round pots with a fuse, one on the other
    def pot(x, y, z, r=.3):
        c = paint.MUD.of(fine=90).dyed(.62, .4, .3)
        h.ball(x, y + r * .9, z, r, c, 8, 5, .92)
        h.round_at((x, y + r * 1.72, z), [(r * .3, 0), (r * .36, .1), (r * .2, .12)], paint.ROPE, 6)
        h.string((x, y + r * 2, z), (x + .1, y + r * 2.6, z + .06), .05, paint.ROPE)
    with h.at(1.75, 0, 1.45, turn=-12):
        for j in range(3):
            for a in range(3 - j):
                for b in range(3 - j):
                    pot((a - (2 - j) / 2) * .62, j * .42, (b - (2 - j) / 2) * .62)
    h.box((3.1, .5, 1.0), (4.6, .62, 1.8), paint.OLD_BOARDS, bottom=True)
    for x in (3.25, 4.45):
        for c in (1.12, 1.68):
            h.log((x, -.1, c), (x, .52, c), .06, WOOD, sides=5)
    for x in (3.45, 4.1):
        pot(x, .62, 1.4, .27)
    # Stones around the wall keep the blow from the neighbours
    for k in range(7):
        a = math.radians(118 + 21 * k)
        h.stone(math.sin(a) * 2.95, .22, -3.6 + math.cos(a) * 2.95, h.rnd(.42, .62), paint.BOULDERS, seed=k)
    basket(h, -1.5, .75, .36, .42, what=paint.CARBON)
    h.entry = [0, 0, -.2]
    return h


def works():
    """A round hall of straw on high posts in which carts and catapults are built."""
    h = House(68)
    r, z = 5.0, -4.2
    with h.at(0, 0, z):
        h.round([(4.5, -.3), (4.4, .06)], paint.STONES, 20, repeat=10)
        h.disc(4.42, .06, SAND, 20)
        canopy(h, r, 3.7, 9.2, 10, sides=12, gate=33, thick=.17)
        # Behind it is closed with stakes and mats
        o = 4.0
        for a0, a1 in ((74, 130), (130, 180), (180, 230), (230, 286)):
            h.round([(o, -.1), (o * .985, 2.6)], paint.PALISADE.of(fine=52), 5, repeat=2, half=(a0, a1))
            h.round([(o * .955, 2.6), (o * .97, -.1)], paint.PALISADE.of(fine=52).dyed(.6, .56, .52), 5, repeat=2, half=(a0, a1))
        for y in (.75, 2.1):
            h.round([(o + .06, y), (o + .05, y + .16)], paint.ROPE, 20, repeat=10, half=(74, 286))
        # A beam below the edge of the roof, on it a skull and shields
        h.log((-2.5, 3.72, 4.1), (2.5, 3.72, 4.1), .13, WOOD, paint.RINGS, 7)
        skull(h, 0, 2.75, 4.72, 1.05)
        for s in (-1, 1):
            shield(h, s * 1.6, 3.15, 1.0, 4.5)
            h.string((s * 1.6, 3.6, 4.48), (s * 1.6, 3.85, 4.3), .06, paint.ROPE)
            h.string((s * .25, 3.6, 4.7), (s * .25, 3.85, 4.5), .06, paint.ROPE)
    catapult(h, 0, -3.3, 180, wheels=(0, 1, 2), wood=paint.OLD_BEAM)
    # The crane that lifts its arm
    h.log((-2.35, 0, -4.3), (-.2, 4.5, -3.9), .12, WOOD, sides=6)
    h.log((2.35, 0, -4.3), (.2, 4.5, -3.9), .12, WOOD, sides=6)
    h.string((0, 4.35, -3.9), (0, 2.1, -3.6), .06, paint.ROPE)
    # A cart that is ready
    with h.at(3.55, 0, 1.0, turn=-28):
        h.box((-.7, .62, -1.15), (.7, .74, 1.15), paint.OLD_BOARDS, bottom=True)
        for s in (-1, 1):
            h.box((s * .7 - .05, .74, -1.15), (s * .7 + .05, 1.2, 1.15), paint.WICKER)
            h.wheel(s * .92, .55, -.1, .55, turn=90 * s, wood=WOOD)
            h.log((s * .5, .66, 1.1), (s * .42, .55, 2.35), .06, WOOD, sides=5)
        h.box((-.7, .74, -1.2), (.7, 1.2, -1.1), paint.WICKER)
        h.log((-.95, .55, -.1), (.95, .55, -.1), .07, paint.IRON, sides=5)
    # Wood, wheels, a block with an axe
    h.pile(-3.6, .25, 2.4, .2, 3, 4, turn=78)
    h.wheel(-2.1, .52, .85, .52, turn=18, lean=-18, wood=WOOD)
    h.wheel(-2.75, .52, 1.55, .52, turn=-14, lean=-72, wood=WOOD)
    with h.at(1.55, 0, .9):
        h.log((0, -.1, 0), (0, .6, 0), .4, sides=9)
        h.log((0, .58, 0), (.4, 1.4, .1), .045, WOOD, sides=5)
        h.box((-.12, .53, -.05), (.2, .8, .05), paint.IRON)
    basket(h, 2.2, .35, .34, .4, what=paint.RINGS)
    h.entry = [0, .06, -.6]
    return h


HOUSES = {
    "small-residence": cottage, "residence": kraal, "large-residence": tower_house, "healer": healer, "large-temple": step_temple,
    "training": training, "ammo-maker": powder_mill, "vehicle-hall": works,
}
