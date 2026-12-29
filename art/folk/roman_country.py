# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Still more houses for the Romans of The Settlers II - 10th Anniversary: what the peoples of the fourth game that are
shown as Romans dig, grow, keep and trade. See `roman.py`."""
import math
import numpy as np
from kit import House, unit
import paint
from roman import STONE, amphora, arched, cap, chimney, column, cornice, gabled, hipped, lattice, pediment, walls
from roman_town import (BALL, BLACK_RIDGE, BLUE, CLOTH, GREEN, RED, WHITE, WOOD, YELLOW, awning, basket, bench, crate, cypress, flowers, low_wall,
                        shutters, standard, tree)

SULPHUR = paint.WHITE_MARBLE.dyed(.95, .74, .12)
HONEY = CLOTH.dyed(.95, .62, .12)
SKEP = paint.BALE.of(fine=150)


# Small things

def mound(h, x, z, r, high, rock, gate=0.0, over=2.4, sides=16, uneven=.12, squash=1.0, tip=.25):
    """A hill of rock; `gate`: half the width of the gap in its front, as high as `over`. Returns how high it is somewhere."""
    rings = [(1.0, -.3), (.97, .22), (.86, .5), (.7, .74), (.48, .92), (tip, 1.0), (0, 1.0 + tip * .1)]
    middle = np.array([x, high * .3, z])
    at = np.zeros((len(rings), sides, 3))
    for i, (q, y) in enumerate(rings):
        for k in range(sides):
            a = 2 * math.pi * (k + .5) / sides
            f = 1 + (h.rnd(-uneven, uneven) if q else 0)
            at[i, k] = x + math.sin(a) * q * r * f, y * high + (h.rnd(-.06, .06) * high if 0 < i < len(rings) - 1 else 0), z + math.cos(a) * q * r * f * squash
    for i in range(len(rings) - 1):
        for k in range(sides):
            n = (k + 1) % sides
            quad = [at[i, k], at[i, n], at[i + 1, n], at[i + 1, k]]
            if gate and max(p[2] for p in quad) > z and max(p[1] for p in quad[:2]) < over and min(p[0] for p in quad) < gate and max(p[0] for p in quad) > -gate:
                continue
            for three in ((0, 1, 2), (0, 2, 3)):
                q = [quad[c] for c in three]
                if np.linalg.norm(np.cross(q[1] - q[0], q[2] - q[0])) > 1e-6:
                    h.shade(q, rock, middle, .45)


def cart(h, x, z, turn=0.0, what=None, y=0.0):
    """A miners' cart on four small wheels."""
    with h.at(x, y, z, turn=turn):
        a, b = .5, .72
        for (p, q) in (((-a, b), (a, b)), ((a, b), (a, -b)), ((a, -b), (-a, -b)), ((-a, -b), (-a, b))):
            lean = 1.18
            quad = [(p[0], .3, p[1]), (q[0], .3, q[1]), (q[0] * lean, .92, q[1] * lean), (p[0] * lean, .92, p[1] * lean)]
            uv = [paint.CAMP_WOOD.at(*c) for c in ((0, 0), (.4, 0), (.4, .25), (0, .25))]
            h.face(quad, uv, paint.CAMP_WOOD.picture, (.72, .62, .55))
            h.face(quad[::-1], uv[::-1], paint.CAMP_WOOD.picture, (.4, .35, .3))
            h.beam((p[0] * lean, .94, p[1] * lean), (q[0] * lean, .94, q[1] * lean), .08, .08, paint.IRON)
        h.box((-a, .24, -b), (a, .32, b), paint.BEAM, bottom=True)
        for s in (-1, 1):
            for c in (-.45, .45):
                h.wheel(s * (a + .06), .22, c, .22, turn=90 * s, wood=paint.IRON, spokes=4)
        if what is not None:
            for k in range(11):
                h.stone(h.rnd(-.4, .4), .8 + h.rnd(0, .22), h.rnd(-.6, .6), h.rnd(.16, .27), what, seed=k + 5)


def rails(h, a, b, wide=.92):
    """Two rails on sleepers, along z."""
    n = max(2, round((b - a) / .5))
    for k in range(n):
        c = a + (b - a) * (k + .5) / n
        h.box((-wide / 2 - .25, -.1, c - .09), (wide / 2 + .25, .05, c + .09), paint.BEAM)
    for s in (-1, 1):
        h.box((s * wide / 2 - .04, .04, a), (s * wide / 2 + .04, .12, b), paint.IRON)


def skep(h, x, y, z, size=1.0, turn=0.0):
    """A hive of straw."""
    with h.at(x, y, z, turn=turn, size=size):
        line = [(.34, 0), (.38, .14), (.37, .34), (.29, .52), (.15, .64), (0, .68)]
        h.round(line, SKEP, 9, repeat=3)
        for q, c in ((.385, .1), (.385, .28), (.33, .46)):
            h.round([(q, c - .025), (q + .025, c), (q - .01, c + .03)], paint.ROPE.of(bottom=paint.ROPE.top + 8), 9)
        dark = paint.HOLLOW.dyed(.3, .25, .2)
        h.face([(-.07, .06, .395), (.07, .06, .395), (.06, .17, .4), (-.06, .17, .4)], [dark.at(*c) for c in ((0, 0), (1, 0), (1, 1), (0, 1))], dark.picture, dark.tint, solid=False)


def hives(h, x, z, turn=0.0, many=4, rows=2, wide=3.6):
    """Shelves full of them under a small roof."""
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.beam((s * wide / 2, -.2, .38), (s * wide / 2, 2.55, .38), .13, .13, WOOD, closed=False)
            h.beam((s * wide / 2, -.2, -.38), (s * wide / 2, 2.85, -.38), .13, .13, WOOD, closed=False)
        for j in range(rows):
            y = .45 + j * 1.05
            h.box((-wide / 2 - .1, y - .1, -.48), (wide / 2 + .1, y, .5), paint.BOARDS, bottom=True)
            for k in range(many):
                skep(h, (k - (many - 1) / 2) * wide / many * .98, y, .02, 1.08 + h.rnd(-.06, .06), h.rnd(-14, 14))
        long = math.hypot(1.5, .5)
        h.flat([(0, 0), (wide + .6, 0), (wide + .6, long), (0, long)], paint.SHAKES, (-wide / 2 - .3, 2.5, .8), (1, 0, 0), (0, .5, -1.5), start=(0, 0))
        h.flat([(0, 0), (wide + .6, 0), (wide + .6, long), (0, long)], paint.DARK_ALONG, (wide / 2 + .3, 2.4, .8), (-1, 0, 0), (0, .5, -1.5))
        h.panel(-wide / 2, .4, wide / 2, 2.7, paint.ALONG.dyed(.7, .62, .55), -.44)
        h.flat([(-wide / 2, .4), (wide / 2, .4), (wide / 2, 2.7), (-wide / 2, 2.7)], paint.ALONG.dyed(.7, .62, .55), (0, 0, -.46), (-1, 0, 0))


