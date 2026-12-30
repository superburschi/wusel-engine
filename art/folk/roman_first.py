# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Two seats for a whole people, for the Romans of The Settlers II - 10th Anniversary: the knights' castle from which one
begins in the first game, and the tent in which the second game's campaign begins. See `roman.py`."""
import math
import numpy as np
import paint
from kit import House
from roman import STONE, amphora, arched, gabled, lattice
from roman_town import BLUE, CLOTH, WOOD, crate, standard, weapons

WALL = paint.WALLING
SHAFT = paint.GREY_WALL
ROOF = paint.RED_TILES.dyed(1, .72, .66)


# The castle

def slit(h, x, z, r, y, turn, sides=14, wide=.34):
    """A narrow window in a round wall."""
    with h.at(x, 0, z, turn=turn):
        with h.at(z=r * math.cos(math.pi / sides) + .02):
            lattice(h, 0, y, wide, wide * 2.1)


def pointed(h, r, y, high, tiles=ROOF, sides=14, flag=.62):
    """A roof like a hat, a little hollow, with a ball and the owner's flag on its tip."""
    h.round([(r, y), (r * .66, y + high * .3), (r * .34, y + high * .64), (.05, y + high)], tiles, sides, repeat=max(3, round(2 * math.pi * r / 3.4 + 1)))
    h.round([(r - .3, y + .12), (r + .02, y - .1), (r, y + .02)], paint.DARK_ALONG.dyed(.6, .55, .5), sides, repeat=4)
    h.round([(.1, y + high - .12), (.17, y + high + .03), (.08, y + high + .16), (.04, y + high + .3)], paint.GILDED.of(fine=300), 7, repeat=1)
    if flag:
        h.flag(0, y + high + .1, 0, flag)


def round_tower(h, x, z, foot, shaft, roof, teeth=10, windows=(), flag=.62, tiles=ROOF):
    """`foot` and `shaft`: how wide and up to where. A gallery with teeth runs around where the one stands on the other."""
    (r, y), (r1, y1), (r2, high) = foot, shaft, roof
    h.tower(x, z, r, y, WALL, sides=14, teeth=teeth, foot=1.14, low=-.3)
    with h.at(x, 0, z):
        # What carries the gallery
        for k in range(teeth):
            with h.at(turn=360 * k / teeth):
                h.box((-.11, y - .55, r - .12), (.11, y - .16, r + .13), STONE, bottom=True)
        h.round([(r1 * 1.03, y - .1), (r1, y + 1.0), (r1, y1 - .3), (r1 + .2, y1 - .05), (r1 + .2, y1 + .12)], SHAFT, 14, repeat=max(2, round(2 * math.pi * r1 / 2.3)))
        h.round([(r1 + .05, y1 - .62), (r1 + .05, y1 - .42)], STONE, 14, repeat=4)
        pointed(h, r2, y1, high, tiles, flag=flag)
    for at, turn in windows:
        slit(h, x, z, r1 if at > y else r, at, turn)


def hillock(h, z, r, high):
    """Rock below, grass on top; its front is cut off where the gate stands."""
    sides = 26
    rings = [(1.0, -.35), (.965, high * .42), (.9, high * .8), (.78, high)]
    rough = [[1 + h.rnd(-.035, .035) for _ in range(sides)] for _ in rings]
    at = lambda i, k: np.array([math.sin(2 * math.pi * k / sides) * rings[i][0] * r * rough[i][k % sides], rings[i][1] + (h.rnd(-.05, .05)),
                                z + math.cos(2 * math.pi * k / sides) * rings[i][0] * r * .93 * rough[i][k % sides]])
    middle = np.array([0, 0, z])
    for i in range(len(rings) - 1):
        for k in range(sides):
            a = 2 * math.pi * (k + .5) / sides
            if math.cos(a) > .93:
                continue
            quad = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)]
            for three in ((0, 1, 2), (0, 2, 3)):
                h.shade([quad[c] for c in three], paint.ROCK.dyed(1, 1, .92) if i < 2 else paint.MOSSY.dyed(.85, 1, .55), middle, .45)
    top = [at(3, k) for k in range(sides)]
    grass = paint.MOSSY.dyed(.85, 1, .5)
    for k in range(sides):
        a, b = top[k], top[(k + 1) % sides]
        h.face([middle + (0, high, 0), a, b], [grass.at(.5, .5), grass.at(.5 + a[0] / r * .5, .5 - (a[2] - z) / r * .5), grass.at(.5 + b[0] / r * .5, .5 - (b[2] - z) / r * .5)], grass.picture, grass.tint)


