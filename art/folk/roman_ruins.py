# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""What is left of a guardhouse, a tower and a castle, which stand on a map of the second game's campaign: for the
Romans of The Settlers II - 10th Anniversary, whose own ruins are heaps of beams that soon are gone. See `roman.py`.
They are nobody's houses, so their middle is where they stand."""
import math
import numpy as np
import paint
from kit import House
from roman import STONE

GREY = paint.STONES
WALL = paint.WALLING
LIGHT = paint.PALE.dyed(.98, .96, .92)
BURNT = paint.DARK_BEAM.dyed(.42, .38, .36)
FALLEN = STONE.dyed(.74, .73, .68)
GREEN = (.82, 1, .62)


def broken(h, a, b, tops, stone, low=-.4, thick=.42, holes=(), cell=.42, ends=True):
    """A wall from `a` to `b` (as [`House.wall`]) of which the upper part is gone. `tops`: how high it still is at which
    share of its length. It breaks off in steps, as its stones do."""
    a, b = np.array([a[0], 0, a[1]], float), np.array([b[0], 0, b[1]], float)
    long = np.linalg.norm(b - a)
    along = (b - a) / long
    out = np.array([-along[2], 0, along[0]])
    many = max(2, round(long / cell))
    shares, highs = zip(*tops)
    # (where two walls meet, their tops shall not lie in each other)
    more = h.rnd(0, .05)
    high = [round((np.interp((k + .5) / many, shares, highs) + h.rnd(-.16, .16)) / .26) * .26 + more for k in range(many)]
    wide = long / many
    under = stone.dyed(.8, .8, .8)
    behind = a - out * thick
    for k in range(many):
        # As many beside each other as are as high
        if k and high[k] == high[k - 1]:
            continue
        end = next((i for i in range(k, many) if high[i] != high[k]), many)
        l, r, t = k * wide, end * wide, high[k]
        cut = [(max(l, x0), y0, min(r, x1), min(t, y1)) for x0, y0, x1, y1 in holes if x0 < r and x1 > l and y0 < t]
        h.flat([(l, low), (r, low), (r, t), (l, t)], stone, a, along, holes=cut, start=(l / stone.wide, 0))
        h.flat([(-r, low), (-l, low), (-l, t), (-r, t)], under, behind, -along, holes=[(-x1, y0, -x0, y1) for x0, y0, x1, y1 in cut], start=((long - r) / stone.wide, 0))
        h.flat([(l, 0), (r, 0), (r, thick), (l, thick)], stone.dyed(1.06, 1.06, 1.04), a + (0, t, 0), along, -out)
        for x, side, other in ((l, -1, high[k - 1] if k else (low if ends else t)), (r, 1, high[end] if end < many else (low if ends else t))):
            if other < t:
                o = a + along * x
                points = [(0, other), (thick, other), (thick, t), (0, t)]
                if side > 0:
                    h.flat(points, stone, o, -out)
                else:
                    h.flat([(-p, q) for p, q in points][::-1], stone, o, out)
    # What one sees in an opening
    for x0, y0, x1, y1 in holes:
        for x, way in ((x0, 1), (x1, -1)):
            t = min(y1, high[min(int(x / wide), many - 1)])
            points = [(-thick, y0), (0, y0), (0, t), (-thick, t)] if way > 0 else [(0, y0), (thick, y0), (thick, t), (0, t)]
            h.flat(points, under, a + along * x, out * way)
        h.flat([(x0, 0), (x1, 0), (x1, thick), (x0, thick)], stone, a + (0, y0, 0), along, -out)
        if min(high[int(x0 / wide):int(x1 / wide) + 1]) > y1:
            h.flat([(x0, -thick), (x1, -thick), (x1, 0), (x0, 0)], under, a + (0, y1, 0), along, out)


def around(h, x, z, r, tops, stone, sides=10, foot=1.12, **more):
    """The same of a round tower; `tops`: how high it still is at which angle, from the front to the right."""
    turns, highs = zip(*(list(tops) + [(tops[0][0] + 360, tops[0][1])]))
    at = lambda a: (x + math.sin(math.radians(a)) * r, z + math.cos(math.radians(a)) * r)
    for k in range(sides):
        a, b = 360 * k / sides, 360 * (k + 1) / sides
        t = [(s, float(np.interp(a + (b - a) * s, turns, highs, period=360))) for s in (0, .5, 1)]
        broken(h, at(a), at(b), t, stone, ends=False, **more)