def sunflower(h, x, z, high=2.2, turn=0.0, y=0.0, size=1.0):
    """One of them, its face to the front."""
    with h.at(x, y, z, turn=turn, lean=h.rnd(-2, 6)):
        green = CLOTH.dyed(.42, .55, .22)
        h.log((0, -.1, 0), (0, high, 0), .045, green, green, 5, .8)
        a = paint.LEAVES
        for k in range(4):
            with h.at(0, high * (.25 + .17 * k), 0, turn=k * 137):
                p = [(.06, 0, .02), (-.06, 0, .02), (-.26, .16, .52), (.26, .16, .52)]
                uv = [a.at(*c) for c in ((.3, 0), (.5, 0), (.62, .35), (.2, .35))]
                h.face(p, uv, a.picture, (.85, 1, .7), [(0, 1, .2)] * 4, solid=False)
                h.face([(a_, b - .008, c) for a_, b, c in p[::-1]], uv[::-1], a.picture, (.6, .75, .5), [(0, -1, -.2)] * 4, solid=False)
        with h.at(0, high, .06, lean=72, size=size):
            petal, seeds = CLOTH.dyed(1, .74, .1), paint.BARK.dyed(.55, .4, .3)
            n = 13
            for k in range(n):
                m, up = 2 * math.pi * k / n, .03 * (k % 2)
                p = [(math.sin(m + b) * q, .015 + up * c, math.cos(m + b) * q) for b, q, c in ((0, .15, 0), (-.21, .31, 1), (0, .47, 1.6), (.21, .31, 1))]
                uv = [petal.at(*e) for e in ((.05, 0), (.1, .08), (.05, .16), (0, .08))]
                h.face(p, uv, petal.picture, petal.tint if k % 2 else (.95, .64, .08), [(0, 1, 0)] * 4, solid=False)
                h.face([(a, b - .008, c) for a, b, c in p[::-1]], uv[::-1], petal.picture, (.7, .5, .1), [(0, -1, 0)] * 4, solid=False)
            h.round([(.24, .0), (.2, .08), (0, .11)], seeds, 9, repeat=2)


def heap(h, x, z, r, high, what, y=0.0, sides=9):
    with h.at(x, y, z):
        h.round([(r, -.05), (r * .72, high * .5), (r * .3, high * .88), (0, high)], what, sides, repeat=2, wild=.08)


def leanto(h, l, r, z, deep, top, low, tiles=paint.TILES, posts=2, under=True):
    """A roof that leans on the wall at `z` and stands on posts in front of it."""
    up, long = (0, top - low, -deep), math.hypot(deep, top - low)
    h.flat([(0, 0), (r - l, 0), (r - l, long), (0, long)], tiles, (l, low, z + deep), (1, 0, 0), up, start=(0, 0))
    h.flat([(0, 0), (r - l, 0), (r - l, .16), (0, .16)], tiles.of(top=tiles.bottom - .16 * tiles.fine).dyed(.8, .75, .7), (l, low - .16, z + deep), (1, 0, 0), start=(0, 0))
    if under:
        h.flat([(0, 0), (r - l, 0), (r - l, long), (0, long)], paint.DARK_ALONG, (r, low - .16, z + deep), (-1, 0, 0), up)
    for x in (l, r):
        h.beam((x, low - .06, z + deep), (x, top - .06, z), .14, .22, WOOD)
    for k in range(posts):
        x = l + .3 + (r - l - .6) * k / max(posts - 1, 1)
        h.beam((x, -.2, z + deep - .3), (x, low - .12, z + deep - .3), .2, .2, WOOD, closed=False)
    h.beam((l + .1, low - .16, z + deep - .3), (r - .1, low - .16, z + deep - .3), .2, .2, WOOD)


# Dug and traded

def sulphur_mine():
    """A hill of yellow rock with a gate of marble, the shaft's tower on its back, as the 10th Anniversary's own mines."""
    h = House(51)
    rock = paint.GREEN_ROCK.dyed(1.0, .86, .5)
    mound(h, 0, -3.5, 3.9, 3.5, rock, 1.35, 2.3)
    # The gate and the way in
    for s in (-1, 1):
        h.box((s * 1.2 - .28, -.3, -.55), (s * 1.2 + .28, 2.35, .35), paint.WHITE_MARBLE, ends=paint.WHITE_MARBLE)
        h.box((s * 1.2 - .38, -.3, -.6), (s * 1.2 + .38, .22, .46), STONE)
    h.box((-1.75, 2.35, -.7), (1.75, 2.85, .48), paint.WHITE_MARBLE, ends=paint.WHITE_MARBLE)
    h.box((-1.9, 2.85, -.75), (1.9, 3.0, .58), STONE)
    with h.at(0, 0, -.5):
        h.hollow(-.95, 0, .95, 2.36, 1.7, paint.DARK_UP.dyed(.5, .42, .36))
        for c in (-.1, -.85):
            for s in (-1, 1):
                h.beam((s * .84, 0, c), (s * .84, 2.2, c), .18, .18, paint.BEAM, closed=False)
            h.beam((-.95, 2.2, c), (.95, 2.2, c), .18, .18, paint.BEAM)
    rails(h, -1.9, 2.1)
    cart(h, 0, 1.15, 4, SULPHUR)
    # The tower: four posts that lean together, a wheel turns on it
    with h.at(.75, 2.7, -4.3):
        feet, head = 1.05, .55
        for a in (-1, 1):
            for c in (-1, 1):
                h.beam((a * feet, -.4, c * feet), (a * head, 2.9, c * head), .22, .22, paint.BEAM)
        for y, q in ((.75, .87), (1.9, .7)):
            for a in (-1, 1):
                h.beam((-q - .1, y, a * q), (q + .1, y, a * q), .13, .15, paint.BEAM)
                h.beam((a * q, y + .02, -q - .1), (a * q, y + .02, q + .1), .13, .15, paint.BEAM)
        h.box((-1.0, 2.86, -1.0), (1.0, 3.0, 1.0), paint.BOARDS, bottom=True)
        for a in (-1, 1):
            h.beam((a * .3, 3.0, 0), (a * .3, 3.75, 0), .14, .3, paint.BEAM)
        with h.moving("work", "spin", (0, 3.6, 0), (1, 0, 0), 360, 3.5):
            h.wheel(0, 3.6, 0, .6, turn=90)
            h.log((-.45, 3.6, 0), (.45, 3.6, 0), .07, paint.IRON, paint.IRON, 6)
        h.string((0, 3.6, .58), (0, .2, .5), .06, paint.ROPE)
        h.round_at((0, .1, .5), [(.24, 0), (.32, .5)], paint.PLANK_GATE.of(fine=130), 8)
    # What came out: yellow crystals and lumps, steam from the cracks
    for x, z, size in ((-2.75, -.55, .55), (-3.35, -1.5, .45), (2.85, -.75, .6), (3.5, -1.9, .42), (-1.9, .25, .3), (2.2, .1, .33), (-2.6, -2.6, .5)):
        h.stone(x, size * .5 if z > -2 else 1.9, z, size, SULPHUR, 1.0, seed=round(x * 10) % 97)
    for x, z, turn in ((-2.3, .05, 10), (3.05, .15, -30)):
        for k in range(4):
            with h.at(x + h.rnd(-.25, .25), 0, z + h.rnd(-.25, .25), turn=turn + 90 * k, lean=h.rnd(8, 32)):
                h.round([(.13, -.1), (.13, h.rnd(.45, .8)), (0, h.rnd(.9, 1.1))], SULPHUR.dyed(1, 1, .8), 5, repeat=1, smooth=False)
    heap(h, 2.9, 1.35, .8, .75, SULPHUR)
    for x, z in ((-2.2, 1.35), (-1.45, 1.75)):
        h.barrel(x, z, .36, .8, open=SULPHUR)
    h.log((-2.9, 1.0, 1.1), (-2.75, -.05, 1.3), .045, paint.BRIGHT, sides=5)
    h.beam((-3.2, .98, 1.05), (-2.6, 1.02, 1.12), .08, .08, paint.IRON)
    h.burst("smoke", (-1.8, 2.9, -4.0))
    h.entry = [0, 0, -.3]
    return h