def knights_castle():
    """A narrow hall between three towers of which no two are alike, on a hillock; a gate between two stout little towers."""
    h = House(71)
    z, high = -6.4, 1.05
    hillock(h, z, 6.1, high)
    # The hall, high and narrow, its gable to the front
    x0, x1, back, front, eaves, ridge = -1.95, 1.75, -9.0, -4.5, 8.6, 11.6
    middle, half = (x0 + x1) / 2, (x1 - x0) / 2
    for a, b, peak in (((x0, front), (x1, front), ridge - .15), ((x1, front), (x1, back), None), ((x1, back), (x0, back), ridge - .15), ((x0, back), (x0, front), None)):
        h.wall(a, b, eaves, WALL, .4, peak=peak)
    gabled(h, back, front, half, eaves, ridge, along="z", x=middle, paint_=ROOF, over=.4, ends=(.25, .3), board=STONE, crest=paint.RIDGE.dyed(.86, .6, .54))
    h.flag(middle, ridge + .1, front + .1, .62)
    for q in (x0, x1):
        for c in (back, front):
            for k in range(11):
                # Stones at the corners, in turn long and short
                w = .34 if k % 2 else .22
                h.box((q - w, .9 + k * .7, c - (.56 - w)), (q + w, 1.55 + k * .7, c + (.56 - w)), STONE.dyed(.93, .93, .95))
    with h.on((x0, front), (x1, front)):
        for q in (.75, 1.85, 2.95):
            lattice(h, q, 6.1, .62, 1.35)
        h.box((.2, 5.66, 0), (3.5, 5.86, .22), STONE)
        lattice(h, 1.85, 8.75, .5, .9)
        h.box((-.1, 8.1, 0), (3.8, 8.3, .16), STONE)
        h.shield(1.85, 4.95, .5, .06, ((.16, .3, .62), (.95, .88, .66)))
    for a, b in (((x1, front), (x1, back)), ((x0, back), (x0, front))):
        with h.on(a, b):
            for q in (1.0, 2.25, 3.5):
                lattice(h, q, 6.4, .5, 1.1)
                h.box((q + .42, .9, -.05), (q + .82, 5.3, .34), STONE.dyed(.95, .95, .97))
            h.box((0, 5.5, 0), (4.5, 5.72, .2), STONE)
    with h.on((x1, back), (x0, back)):
        for q in (1.2, 2.5):
            lattice(h, q, 6.2, .5, 1.1)
    # The towers: the strongest to the left, the highest behind, a low broad one to the right
    round_tower(h, -3.3, -6.2, (1.5, 7.4), (1.1, 11.6), (1.62, 3.7), windows=((3.0, -40), (5.2, 15), (9.2, 20), (9.2, -80), (9.2, 200), (4.4, -100)))
    round_tower(h, 1.35, -9.9, (1.3, 8.4), (.84, 14.4), (1.32, 3.9), 9, windows=((11.4, 0), (12.9, 70), (11.4, 180), (12.9, -70), (5.0, 180), (6.0, 90)))
    round_tower(h, 3.35, -5.7, (1.65, 5.9), (1.3, 8.7), (1.95, 3.5), 11, windows=((2.7, 40), (4.0, 0), (7.1, 10), (7.1, 80), (7.1, 150), (3.4, 110)))
    # What hangs on the walls: a turret on the strong tower, an oriel on the broad one
    for x, z0, y, y1, r, hat in ((-4.35, -7.2, 5.2, 8.9, .56, (.82, 2.2)), (4.7, -4.85, 3.4, 5.1, .5, (.74, 1.4))):
        with h.at(x, 0, z0):
            h.round([(0, y - 1.0), (r * .55, y - .55), (r, y), (r, y1), (r + .1, y1 + .06)], SHAFT, 10, repeat=2)
            h.round([(r + .05, y - .08), (r + .05, y + .1)], STONE, 10, repeat=2)
            pointed(h, hat[0], y1, hat[1], sides=10, flag=0)
        slit(h, x, z0, r, y + .5, math.degrees(math.atan2(x, 2.5)), 10, .3)
    # The gate: a low red roof between two little towers, from the hall down to the front
    g = -1.9
    for s in (-1, 1):
        h.tower(s * 1.75, g - .35, .92, 4.1, WALL, sides=12, teeth=7, foot=1.12, low=-.3)
        with h.at(s * 1.75, 0, g - .35):
            h.round([(.72, 4.0), (.72, 4.5)], SHAFT, 12, repeat=2)
            pointed(h, .86, 4.5, 1.7, sides=12, flag=.5)
        for y, turn in ((1.7, 12 * s), (2.75, 60 * s)):
            slit(h, s * 1.75, g - .35, .92, y, turn, 12, .26)
    h.wall((-1.2, g), (1.2, g), 3.7, WALL, -.3, holes=[h.gap(1.2, 1.5, 2.5)], peak=4.55)
    for a, b in (((1.2, g), (1.2, front)), ((-1.2, front), (-1.2, g))):
        h.wall(a, b, 3.7, WALL, -.3)
    gabled(h, front, g, 1.2, 3.7, 4.65, along="z", paint_=ROOF, over=.3, ends=(0, .12), board=STONE, crest=paint.RIDGE.dyed(.86, .6, .54))
    with h.on((-1.2, g), (1.2, g)), h.dyed(.62, .55, .52):
        arched(h, 1.2, 1.5, 2.5, stone=STONE.dyed(1, 1, 1), step=False)
    with h.on((-1.2, g), (1.2, g)):
        h.shield(1.2, 3.28, .34, .1, ((.16, .3, .62), (.95, .88, .66)))
    # The bridge of planks before it
    for k in range(9):
        c = g + .2 + k * .27
        h.box((-.98 + h.rnd(-.05, .05), -.05, c - .125), (.98 + h.rnd(-.05, .05), .11 + h.rnd(0, .025), c + .125), paint.ALONG.dyed(.9, .82, .74))
    for s in (-1, 1):
        for c in (g + .75, g + 2.35):
            h.log((s * 1.06, -.3, c), (s * 1.06, .95, c), .1, paint.BARK, sides=6)
        h.string((s * 1.06, .86, g + .75), (s * 1.06, .86, g + 2.35), .09, paint.ROPE)
        h.string((s * .98, 1.5, g + .05), (s * 1.06, .86, g + .75), .09, paint.ROPE)
    # Boulders and bushes where the hillock begins
    for a, r, size in ((-28, 5.75, .62), (-36, 6.0, .42), (30, 5.7, .55), (47, 6.0, .7), (76, 6.1, .5), (118, 6.0, .75), (150, 5.7, .5), (195, 5.7, .65), (232, 6.0, .55), (262, 6.15, .72), (292, 6.1, .45)):
        a = math.radians(a)
        h.stone(math.sin(a) * r, .1, z + math.cos(a) * r * .93, size, paint.BOULDERS.dyed(.92, .92, .9))
    for a, r, size in ((-48, 5.0, .62), (-62, 5.2, .45), (58, 5.1, .6), (100, 4.9, .5), (170, 5.0, .7), (215, 5.0, .55), (250, 4.9, .45), (140, 4.8, .4)):
        a = math.radians(a)
        h.bush(math.sin(a) * r, z + math.cos(a) * r * .93, size, (.9, 1, .75), y=high - .25)
    h.entry = [0, 0, g + .35]
    return h