def rubble(h, places, stone=paint.BOULDERS, flat=.7):
    for x, z, size in places:
        h.stone(x, size * .22, z, size, stone.dyed(.95, .95, .95), flat, seed=round((x * 7 + z * 13) * 10) % 1000)


def strewn(h, many, l, r, back, front, low=.14, high=.4, stone=paint.BOULDERS):
    rubble(h, [(h.rnd(l, r), h.rnd(back, front), h.rnd(low, high)) for _ in range(many)], stone)


def earth(h, x, z, wide, deep, paint_=paint.MOSSY, high=.07):
    """Trodden ground within the walls."""
    n = 12
    rim = [(x + math.sin(2 * math.pi * k / n) * wide * h.rnd(.9, 1.08), .0, z + math.cos(2 * math.pi * k / n) * deep * h.rnd(.9, 1.08)) for k in range(n)]
    for k in range(n):
        a, b = rim[k], rim[(k + 1) % n]
        uv = [paint_.at(.5 + (p[0] - x) / wide * .45, .5 - (p[2] - z) / deep * .45) for p in ((x, 0, z), a, b)]
        h.face([(x, high, z), a, b], uv, paint_.picture, paint_.tint, [(0, 1, 0)] * 3)


def left_roof(h, l, r, front, back, eaves, top, tiles):
    """What is left of a roof that went up from the front to the back: two pieces on their rafters."""
    deep, rise = front - back, top - eaves
    long = math.hypot(deep, rise)
    up = np.array([0, rise, -deep]) / long
    n = max(3, round((r - l) / .7))
    for k in range(n + 1):
        x = l + (r - l) * k / n
        far = long * (1.0 if k % 2 else h.rnd(.75, .95))
        h.beam(np.array([x, eaves - .1, front]) - up * .15, np.array([x, eaves - .1, front]) + up * far, .11, .13, BURNT)
    # Rows of tiles that end unevenly
    rows = max(3, round((r - l) / .5))
    o = np.array([0, eaves, front])
    for k in range(rows):
        x0, x1 = l + (r - l) * k / rows, l + (r - l) * (k + 1) / rows
        t = long * (.86 - .45 * abs((k + .5) / rows - .4) + h.rnd(-.08, .08))
        h.flat([(x0, 0), (x1, 0), (x1, t), (x0, t)], tiles, o, (1, 0, 0), up, start=(x0 / tiles.wide % 1, 0))
        h.flat([(-x1, 0), (-x0, 0), (-x0, t), (-x1, t)], paint.DARK_ALONG.dyed(.5, .45, .42), o - (0, .05, 0), (-1, 0, 0), up)


def growth(h, places, tint=GREEN):
    for x, z, r in places:
        h.bush(x, z, r, tint)


def guardhouse():
    h = House(81)
    l, r, back, front = -2.3, 2.3, -2.4, 1.9
    earth(h, 0, -.2, 2.3, 2.2)
    broken(h, (l, front), (r, front), [(0, 3.3), (.2, 2.5), (.4, 2.75), (.75, 2.6), (1, 2.9)], GREY, holes=[h.gap(2.3, 1.15, 2.1, -.05)])
    broken(h, (r, front), (r, back), [(0, 2.9), (.45, 2.5), (.7, 3.7), (1, 5.3)], GREY, holes=[(1.6, 1.1, 2.2, 1.95)])
    broken(h, (r, back), (l, back), [(0, 5.4), (.16, 5.7), (.3, 3.5), (.42, 4.7), (.55, 4.9), (.7, 2.9), (1, 3.5)], GREY, holes=[(1.75, 1.5, 2.45, 2.7)])
    broken(h, (l, back), (l, front), [(0, 3.5), (.3, 1.7), (.55, 1.0), (.75, 2.2), (1, 3.3)], GREY)
    # Lintel and jambs of the door
    for x in (-.68, .68):
        h.box((x - .15, -.2, front - .1), (x + .15, 2.05, front + .1), STONE)
    h.box((-1.0, 2.05, front - .12), (1.0, 2.36, front + .13), STONE)
    h.box((-.8, -.25, front), (.8, .1, front + .6), paint.FLAGS)
    left_roof(h, -.5, 2.55, front + .4, back + 1.9, 2.75, 4.35, paint.RED_TILES.dyed(.78, .62, .56))
    # The mast of its flag, and a beam that fell down
    h.log((1.5, 0, -1.7), (1.62, 7.3, -1.75), .1, BURNT, sides=6, thin=.6)
    h.beam((-1.9, .2, 1.1), (-.6, 1.9, -2.2), .18, .2, BURNT)
    h.beam((-1.6, .15, -.9), (.8, .3, -.1), .17, .19, BURNT)
    rubble(h, [(-1.4, -.4, .42), (-.7, .3, .28), (.6, -1.3, .4), (-2.9, .5, .5), (-3.0, -.4, .34), (-2.7, 1.2, .3), (2.9, -1.5, .34), (1.4, 2.6, .3), (-1.3, 2.7, .36)])
    growth(h, [(-2.6, 2.3, .8), (-1.7, 2.6, .62), (-3.0, 1.3, .6), (1.8, 2.5, .7), (2.8, 2.0, .75), (3.0, .6, .6), (2.8, -2.4, .7), (-2.7, -2.4, .7), (-3.0, -1.2, .55)])
    with h.on((r, front), (r, back)):
        h.ivy(3.4, 0, 1.7, 2.6, tint=GREEN)
    with h.on((l, back), (l, front)):
        h.ivy(.8, 0, 1.6, 1.9, tint=GREEN)
    return h