def market():
    """A round place with an eagle on its pillar, stalls on it and half a ring of columns behind."""
    h = House(52)
    z = -4.1
    with h.at(0, 0, z):
        h.round([(4.95, -.3), (4.95, .12)], paint.FLAGS, 28, repeat=7)
        h.ring(3.3, 4.95, .12, paint.FLAGS, 28)
        h.ring(1.55, 3.3, .125, paint.MARBLE, 28)
        h.ring(0, 1.6, .12, paint.FLAGS.dyed(.85, .8, .8), 14)
        # The pillar
        h.round([(1.35, .1), (1.35, .36), (1.05, .36), (1.05, .62)], paint.WHITE_MARBLE, 8, repeat=4, smooth=False)
        h.ring(0, 1.35, .361, paint.WHITE_MARBLE, 8)
        h.ring(0, 1.05, .62, paint.WHITE_MARBLE, 8)
        h.box((-.6, .6, -.6), (.6, 1.65, .6), paint.SLAB.of(fine=110))
        h.box((-.72, 1.65, -.72), (.72, 1.82, .72), STONE)
        column(h, 0, 0, 3.0, .34, 1.8)
        h.round_at((0, 4.78, 0), [(.42, 0), (.3, .1), (.26, .26), (.44, .44), (.44, .52), (0, .56)], paint.GILDED, 10)
        e = paint.EAGLE
        for flip in (False, True):
            p = [(-.8, 5.3, 0), (.8, 5.3, 0), (.8, 7.0, 0), (-.8, 7.0, 0)]
            uv = [e.at(0, .25), e.at(1, .25), e.at(1, 1), e.at(0, 1)]
            h.face(p[::-1] if flip else p, uv[::-1] if flip else uv, e.picture, (1, 1, 1), solid=False)
        # Half a ring of columns with the beam they carry
        r, many = 4.35, 7
        for k in range(many):
            a = 180 - 72 + 144 * k / (many - 1)
            with h.at(math.sin(math.radians(a)) * r, .12, math.cos(math.radians(a)) * r, turn=a):
                column(h, 0, 0, 3.0, .24, sides=8)
        half = (180 - 77, 180 + 77)
        low, high = 3.12, 3.56
        for line, what in (([(r + .32, low), (r + .32, high)], paint.WAVES.of(fine=106)), ([(r - .32, high), (r - .32, low)], paint.WAVES.of(fine=106)),
                           ([(r + .32, high), (r + .44, high + .08), (r + .44, high + .2)], STONE), ([(r + .44, high + .2), (r - .44, high + .2)], STONE),
                           ([(r - .44, high + .2), (r - .44, high + .08), (r - .32, high)], STONE), ([(r - .32, low), (r + .32, low)], STONE)):
            h.round(line, what, 14, half=half)
        for a in half:
            with h.at(turn=a):
                s = 1 if a > 180 else -1
                p = [(0, low, r - .32), (0, low, r + .32), (0, high + .2, r + .44), (0, high + .2, r - .44)]
                h.face(p[::-1] if s < 0 else p, [STONE.at(*c) for c in ((0, 0), (.3, 0), (.3, .3), (0, .3))][::-1 if s < 0 else 1], STONE.picture, STONE.tint)
    # Three stalls
    for x, c, turn, tints, what in ((-2.75, -2.3, 38, (RED, WHITE), (CLOTH.dyed(.8, .2, .12), CLOTH.dyed(.55, .65, .2), CLOTH.dyed(*YELLOW))),
                                    (2.75, -2.3, -38, (BLUE, WHITE), (CLOTH.dyed(.95, .55, .15), CLOTH.dyed(.5, .15, .35), CLOTH.dyed(.45, .6, .25)))):
        with h.at(x, .12, c, turn=turn):
            h.box((-1.05, 0, -.4), (1.05, .85, .35), paint.PLANK_GATE.of(fine=100), top=paint.BOARDS)
            for s in (-1, 1):
                h.beam((s * 1.12, -.1, -.75), (s * 1.12, 2.5, -.75), .11, .11, WOOD, closed=False)
            h.beam((-1.2, 2.5, -.75), (1.2, 2.5, -.75), .11, .11, WOOD)
            awning(h, -1.2, 1.2, 2.52, 1.6, .55, tints, z=-.8, poles=True)
            for k in range(3):
                basket(h, -.66 + .66 * k, .0, what[k], .25, .85, .22)
    with h.at(-2.9, .12, -6.0, turn=58):
        h.box((-.9, 0, -.35), (.9, .8, .35), paint.BOARDS)
        awning(h, -1.05, 1.05, 2.3, 1.2, .4, (YELLOW, WHITE), z=-.6)
        for s in (-1, 1):
            h.beam((s * .98, -.1, -.56), (s * .98, 2.3, -.56), .1, .1, WOOD, closed=False)
        for k in range(4):
            amphora(h, -.6 + .4 * k, 0, .8, .42, ((.86, .5, .34), (.75, .8, .95), (.8, .62, .4), (.5, .55, .45))[k])
    # Wares around them
    for x, c, size, turn in ((3.2, -6.0, .85, 20), (3.35, -5.05, .7, -10), (-3.9, -3.6, .7, 32)):
        crate(h, x, c, size, .12, turn)
    crate(h, 3.25, -6.0, .6, .76, -8, CLOTH.dyed(.8, .3, .12))
    for x, c in ((2.5, -6.7), (-1.5, -7.0)):
        h.barrel(x, c, .38, .9, .12)
    for x, c in ((1.55, -.95), (2.05, -.75), (1.8, -.4)):
        h.sack(x, c, .34, .66, .12)
    amphora(h, -1.6, -.75, .12, .8)
    amphora(h, -2.1, -.65, .12, .7, (.8, .62, .4))
    for s in (-1, 1):
        cypress(h, s * 5.1, -1.6, 3.2, .45)
    h.entry = [0, .1, -.6]
    return h