# The tent

def sagging(h, a, b, c, d, paint_, across=5, up=4, belly=.12, low=.05):
    """A cloth between four corners, left and right below, right and left above. It hangs between them."""
    a, b, c, d = (np.array(p, float) for p in (a, b, c, d))
    n = np.cross(b - a, d - a)
    n = n / np.linalg.norm(n)
    points = [[None] * (up + 1) for _ in range(across + 1)]
    for i in range(across + 1):
        for j in range(up + 1):
            u, v = i / across, j / up
            p = (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v
            points[i][j] = p - n * belly * 4 * v * (1 - v) * (.5 + 2 * u * (1 - u)) - np.array([0, low * 4 * u * (1 - u) * (.3 + v), 0])
    h.grid(points, paint_)
    return points


def valance(h, line, drop, tint, out):
    """A strip with a zigzag edge along a line of places."""
    c = CLOTH.dyed(*tint)
    for p, q in zip(line, line[1:]):
        p, q = np.asarray(p, float), np.asarray(q, float)
        n = max(1, round(np.linalg.norm(q - p) / .5))
        for k in range(n):
            a, b = p + (q - p) * k / n, p + (q - p) * (k + 1) / n
            m = (a + b) / 2
            y = np.array([0, 1, 0])
            o = np.asarray(out, float) * .03
            five = [a + o, a + o - y * drop * .55, m + o * 2.4 - y * drop, b + o - y * drop * .55, b + o]
            uv = [c.at(0, 1), c.at(0, .8), c.at(.12, .7), c.at(.24, .8), c.at(.24, 1)]
            h.face(five, uv, c.picture, c.tint, [np.asarray(out, float) * .8 + (0, .35, 0)] * 5)


def paling(h, line, high=1.0, every=.44):
    """Pointed sticks beside each other along a line on the ground, held by a rail."""
    for a, b in zip(line, line[1:]):
        a, b = np.asarray(a, float), np.asarray(b, float)
        n = max(1, round(np.linalg.norm(b - a) / every))
        for k in range(n + 1 if b is np.asarray(line[-1]) else n):
            x, z = a + (b - a) * k / n
            t = high * h.rnd(.88, 1.12)
            with h.at(x, 0, z, turn=h.rnd(0, 70), lean=h.rnd(-4, 4), roll=h.rnd(-4, 4)):
                h.round([(.1, -.25), (.095, t - .2), (0, t + .06)], paint.BARK.dyed(1, .92, .82), 5, repeat=1)
        h.beam((a[0], high * .55, a[1]), (b[0], high * .55, b[1]), .09, .11, paint.BEAM)


def stake(h, x, z, turn):
    with h.at(x, 0, z, turn=turn, lean=-24):
        h.beam((0, -.15, 0), (0, .42, 0), .09, .09, WOOD)


def tent():
    """A tent of white cloth with blue edges within a low paling; before it a fire, and what an expedition needs."""
    h = House(72)
    back, front, half, wall, ridge = -7.6, -2.3, 2.45, 1.45, 4.25
    long = front - back
    # The roof, in two cloths over a pole
    left = sagging(h, (-half, wall, back), (-half, wall, front), (0, ridge, front), (0, ridge, back), CLOTH, 6, 4)
    right = sagging(h, (half, wall, front), (half, wall, back), (0, ridge, back), (0, ridge, front), CLOTH, 6, 4)
    for s, side in ((-1, left), (1, right)):
        # A little way over the wall, then the valance
        edge = [p[0] for p in side]
        eave = [p + (s * .28, -.3, 0) for p in edge]
        order = lambda i: [edge[i], edge[i + 1]]
        for i in range(len(edge) - 1):
            q = [eave[i], eave[i + 1], edge[i + 1], edge[i]]
            h.face(q, [CLOTH.at(.1, .3), CLOTH.at(.6, .3), CLOTH.at(.6, .5), CLOTH.at(.1, .5)], CLOTH.picture, CLOTH.tint, [np.array((s * .75, .65, 0))] * 4)
        valance(h, eave, .46, BLUE, (s, 0, 0))
        # The wall below, with a blue band along the ground
        w = s * (half - .06)
        a, b = ((w, back), (w, front)) if s < 0 else ((w, front), (w, back))
        n = 10
        fold = lambda k: s * (.05 if k % 2 else -.05)
        for k in range(n):
            p, q = (a[1] + (b[1] - a[1]) * i / n for i in (k, k + 1))
            for y0, y1, c in ((0, .34, CLOTH.dyed(*BLUE)), (.34, wall + .02, CLOTH.dyed(.94, .93, .9))):
                f = [(w + fold(k), y0, p), (w + fold(k + 1), y0, q), (w + fold(k + 1) * .4, y1, q), (w + fold(k) * .4, y1, p)]
                h.face(f, [c.at(.1, y0 / 2.2), c.at(.35, y0 / 2.2), c.at(.35, y1 / 2.2), c.at(.1, y1 / 2.2)], c.picture, c.tint)
        # Ropes to stakes in the ground
        for i in range(0, len(edge), 2):
            p = eave[i]
            x, z = s * (half + 1.35), p[2] + (p[2] - (back + front) / 2) * .08
            h.string(p + (0, .06, 0), (x, .3, z), .05, paint.ROPE)
            stake(h, x, z, 90 * s)
    # The ends: behind closed, in front open between two cloths that are tied back
    slope = (ridge - wall) / half
    c = CLOTH.dyed(.97, .96, .93)
    h.flat([(-half, 0), (half, 0), (half, wall), (0, ridge), (-half, wall)], c, (0, 0, back), (-1, 0, 0))
    h.flat([(-half, 0), (half, 0), (half, .34), (-half, .34)], CLOTH.dyed(*BLUE), (0, 0, back - .03), (-1, 0, 0))
    wide, high = .95, 2.75
    for s in (-1, 1):
        points = [(s * half, 0), (s * wide, 0), (s * wide * .86, 1.1), (0, high), (0, ridge), (s * half, wall)]
        h.flat(points if s < 0 else points[::-1], c, (0, 0, front))
        blue = [(s * half, 0), (s * wide, 0), (s * wide * .98, .34), (s * half, .34)]
        h.flat(blue if s < 0 else blue[::-1], CLOTH.dyed(*BLUE), (0, 0, front + .03))
        # The cloth that was the door, rolled aside
        line = [(s * (wide + .08), .06), (s * wide * .92, 1.1), (s * .08, high + .02)]
        for (p, q), r in zip(zip(line, line[1:]), ((.17, .11), (.11, .05))):
            a, b = np.array([p[0], p[1], front + .08]), np.array([q[0], q[1], front + .08])
            h.log(a, b, r[0], CLOTH.dyed(.9, .88, .82), CLOTH, 6, r[1] / r[0])
        h.beam((s * (wide * .92 - .13), 1.1, front + .1), (s * (wide * .92 + .16), 1.13, front + .1), .1, .26, paint.ROPE.dyed(.8, .3, .2))
        # Along the edge of the gable
        steps = 6
        line = [np.array([s * half * (1 - k / steps), wall + slope * half * k / steps, front + .06]) for k in range(steps + 1)]
        for p, q in zip(line, line[1:]):
            drop = .34
            f = [p, q, q - (0, drop * .6, 0), (p + q) / 2 - (0, drop * 1.35, 0), p - (0, drop * .6, 0)]
            b = CLOTH.dyed(*BLUE)
            uv = [b.at(0, 1), b.at(.24, 1), b.at(.24, .8), b.at(.12, .7), b.at(0, .8)]
            h.face(f, uv, b.picture, b.tint, [(0, .2, .98)] * 5)
    # Dark inside
    h.flat([(-half + .4, 0), (half - .4, 0), (half - .4, wall - .3), (0, ridge - .6), (-half + .4, wall - .3)], paint.DARK_ALONG.dyed(.2, .16, .13), (0, 0, front - 1.3), solid=False)
    h.flat([(-half + .1, back + 4.0), (half - .1, back + 4.0), (half - .1, front), (-half + .1, front)][::-1], paint.WEAVE.dyed(.6, .5, .45), (0, .04, 0), (1, 0, 0), (0, 0, 1), solid=False)
    # The poles, and the one on which the roof lies
    h.log((0, ridge - .05, back - .35), (0, ridge - .05, front + .4), .09, WOOD, sides=6)
    for z in (back - .16, front + .2):
        h.round_at((0, ridge + .1, z), [(.08, 0), (.19, .14), (.19, .24), (0, .5)], paint.GILDED.of(fine=300), 7)
    h.log((0, -.3, back - .16), (0, ridge + .1, back - .16), .1, WOOD, sides=6)
    # The paling, open to the front
    l, r, f, b = -5.3, 5.3, .7, -8.7
    paling(h, [(-1.7, f + .25), (-3.6, f), (-4.9, f - .9), (l, -2.6), (l, -6.6), (-4.6, -8.1), (-3.0, b), (0, b - .1), (3.0, b), (4.6, -8.1), (r, -6.6), (r, -2.6), (4.9, f - .9), (3.6, f), (1.7, f + .25)])
    for s in (-1, 1):
        h.log((s * 1.62, -.3, f + .27), (s * 1.62, 1.75, f + .27), .15, paint.BARK, sides=7)
        h.round_at((s * 1.62, 1.72, f + .27), [(.16, 0), (.2, .1), (0, .32)], CLOTH.dyed(*BLUE), 7)
    # The eagle to the left of the door, the owner's flag to the right
    standard(h, -1.85, -1.55, high=3.9)
    h.flag(1.95, 0, -1.45, 1.25)
    # A fire with its kettle
    with h.at(3.55, 0, -.95):
        for k in range(8):
            a = 2 * math.pi * k / 8
            h.stone(math.cos(a) * .55, .06, math.sin(a) * .55, .17, paint.BOULDERS)
        for k in range(4):
            a = math.pi * k / 4
            h.log((math.cos(a) * .42, .08, math.sin(a) * .42), (-math.cos(a) * .42, .2, -math.sin(a) * .42), .075, paint.BARK, sides=5)
        for k in range(3):
            a = 2 * math.pi * k / 3 + .4
            h.log((math.cos(a) * .85, -.1, math.sin(a) * .85), (-math.cos(a) * .08, 1.85, -math.sin(a) * .08), .05, WOOD, sides=5)
        h.string((0, 1.72, 0), (0, 1.15, 0), .05, paint.IRON)
        h.round([(.12, .68), (.32, .78), (.36, .98), (.28, 1.14), (.32, 1.18)], paint.IRON.dyed(.5, .5, .5), 9, repeat=2)
        h.disc(.29, 1.1, paint.PLASTER.dyed(.5, .3, .12), 9)
        h.burst("fire", (0, .2, 0))
        h.burst("smoke", (0, 1.3, 0))
    # Stores beside the tent
    h.barrel(-4.25, -5.0, .42, 1.05)
    h.barrel(-4.3, -5.95, .42, 1.05)
    h.barrel(-3.6, -1.0, .4, 1.0, open=paint.WATER)
    h.barrel(-4.35, -3.9, .36, .95, 0, lying=12)
    crate(h, 4.25, -5.7, .85, turn=8)
    crate(h, 4.35, -4.7, .75, turn=-12)
    crate(h, 4.28, -5.35, .6, y=.85, turn=30)
    h.sack(4.2, -3.6, .38, .75)
    h.sack(4.55, -3.0, .34, .68)
    amphora(h, -3.0, -.55, size=.85)
    weapons(h, -4.2, -2.55, 62, 1.7)
    h.entry = [0, 0, front + .2]
    return h


HOUSES = {"knights-castle": knights_castle, "tent": tent}