def tower():
    h = House(82)
    l, r, back, front = -1.45, 1.75, -2.0, 1.2
    earth(h, -.6, -.3, 3.0, 2.1)
    stone = LIGHT
    broken(h, (l, front), (r, front), [(0, 7.9), (.3, 8.6), (.6, 8.0), (1, 8.8)], stone, holes=[h.gap(1.6, 1.05, 2.2, .35), (1.3, 4.1, 1.85, 5.1)])
    broken(h, (r, front), (r, back), [(0, 8.8), (.35, 7.4), (.65, 6.3), (1, 7.6)], stone, holes=[(1.3, 3.9, 1.85, 4.9)])
    broken(h, (r, back), (l, back), [(0, 7.6), (.4, 8.3), (.7, 7.2), (1, 8.5)], stone, holes=[(1.3, 4.4, 1.85, 5.4)])
    broken(h, (l, back), (l, front), [(0, 8.5), (.3, 7.0), (.6, 6.6), (1, 7.9)], stone, holes=[(1.3, 4.1, 1.85, 5.1)])
    # Dark within, below the floor that is left
    h.flat([(l + .4, back + .4), (r - .4, back + .4), (r - .4, front - .4), (l + .4, front - .4)][::-1], paint.DARK_ALONG.dyed(.42, .36, .32), (0, 5.6, 0), (1, 0, 0), (0, 0, 1))
    for y in (3.35, 5.75):
        h.box((l - .1, y, back - .1), (r + .1, y + .22, front + .1), STONE.dyed(.94, .92, .88))
    # The gallery: its floor is still there in places, of its roof only burnt posts
    g, y = .85, 6.1
    for x0, z0, x1, z1 in ((l - g, front + g, r + g, front + g), (r + g, front + g, r + g, back - g), (r + g, back - g, l - g, back - g), (l - g, back - g, l - g, front + g)):
        a, b = np.array([x0, y, z0]), np.array([x1, y, z1])
        inward = np.cross((0, 1, 0), b - a) / np.linalg.norm(b - a)
        h.beam(a, b, .16, .16, paint.BEAM.dyed(.75, .5, .42))
        n = 7
        for k in range(n):
            if h.rnd(0, 1) < .24:
                continue
            p, q = a + (b - a) * (k + .06) / n, a + (b - a) * (k + .94) / n
            middle = (p + q) / 2
            h.beam(middle + (0, .06, 0), middle + inward * g + (0, .06, 0), np.linalg.norm(q - p), .08, paint.ALONG.dyed(.72, .5, .42))
        for k in range(4):
            p = a + (b - a) * k / 4
            whole = 2.6 * h.rnd(.45, 1.0) if k else 2.9
            h.beam(p, p + (h.rnd(-.12, .12), whole, h.rnd(-.12, .12)), .13, .13, BURNT, up=(0, 0, 1))
            foot = p + inward * g * (1.0 if k else 1.15)
            h.beam(foot - (0, 1.15, 0), p - (0, .05, 0), .13, .13, paint.BEAM.dyed(.7, .5, .42), closed=False)
        if x0 != l - g or z0 > 0:
            h.beam(a + (0, 1.0, 0), a + (b - a) * .74 + (0, .92, 0), .1, .1, BURNT)
            h.beam(a + (0, 2.75, 0), a + (b - a) * .5 + (0, 2.2, 0), .11, .11, BURNT)
    h.log((.3, 5.6, -.4), (.42, 11.2, -.35), .1, BURNT, sides=6, thin=.5)
    # Steps to the door
    for k in range(3):
        h.box((-.62 - .12 * k, -.3, front), (.92 + .12 * k, .36 - .13 * k, front + .34 + .3 * k), paint.FLAGS)
    for x in (-.5, .8):
        h.box((x - .13, .3, front - .1), (x + .13, 2.5, front + .09), STONE)
    h.box((-.8, 2.5, front - .12), (1.1, 2.76, front + .12), STONE)
    # The low house beside it has no roof any more
    x0, x1, z0, z1 = -4.2, l, -1.7, .9
    broken(h, (x0, z1), (x1, z1), [(0, 2.1), (.35, 1.6), (.7, 2.3), (1, 3.1)], stone, holes=[(1.6, .9, 2.15, 1.6)])
    broken(h, (x0, z0), (x0, z1), [(0, 2.3), (.3, 2.9), (.5, 3.3), (.75, 2.6), (1, 2.1)], stone, holes=[(1.0, 1.1, 1.6, 1.9)])
    broken(h, (x1, z0), (x0, z0), [(0, 3.2), (.4, 2.5), (.7, 1.5), (1, 2.2)], stone)
    for z in (-1.2, -.35, .45):
        h.beam((x0 + .1, h.rnd(1.9, 2.4), z), (x1 + .1, h.rnd(2.8, 3.2), z), .14, .16, BURNT)
    # On the other side a corner of red tiles
    left_roof(h, r + .05, r + 1.35, .7, -1.0, 2.5, 3.5, paint.RED_TILES.dyed(.85, .7, .64))
    for z in (.6, -.9):
        h.beam((r + 1.25, -.2, z), (r + 1.25, 2.45, z), .16, .16, paint.BEAM)
    broken(h, (r, .5), (r + 1.3, .5), [(0, 2.3), (.6, 1.5), (1, 1.9)], stone)
    rubble(h, [(-3.2, -.3, .4), (-2.4, .2, .3), (2.6, 1.3, .36), (3.4, .4, .3), (2.2, 1.9, .24), (-4.7, .6, .4), (-3.4, 1.6, .34), (-2.2, 1.7, .26), (3.3, -1.6, .34)], paint.PALE)
    growth(h, [(-4.5, 1.2, .6), (-1.7, 1.7, .6), (2.0, 1.6, .5), (3.4, 1.0, .5), (-4.7, -1.4, .6), (3.0, -2.0, .6)])
    with h.on((l, front), (r, front)):
        h.ivy(.35, 0, 1.0, 2.6, tint=GREEN)
    return h