def stockyard():
    """A paved place for wares under the sky, a low wall behind it and a roof over one end."""
    h = House(53)
    l, r, b, f = -4.6, 4.6, -8.2, .1
    h.box((l, -.3, b), (r, .08, f), paint.COBBLES, top=paint.FLAGS)
    h.panel_flat((l + 1.1, -4.6), (r - 1.1, f - .9), .1, paint.MARBLE.dyed(.95, .93, .9))
    # Corners of stone with a ball on each, chains between them
    posts = [(l + .3, f - .3), (l + .3, -2.7), (l + .3, -5.2), (r - .3, f - .3), (r - .3, -2.7), (r - .3, -5.2), (-1.5, f - .3), (1.5, f - .3)]
    for x, z in posts:
        h.box((x - .24, 0, z - .24), (x + .24, .95, z + .24), paint.PALE.of(fine=110))
        h.box((x - .32, .95, z - .32), (x + .32, 1.08, z + .32), STONE)
        h.ball(x, 1.27, z, .22, paint.WHITE_MARBLE, 8, 4)
    for a, b_ in ((0, 1), (1, 2), (3, 4), (4, 5), (0, 6), (7, 3)):
        p, q = np.array([posts[a][0], .82, posts[a][1]]), np.array([posts[b_][0], .82, posts[b_][1]])
        last = p
        for k in range(1, 5):
            t = k / 4
            now = p + (q - p) * t - (0, math.sin(t * math.pi) * .32, 0)
            h.string(last, now, .08, paint.ROPE)
            last = now
    # The roofed end: columns in front, a wall behind
    h.wall((r - .2, b + .2), (l + .2, b + .2), 3.0, paint.PLASTER, 0)
    h.wall((l + .2, b + .5), (r - .2, b + .5), 2.9, paint.PLASTER, .0)
    for x in (l + .2, r - .2):
        h.box((x - .2, 0, b + .15), (x + .2, 3.0, b + .55), paint.PILASTER.of(fine=48))
    for k in range(5):
        column(h, l + .45 + k * (r - l - .9) / 4, b + 2.7, 2.5, .22, .08, sides=8)
    h.box((l + .2, 2.58, b + 2.45), (r - .2, 2.86, b + 2.95), paint.WAVES.of(fine=164), bottom=True)
    gabled(h, l + .2, r - .2, 1.4, 2.95, 4.05, z=b + 1.6, ends=(.1, .1), over=.35)
    for x, s in ((l + .2, -1), (r - .2, 1)):
        t = [(x, 2.9, b + .3), (x, 2.9, b + 2.9), (x, 3.95, b + 1.6)]
        h.face(t if s < 0 else [t[1], t[0], t[2]], [STONE.at(0, 0), STONE.at(.8, 0), STONE.at(.4, .4)], STONE.picture, STONE.tint)
    # Wares that wait under it, and a crane beside it
    for k in range(3):
        for j in range(3 - k):
            h.barrel(l + 1.2 + j * .78 + k * .39, b + 1.15, .36, .8, .08 + .8 * k)
    crate(h, -.9, b + 1.2, .95, .08, 6)
    crate(h, -.85, b + 1.2, .7, .79, -12)
    crate(h, .3, b + 1.15, .85, .08, -8, CLOTH.dyed(.8, .3, .12))
    for x, z in ((1.6, b + 1.1), (2.2, b + 1.2), (1.9, b + 1.65)):
        h.sack(x, z, .36, .7, .08)
    h.pile(3.35, b + 1.25, 1.5, .15, 3, 4, y=.08, paint=paint.BRIGHT)
    standard(h, l + .3, -4.1, .0, 3.4, 20)
    h.entry = [0, .1, -.6]
    return h


def landing():
    """A place at the shore where ships lay to: a store, a crane with its tread wheel, a pier."""
    h = House(54)
    l, r = -4.2, 4.2
    h.box((l, -.6, -7.4), (r, .1, -.4), paint.COBBLES, top=paint.FLAGS)
    # The store at the back
    x, z, w, d = -.9, -5.6, 2.6, 1.7
    f = z + d
    with h.at(0, .1, 0):
        walls(h, w, d, 3.5, x, z, holes=[h.gap(w - x, 1.7, 2.5)], band=paint.BLUE_BAND, low=0, peaks=(None, 5.3, None, 5.3))
        gabled(h, x - w, x + w, d, 3.5, 5.4, z=z)
        with h.on((x - w, f), (x + w, f)):
            h.door(w - x, 1.7, 2.5, paint.PLANK_GATE, step=False)
            for q in (.95, 4.55 + .1):
                h.panel(q - .36, 1.4, q + .36, 2.6, paint.BLUE_PANES, .03, fit=True)
                h.box((q - .46, 2.6, 0), (q + .46, 2.73, .12), STONE)
                h.box((q - .46, 1.27, 0), (q + .46, 1.4, .15), STONE)
        for a, c in (((x - w, z - d), (x - w, f)), ((x + w, f), (x + w, z - d))):
            with h.on(a, c):
                h.panel(d - .42, 3.5, d + .42, 4.34, paint.ROUND_PANE, .03, fit=True)
                lattice(h, .8, 1.4)
                lattice(h, 2.6, 1.4)
        with h.on((x + w, z - d), (x - w, z - d)):
            for q in (1.2, 2.6, 4.0):
                lattice(h, q, 1.5)
        for a in (x - w, x + w):
            h.box((a - .18, 0, f - .18), (a + .18, 3.45, f + .18), paint.PILASTER.of(fine=48))
    # The crane: a wheel in which one walks, a mast, a jib with its load
    with h.at(3.1, .1, -3.6):
        for s in (-1, 1):
            h.beam((s * .55, 0, -.9), (s * .55, 1.55, 0), .18, .18, WOOD)
            h.beam((s * .55, 0, .9), (s * .55, 1.55, 0), .18, .18, WOOD)
        with h.moving("work", "spin", (0, 1.4, 0), (1, 0, 0), 360, 9):
            for s in (-1, 1):
                h.wheel(s * .33, 1.4, 0, 1.25, turn=90, spokes=8)
            for k in range(16):
                a = 2 * math.pi * k / 16
                h.beam((-.36, 1.4 + math.cos(a) * 1.12, math.sin(a) * 1.12), (.36, 1.4 + math.cos(a) * 1.12, math.sin(a) * 1.12), .3, .05, paint.BOARDS, up=(0, math.cos(a), math.sin(a)))
            h.log((-.75, 1.4, 0), (.75, 1.4, 0), .13, paint.BEAM, sides=7)
        h.beam((0, 0, 1.5), (0, 4.4, 1.5), .28, .28, WOOD)
        h.beam((0, 3.2, 1.5), (0, 5.4, 4.0), .2, .24, WOOD)
        h.beam((0, 1.4, 1.62), (0, 3.95, 2.35), .14, .16, WOOD)
        h.string((0, 1.6, 0), (0, 4.4, 1.5), .06, paint.ROPE)
        h.string((0, 4.4, 1.5), (0, 5.4, 3.95), .06, paint.ROPE)
        h.string((0, 5.35, 3.95), (0, 2.7, 3.95), .06, paint.ROPE)
        with h.at(0, 0, 3.95):
            crate(h, 0, 0, .8, 1.6, 20)
            for s in (-1, 1):
                h.string((s * .38, 2.22, 0), (0, 2.75, 0), .05, paint.ROPE)
                h.string((0, 2.22, s * .38), (0, 2.75, 0), .05, paint.ROPE)
    # The pier: planks on piles, posts to tie ships to
    h.box((-1.15, .02, -.5), (1.15, .16, 2.7), paint.BOARDS, bottom=True)
    for z in (.1, 1.25, 2.4):
        for s in (-1, 1):
            h.log((s * 1.2, -.9, z), (s * 1.2, .75 if z != 1.25 else .4, z), .16, paint.BARK, sides=7)
    for s in (-1, 1):
        h.round_at((s * 1.2, .5, 2.4), [(.19, 0), (.21, .05), (.19, .1)], paint.ROPE.of(bottom=paint.ROPE.top + 8), 8)
    # A lantern's pole, wares, nets
    for x, c, size, turn in ((-3.4, -1.3, .85, 12), (-3.45, -2.25, .75, -8)):
        crate(h, x, c, size, .1, turn)
    crate(h, -3.4, -1.35, .62, .74, -14, CLOTH.dyed(.6, .62, .7))
    for x, c in ((-2.45, -1.15), (-2.4, -1.95)):
        h.barrel(x, c, .36, .85, .1)
    h.net((-4.1, 2.0, -3.2), (-4.1, 2.0, -5.4), (-4.15, .3, -5.4), (-4.15, .3, -3.2))
    for c in (-3.2, -5.4):
        h.beam((-4.1, 0, c), (-4.1, 2.15, c), .12, .12, WOOD)
    h.beam((-4.1, 2.05, -3.1), (-4.1, 2.05, -5.5), .1, .1, WOOD)
    amphora(h, 1.9, -1.1, .1, .85)
    amphora(h, 2.35, -.85, .1, .75, (.8, .62, .4))
    # An anchor leans on the wall
    with h.at(1.05, .1, -3.55, lean=-12):
        h.log((0, .1, 0), (0, 1.55, 0), .06, paint.IRON, paint.IRON, 6)
        h.beam((-.4, 1.35, 0), (.4, 1.35, 0), .08, .08, paint.BEAM)
        for s in (-1, 1):
            h.log((0, .1, 0), (s * .34, .22, 0), .06, paint.IRON, paint.IRON, 6)
            h.log((s * .34, .22, 0), (s * .52, .5, 0), .06, paint.IRON, paint.IRON, 6, .5)
    h.entry = [0, .1, -3.3]
    return h


# Bees, sunflowers and what is made of theirs

def beekeeper():
    """A small house among its hives and beds of flowers."""
    h = House(55)
    x, z, w, d = -.35, -3.0, 1.9, 1.6
    f = z + d
    walls(h, w, d, 2.9, x, z, holes=[h.gap(w - x, 1.15, 2.1)], peaks=(4.55, None, 4.55, None))
    gabled(h, z - d, f, w, 2.9, 4.6, x=x, along="z", ends=(.3, .75), over=.45, board=paint.BEAM)
    with h.on((x - w, f), (x + w, f)):
        h.door(w - x, 1.15, 2.1, paint.PLANK_DOOR)
        shutters(h, .85, 1.2, .8, .95, (YELLOW, RED, WHITE))
        h.panel(w - .36, 3.1, w + .36, 3.82, paint.ROUND_PANE, .03, fit=True)
    for a, c in (((x - w, z - d), (x - w, f)), ((x + w, f), (x + w, z - d))):
        with h.on(a, c):
            lattice(h, .9, 1.3)
            lattice(h, 2.3, 1.3)
    with h.on((x + w, z - d), (x - w, z - d)):
        lattice(h, 1.9, 1.3)
    # The sign: a golden hive
    h.beam((x + .35, 3.15, f), (x + .35 + .0, 3.15, f + .95), .08, .08, paint.BEAM)
    # Hives: two shelves in the right angle to each other, single ones in the grass
    hives(h, 3.35, -3.7, -38, 4, 2, 3.4)
    hives(h, -3.7, -3.1, 62, 3, 2, 2.7)
    for a, c, size in ((2.75, .3, 1.15), (3.75, -.35, 1.05), (4.35, -1.35, 1.1), (-3.25, .1, 1.1)):
        h.box((a - .42, .32, c - .42), (a + .42, .42, c + .42), paint.BOARDS, bottom=True)
        for s in (-1, 1):
            for t in (-1, 1):
                h.beam((a + s * .32, -.1, c + t * .32), (a + s * .32, .32, c + t * .32), .08, .08, paint.BEAM, closed=False)
        skep(h, a, .42, c, size, h.rnd(-20, 20))
    # Beds of flowers
    for a, c, wide, turn, t in ((-1.9, .55, 1.7, 0, (YELLOW, WHITE, RED)), (-1.9, 1.1, 1.7, 0, ((.6, .35, .75), YELLOW)), (1.9, 1.15, 1.6, -8, (WHITE, YELLOW)), (-3.7, 1.1, 1.3, 30, (RED, YELLOW)),
                                (3.2, 1.35, 1.2, -30, ((.6, .35, .75), WHITE))):
        flowers(h, a, .04, c, wide, t, turn, box=False)
        flowers(h, a, .04, c + .1, wide, t[::-1], turn + 180, box=False)
    # Honey: a table with pots, a barrel
    h.box((1.35, .68, -1.0), (2.25, .78, -.35), paint.BOARDS, bottom=True)
    for s in (1.45, 2.15):
        for t in (-.9, -.45):
            h.beam((s, -.1, t), (s, .7, t), .09, .09, paint.BEAM, closed=False)
    for k, (a, c) in enumerate(((1.55, -.8), (1.85, -.6), (2.1, -.82))):
        h.round_at((a, .78, c), [(.09, 0), (.13, .1), (.1, .24)], CLOTH.dyed(.8, .5, .34), 8)
        h.round_at((a, 1.0, c), [(.1, 0), (0, .02)], HONEY, 8)
    h.barrel(-1.75, -.85, .34, .8, open=HONEY)
    h.fence([(-4.6, 1.9), (-1.2, 2.0)], .8)
    h.fence([(1.2, 2.0), (4.3, 1.7)], .8)
    h.entry = [0, 0, -.9]
    return h