def mound(h, r, deep, high):
    """The rock on which the castle stood."""
    sides = 24
    rings = [(1.0, -.4), (.93, high * .55), (.8, high)]
    rough = [[1 + h.rnd(-.07, .07) for _ in range(sides)] for _ in rings]
    lift = [[h.rnd(-.16, .16) * (i == 1) for _ in range(sides)] for i in range(len(rings))]
    at = lambda i, k: np.array([math.sin(2 * math.pi * k / sides) * rings[i][0] * r * rough[i][k % sides], rings[i][1] + lift[i][k % sides],
                                math.cos(2 * math.pi * k / sides) * rings[i][0] * deep * rough[i][k % sides]])
    for i in range(2):
        for k in range(sides):
            quad = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)]
            for three in ((0, 1, 2), (0, 2, 3)):
                h.shade([quad[c] for c in three], paint.ROCK.dyed(1.12, 1.04, .92), np.zeros(3), .35)
    grass = paint.MOSSY.dyed(.85, 1, .6)
    for k in range(sides):
        a, b = at(2, k), at(2, k + 1)
        uv = [grass.at(.5 + p[0] / r * .5, .5 - p[2] / deep * .5) for p in ((0, 0, 0), a, b)]
        h.face([(0, high + .08, 0), a, b], uv, grass.picture, grass.tint, [(0, 1, 0)] * 3)