def meadery():
    """A house of stone with an open hall in which the kettle boils; barrels wherever there is room."""
    h = House(56)
    x, z, w, d = -.9, -3.6, 2.3, 2.1
    f = z + d
    for a, b, holes, peak in (((x - w, f), (x + w, f), [h.gap(w - x, 1.35, 2.4)], None), ((x + w, f), (x + w, z - d), [], 6.35), ((x + w, z - d), (x - w, z - d), [], None), ((x - w, z - d), (x - w, f), [], 6.35)):
        h.wall(a, b, 1.3, paint.COBBLES, -.3, holes)
        h.wall(a, b, 4.4, paint.PLASTER.dyed(1, .94, .8), 1.3, holes, peak)
    gabled(h, x - w, x + w, d, 4.4, 6.4, z=z)
    with h.on((x - w, f), (x + w, f)):
        arched(h, w - x, 1.35, 2.4)
        shutters(h, .95, 1.6, .85, 1.0, (YELLOW, RED))
        shutters(h, 1.0, 3.05, .7, .85)
        shutters(h, 3.2, 3.05, .7, .85)
        cornice_y = 2.72
        h.box((0, cornice_y, 0), (2 * w, cornice_y + .14, .12), STONE)
    with h.on((x - w, z - d), (x - w, f)):
        shutters(h, 1.3, 1.6, .8, 1.0)
        shutters(h, 2.9, 1.6, .8, 1.0)
        lattice(h, 2.1, 3.5)
    with h.on((x + w, z - d), (x - w, z - d)):
        for q in (1.0, 2.3, 3.6):
            lattice(h, q, 1.7)
    for a, c in ((x - w, f), (x + w, f), (x + w, z - d), (x - w, z - d)):
        h.box((a - .2, -.2, c - .2), (a + .2, 4.3, c + .2), paint.PALE.of(fine=90))
    # The sign: a horn of mead below a golden hive
    h.beam((-1.1, 3.0, f), (-1.1, 3.0, f + 1.15), .09, .09, paint.IRON)
    skep(h, -1.1, 2.2, f + .9, .9)
    # The hall to the right
    r = x + w
    top, low = 3.9, 2.9
    for a, c in ((4.6, -1.7), (4.6, -5.5), (4.6, -3.6)):
        h.box((a - .24, -.3, c - .24), (a + .24, .7, c + .24), paint.PALE.of(fine=90))
        h.beam((a, .7, c), (a, low, c), .22, .22, WOOD, closed=False)
    h.beam((4.6, low, -5.9), (4.6, low, -1.3), .22, .22, WOOD)
    long = math.hypot(3.7, top - low)
    h.flat([(0, 0), (5.0, 0), (5.0, long), (0, long)], paint.TILES, (5.1, low, -1.1), (0, 0, -1), (-3.7, top - low, 0), start=(0, 0))
    h.flat([(0, 0), (5.0, 0), (5.0, .16), (0, .16)], paint.TILES.of(top=492).dyed(.8, .75, .7), (5.1, low - .16, -1.1), (0, 0, -1), start=(0, 0))
    h.flat([(0, 0), (5.0, 0), (5.0, long), (0, long)], paint.DARK_ALONG, (5.1, low - .16, -6.1), (0, 0, 1), (-3.7, top - low, 0))
    for c in (-1.1, -6.1):
        h.beam((5.1, low - .06, c), (1.4, top - .06, c), .14, .22, WOOD)
    # In it: a great kettle of copper on its fire, somebody's ladle goes around in it
    copper = paint.RUST.dyed(1, .72, .55).of(fine=70)
    with h.at(3.05, 0, -3.3):
        h.round([(1.12, -.2), (1.08, .7), (.9, .74)], paint.STONES, 12, repeat=3)
        for turn in (0, 90):
            with h.at(turn=turn):
                h.panel(-.34, .05, .34, .58, paint.FIRE, 1.09, fit=True)
        h.round([(.7, .7), (.95, 1.0), (1.0, 1.5), (.92, 1.75), (1.0, 1.82), (.86, 1.8), (.8, 1.6)], copper, 14, repeat=3)
        h.disc(.86, 1.62, HONEY, 14)
        with h.moving("work", "spin", (0, 1.6, 0), (0, 1, 0), 360, 4):
            h.log((.3, 1.5, 0), (.75, 2.6, .1), .05, paint.BRIGHT, sides=5)
            h.log((.0, 1.63, 0), (.34, 1.63, 0), .05, paint.BRIGHT, sides=5)
        h.burst("smoke", (0, 1.9, 0))
    # A pipe leads to a cask
    h.log((3.9, 1.55, -4.2), (3.9, 1.35, -5.3), .07, paint.IRON, paint.IRON, 6)
    h.barrel(3.75, -5.4, .55, 1.25)
    h.barrel(2.6, -5.35, .5, 1.15)
    chimney(h, -2.2, 5.0, -4.5, 2.4, .85)
    # Barrels before the house, one with a tap; baskets with combs
    with h.at(-3.15, 0, .1, turn=8):
        for s in (-.62, .62):
            h.beam((s, .1, -.55), (s, .1, .55), .2, .24, paint.BEAM)
        h.barrel(0, 0, .56, 1.5, .7, lying=90)
    for a, c in ((-1.9, -.75), (2.2, -.5), (3.0, -.55)):
        h.barrel(a, c, .4, .95)
    h.barrel(2.6, -.52, .36, .85, .95)
    basket(h, 1.45, .35, HONEY, .38)
    basket(h, 3.75, .2, HONEY, .36)
    for k, a in enumerate((-4.2, -4.15)):
        skep(h, a, 0, -1.2 - k * .95, 1.15, 40)
    h.box((2.5, .4, .95), (3.9, .52, 1.4), paint.BOARDS, bottom=True)
    for s in (2.65, 3.75):
        h.box((s - .08, -.1, 1.02), (s + .08, .42, 1.34), paint.BEAM)
    for k, a in enumerate((2.8, 3.2, 3.55)):
        h.round_at((a, .52, 1.15 + .06 * k), [(.1, 0), (.12, .26)], paint.UP.of(fine=180), 8)
        h.round_at((a, .77, 1.15 + .06 * k), [(.12, 0), (.08, .05), (0, .07)], CLOTH, 8)
    h.entry = [0, 0, -1.0]
    return h


def sunflower_farm():
    """A farm with a barn, a cart and more sunflowers than room for them."""
    h = House(57)
    # The house
    x, z, w, d = -.5, -3.9, 2.1, 2.0
    f = z + d
    walls(h, w, d, 4.6, x, z, holes=[h.gap(w - x, 1.25, 2.2)], peaks=(6.4, None, 6.4, None))
    gabled(h, z - d, f, w, 4.6, 6.45, x=x, along="z", ends=(.3, .4), over=.45)
    with h.on((x - w, f), (x + w, f)):
        arched(h, w - x, 1.25, 2.2)
        shutters(h, .85, 1.35, .8, 1.0, (YELLOW, YELLOW, WHITE))
        shutters(h, .95, 3.1, .75, .95)
        shutters(h, 3.2, 3.1, .75, .95)
        h.panel(w - .4, 4.75, w + .4, 5.55, paint.ROUND_PANE, .03, fit=True)
    with h.on((x - w, z - d), (x - w, f)):
        for q in (1.0, 3.0):
            shutters(h, q, 1.35, .8, 1.0)
            lattice(h, q, 3.2)
    with h.on((x + w, z - d), (x - w, z - d)):
        for q in (1.1, 3.0):
            lattice(h, q, 1.5)
            lattice(h, q, 3.2)
    chimney(h, -1.7, 5.2, -5.0, 2.0, .75)
    # The barn of planks to the right, its gate wide open
    bx, bz, bw, bd = 3.3, -3.8, 1.7, 1.7
    l, r, g, b = bx - bw, bx + bw, bz + bd, bz - bd
    for a, c, holes, peak in (((l, g), (r, g), [h.gap(bw, 1.9, 2.1)], 4.3), ((r, g), (r, b), [], None), ((r, b), (l, b), [], 4.3)):
        h.wall(a, c, .5, paint.COBBLES, -.3, holes)
        h.wall(a, c, 2.8, paint.UP.dyed(.95, .85, .72), .5, holes, peak)
    gabled(h, b, g, bw, 2.8, 4.35, x=bx, along="z", ends=(.25, .55), over=.4, paint_=paint.TILES.dyed(.92, .86, .84), board=paint.BEAM)
    with h.on((l, g), (r, g)):
        h.hollow(bw - .95, 0, bw + .95, 2.1, 1.3, paint.DARK_UP)
        h.frame(bw - .95, 0, bw + .95, 2.1, sill=False)
        with h.at(bw, 0, -.55):
            for a, c, s in ((-.45, 0, 1), (.4, -.1, .9), (.0, -.4, 1.1)):
                h.round_at((a, 0, c), [(.42 * s, 0), (.46 * s, .4 * s), (.42 * s, .8 * s)], SKEP.of(fine=110), 10)
                h.round_at((a, .8 * s, c), [(.42 * s, 0), (0, .06)], CLOTH.dyed(.3, .24, .2), 10)
        h.box((bw - .5, 2.75, .02), (bw + .5, 3.6, .08), paint.PLANK_GATE.of(fine=110))
        h.beam((bw, 3.85, -.2), (bw, 3.85, 1.1), .13, .15, paint.BEAM)
        h.string((bw, 3.8, .95), (bw, 2.55, .95), .05, paint.ROPE)
    # Sunflowers along the wall, the fence and in a bed
    for a, c, high in ((-2.95, -1.2, 2.3), (-3.05, -2.3, 2.6), (-3.1, -3.4, 2.5), (-3.0, -4.6, 2.7), (-3.6, -1.8, 2.1), (-3.65, -2.9, 2.35), (-3.7, -4.0, 2.4), (-4.2, -1.2, 1.9), (-4.25, -2.4, 2.1), (-4.3, -3.5, 2.2), (-3.5, -.4, 1.8),
                       (-4.35, -.3, 1.7)):
        sunflower(h, a, c, high, h.rnd(-35, 20), size=h.rnd(.95, 1.25))
    h.box((-4.7, -.3, -4.6), (-2.75, .06, .1), CLOTH.dyed(.36, .25, .17))
    for a, c, high in ((1.25, -1.35, 2.0), (1.65, -1.5, 2.25)):
        sunflower(h, a, c, high, h.rnd(-15, 15), size=1.1)
    # A cart full of their heads
    with h.at(-1.95, 0, .95, turn=-68):
        h.box((-.7, .62, -1.1), (.7, .72, 1.1), paint.BOARDS, bottom=True)
        for s in (-1, 1):
            h.box((s * .7 - .04, .72, -1.1), (s * .7 + .04, 1.15, 1.1), paint.BOARDS)
            h.wheel(s * .86, .55, -.1, .55, turn=90 * s)
            h.beam((s * .45, .66, 1.0), (s * .35, .5, 2.4), .09, .09, paint.BEAM)
        h.box((-.7, .72, -1.14), (.7, 1.15, -1.06), paint.BOARDS)
        h.log((-.9, .55, -.1), (.9, .55, -.1), .07, paint.BEAM, sides=6)
        for k in range(9):
            with h.at(h.rnd(-.42, .42), 1.0 + .1 * (k % 3), -.9 + k * .22, turn=h.rnd(0, 360), lean=h.rnd(-25, 25)):
                h.round([(.36, 0), (.38, .04), (.22, .08)], CLOTH.dyed(1, .74, .1), 9, repeat=3, smooth=False)
                h.round([(.24, .08), (.18, .13), (0, .15)], paint.BARK.dyed(.55, .4, .3), 9, repeat=2)
    for a, c in ((1.7, .2), (2.35, .45), (2.0, .85)):
        h.sack(a, c, .38, .75)
    basket(h, 3.3, .1, CLOTH.dyed(.32, .27, .22), .42)
    basket(h, 4.2, -.35, CLOTH.dyed(1, .74, .1), .4)
    h.log((4.35, -.1, .3), (4.25, 1.9, .05), .045, paint.BRIGHT, sides=5)
    h.fence([(-4.8, .75), (-3.3, .75)], .85)
    h.entry = [0, 0, -1.4]
    return h