def castle():
    h = House(83)
    high = 1.5
    mound(h, 6.9, 4.9, high)
    with h.at(0, high, 0):
        # The strong round tower to the right, open to the left; a square one behind, the highest; a stump to the left
        around(h, 3.9, .6, 1.55, [(0, 6.6), (50, 7.3), (120, 7.0), (190, 5.2), (250, 3.4), (300, 4.8)], WALL, holes=())
        l, r, back, front = -1.2, 1.35, -3.2, -1.0
        broken(h, (l, front), (r, front), [(0, 7.4), (.3, 8.4), (.6, 6.0), (1, 5.0)], WALL, holes=[(.95, 3.4, 1.55, 4.8)])
        broken(h, (r, front), (r, back), [(0, 5.0), (.5, 6.4), (1, 8.2)], WALL)
        broken(h, (r, back), (l, back), [(0, 8.2), (.4, 9.1), (1, 8.6)], WALL, holes=[(.95, 4.6, 1.55, 6.0)])
        broken(h, (l, back), (l, front), [(0, 8.6), (.5, 7.9), (1, 7.4)], WALL)
        around(h, -4.3, -.9, 1.15, [(0, 4.6), (70, 3.6), (150, 5.0), (230, 5.6), (310, 5.2)], WALL, 9)
        # The walls between them
        broken(h, (-3.7, .3), (-1.5, 2.2), [(0, 3.2), (.4, 2.2), (.7, 1.2), (1, .7)], WALL)
        broken(h, (.9, 2.6), (2.7, 1.7), [(0, 1.0), (.4, 2.0), (1, 3.7)], WALL)
        broken(h, (3.6, -.8), (1.35, -2.4), [(0, 3.8), (.5, 2.7), (1, 4.2)], WALL)
        broken(h, (-1.2, -2.6), (-3.8, -1.9), [(0, 4.4), (.35, 3.2), (.6, 3.6), (1, 4.0)], WALL)
        for k in range(3):
            h.box((-3.3 + k * .95 - .28, 3.0 + .2 * (k == 0), -2.45 + .2 * (2 - k)), (-3.3 + k * .95 + .28, 4.4, -2.1 + .2 * (2 - k)), WALL)
        # A hall of which one gable stands
        broken(h, (-2.9, -1.0), (-1.2, -.6), [(0, 2.2), (.5, 3.9), (1, 4.6)], GREY, holes=[(.55, 1.2, 1.1, 2.4)])
        for z in (-1.9, -1.3):
            h.beam((-3.2, 2.9, z - .3), (-1.0, 3.4, z), .16, .18, BURNT)
        # The arch of the gate has fallen: its stones lie on the way up
        h.beam((-1.4, .15, 2.3), (1.0, 1.7, 1.9), .5, .42, FALLEN, FALLEN)
        h.beam((-.2, -.1, 3.5), (2.0, .35, 2.7), .55, .42, FALLEN, FALLEN)
        h.beam((1.5, -.6, 4.0), (3.1, .1, 3.2), .5, .4, FALLEN, FALLEN)
        h.log((3.9, 0, .6), (4.1, 9.3, .55), .1, BURNT, sides=6, thin=.6)
        h.beam((2.9, 3.2, .1), (4.9, 4.4, 1.0), .18, .2, BURNT)
        rubble(h, [(-.6, 1.2, .5), (.3, .4, .42), (-1.8, .9, .4), (1.7, .2, .46), (-2.6, -.2, .36), (.1, 1.9, .34), (2.1, -.9, .4), (.9, 1.1, .3), (-.4, 3.1, .4)])
    strewn(h, 9, -6.4, 6.4, 4.0, 5.2, .22, .5, paint.PALE)
    rubble(h, [(6.6, 1.4, .5), (6.9, .2, .36), (-6.8, .4, .5), (-6.5, 1.9, .38)], paint.PALE)
    # Ivy goes up the rock and the towers
    for k in range(17):
        a = math.radians(-84 + 11 * k + h.rnd(-3, 3))
        if abs(math.sin(a)) < .22:
            continue
        x, z = math.sin(a) * 6.55, math.cos(a) * 4.65
        with h.at(x, 0, z, turn=math.degrees(math.atan2(math.sin(a) / 6.9, math.cos(a) / 4.9)), lean=-24):
            h.ivy(0, -.1, h.rnd(1.7, 2.3), h.rnd(1.3, 2.3), tint=GREEN)
    growth(h, [(-5.9, 2.4, .8), (-4.7, 3.7, .75), (-3.2, 4.5, .7), (5.6, 2.9, .8), (4.4, 4.0, .65), (6.6, -.6, .7), (-6.6, -.8, .8)])
    growth(h, [(-5.2, .5, .7)])
    with h.at(0, high, 0):
        for x, z, turn, wide, tall in ((3.9, 2.12, 0, 1.6, 2.7), (5.25, 1.35, 58, 1.4, 3.6), (-4.6, .22, -12, 1.5, 2.6), (-5.4, -.6, -72, 1.4, 3.0)):
            with h.at(x, 0, z, turn=turn):
                h.ivy(0, -.1, wide, tall, tint=GREEN)
    return h


HOUSES = {"ruined-guardhouse": guardhouse, "ruined-tower": tower, "ruined-castle": castle}