def oil_press():
    """A mill for the seeds, a press with its long beam and a stone, jars for what comes out."""
    h = House(58)
    x, z, w, d = -1.0, -3.7, 2.4, 2.0
    f = z + d
    walls(h, w, d, 3.6, x, z, holes=[h.gap(w - x, 1.3, 2.3)], band=paint.BAND, peaks=(None, 5.45, None, 5.45))
    gabled(h, x - w, x + w, d, 3.6, 5.5, z=z)
    with h.on((x - w, f), (x + w, f)):
        arched(h, w - x, 1.3, 2.3)
        for q in (.75, 1.85):
            lattice(h, q, 1.5, .55)
    with h.on((x - w, z - d), (x - w, f)):
        shutters(h, 2.0, 1.4, .9, 1.05)
        lattice(h, 2.0, 3.6, .5)
    with h.on((x + w, z - d), (x - w, z - d)):
        for q in (1.0, 2.4, 3.8):
            lattice(h, q, 1.5)
    chimney(h, -2.5, 4.2, -4.6, 2.1, .75)
    # The mill: a stone rolls in its trough around the post, an arm of wood turns it
    with h.at(3.35, 0, -.35):
        h.round([(1.42, -.2), (1.42, .52), (1.28, .56), (1.22, .3)], paint.PALE.of(fine=80), 14, repeat=4)
        h.ring(0, 1.25, .32, paint.GREY_ROCK.dyed(.8, .72, .6), 14)
        h.round([(.24, .3), (.2, 1.0), (.0, 1.05)], STONE, 8, repeat=2)
        with h.moving("work", "spin", (0, .3, 0), (0, 1, 0), 360, 7):
            h.log((0, .2, 0), (0, 1.75, 0), .1, paint.BEAM, sides=7)
            h.beam((-1.95, .95, 0), (.9, .95, 0), .13, .13, paint.BRIGHT)
            with h.at(.72, .92, 0, roll=-90):
                h.round([(.6, -.2), (.62, -.16), (.62, .16), (.6, .2)], paint.GREY_ROCK.of(fine=70), 14, repeat=5)
                h.disc(.6, .2, paint.GREY_MARBLE, 14)
                h.disc(.6, -.2, paint.GREY_MARBLE, 14, down=True)
    # The press: baskets under a beam that a stone pulls down
    with h.at(3.1, 0, -4.4):
        for s in (-1, 1):
            h.beam((s * .32, -.2, -1.75), (s * .32, 2.9, -1.75), .24, .24, WOOD)
            h.beam((s * .32, -.2, 1.9), (s * .32, 2.3, 1.9), .2, .2, WOOD)
        h.beam((-.55, 2.75, -1.75), (.55, 2.75, -1.75), .24, .26, WOOD)
        h.beam((-.55, 2.25, 1.9), (.55, 2.25, 1.9), .2, .2, WOOD)
        h.box((-.8, -.2, -1.2), (.8, .5, .3), paint.PALE.of(fine=80), top=paint.GREY_MARBLE)
        h.box((-.12, .3, .3), (.12, .42, .62), STONE)
        for k in range(4):
            h.round_at((0, .5 + k * .2, -.45), [(.5, 0), (.54, .1), (.5, .2)], SKEP, 11)
        h.round_at((0, 1.3, -.45), [(.5, 0), (.5, .12)], paint.BEAM, 11)
        h.round_at((0, 1.42, -.45), [(.5, 0), (0, .01)], paint.LOG_END, 11)
        h.box((-.16, 1.42, -.6), (.16, 1.62, -.3), paint.BEAM)
        h.log((0, 1.78, -1.95), (0, 1.62, 2.7), .17, paint.BARK, sides=8, thin=.75)
        h.string((0, 1.6, 2.5), (0, 1.0, 2.5), .07, paint.ROPE)
        h.box((-.36, .32, 2.2), (.36, 1.0, 2.8), paint.PALE.of(fine=110), bottom=True)
        # A tub for the oil
        h.round_at((0, -.1, .95), [(.42, 0), (.48, .42), (.4, .42), (.38, .34)], paint.PLANK_GATE.of(fine=130), 10)
        h.round_at((0, .23, .95), [(.4, 0), (0, .01)], CLOTH.dyed(.82, .66, .1), 10)
    # A roof over the press
    for a in (1.8, 4.5):
        for c in (-6.2, -3.0):
            h.beam((a, -.2, c), (a, 3.1, c), .2, .2, WOOD, closed=False)
    hipped(h, 1.55, 1.75, 3.1, 4.3, .5, 3.15, -4.6, over=.35)
    # Jars, sacks of seeds, a few flowers
    for a, c, size, t in ((-3.75, -.7, 1.15, (.86, .5, .34)), (-3.1, -.4, 1.05, (.8, .55, .4)), (-3.7, .15, 1.0, (.78, .46, .3)), (-2.5, -.85, 1.1, (.86, .5, .34)), (-2.45, .05, .85, (.82, .66, .3)), (-3.05, .55, .85, (.86, .5, .34))):
        amphora(h, a, c, size=size, tint=t)
    amphora(h, -1.85, .75, size=.85, lying=60)
    h.box((-4.25, -.2, -1.2), (-1.95, .04, 1.05), paint.FLAGS)
    for a, c in ((1.35, .5), (1.85, .95)):
        h.sack(a, c, .36, .72)
    basket(h, 1.5, 1.45, CLOTH.dyed(1, .74, .1), .36)
    sunflower(h, 1.35, -1.55, 2.2, -10, size=1.1)
    h.entry = [0, 0, -1.2]
    return h


HOUSES = {
    "sulfur-mine": sulphur_mine, "market": market, "stockyard": stockyard, "landing": landing,
    "beekeeper": beekeeper, "meadery": meadery, "sunflower-farm": sunflower_farm, "oil-press": oil_press,
}
