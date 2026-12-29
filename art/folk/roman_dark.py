# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Houses for the Dark Tribe of the fourth game, which is shown as Romans: the same stones and tiles, but black, grown over
and lit by fires. See `roman.py`."""
import math
import numpy as np
from kit import House, unit
import paint
from roman import STONE, arched, chimney, column, cornice, gabled, hipped, lattice, walls
from roman_town import BLACK_RIDGE, CLOTH, WOOD, basket, crate
from roman_country import cart, leanto, mound

DARK_STONE = STONE.dyed(.27, .25, .3)
BLACK_MARBLE = paint.GREY_MARBLE.dyed(.34, .31, .41)
DARK_STONES = paint.STONES.dyed(.52, .49, .6)
EMBER = (.52, .07, .05)
MANA = paint.WHITE_MARBLE.dyed(.4, .22, .8)


# Small things

def mushroom(h, x, z, high=1.4, cap=.7, tint=(.62, .28, .72), y=0.0, lean=0.0, turn=0.0, dots=True):
    """A stem, a cap with pale dots and its folds below."""
    stem, top = CLOTH.dyed(.78, .7, .58), CLOTH.dyed(*(.55 * c * c + .1 * c for c in tint))
    with h.at(x, y, z, turn=turn, lean=lean):
        w = cap * .24
        if not dots:
            # A small one, of which there are many
            h.round([(w * 1.4, -.05), (w, high)], stem, 5, repeat=1)
            h.round([(w, high), (cap, high)][::-1], CLOTH.dyed(.6, .5, .5), 7, repeat=1)
            h.round([(cap, high), (cap * .7, high + cap * .5), (0, high + cap * .74)], top, 7, repeat=1)
            return
        h.round([(w * 1.5, -.08), (w * 1.1, high * .2), (w * .85, high * .75), (w, high)], stem, 8, repeat=2)
        h.round([(w * 1.6, high * .74), (w, high * .82)], stem.dyed(.95, .92, .9), 8, repeat=2)
        h.round([(w, high), (cap * .96, high * .97)][::-1], CLOTH.dyed(.6, .5, .5), 12, repeat=3)
        h.round([(cap * .96, high * .97), (cap, high + cap * .1), (cap * .84, high + cap * .42), (cap * .45, high + cap * .66), (0, high + cap * .74)], top, 12, repeat=3)
        if dots:
            for k in range(9):
                a, q = k * 2.4, (.84, .62, .3)[k % 3]
                up = {.84: .42, .62: .56, .3: .7}[q]
                h.ball(math.sin(a) * cap * q * .97, high + cap * up, math.cos(a) * cap * q * .97, cap * (.1 if k % 2 else .07), CLOTH.dyed(.95, .9, .8), 5, 2, .6)


def brazier(h, x, z, y=0.0, size=1.0):
    """A bowl of iron on three legs, burning."""
    with h.at(x, y, z, size=size):
        for k in range(3):
            a = 2 * math.pi * k / 3
            h.beam((math.sin(a) * .34, -.05, math.cos(a) * .34), (math.sin(a) * .22, 1.0, math.cos(a) * .22), .07, .07, paint.IRON)
        h.round([(.14, .82), (.36, 1.0), (.4, 1.16), (.32, 1.12)], paint.IRON.dyed(.6, .55, .55), 9, repeat=3)
        h.disc(.34, 1.12, paint.FIRE.of(bottom=110), 8)
        h.burst("fire", (0, 1.2, 0))


def banner(h, x, y, long=2.2, wide=.8, tint=EMBER, z=.08):
    """It hangs on the wall one works on, its end cut to a point."""
    c = CLOTH.dyed(*tint)
    h.beam((x - wide / 2 - .1, y, z + .02), (x + wide / 2 + .1, y, z + .02), .08, .08, paint.IRON)
    p = [(x - wide / 2, y - long, z), (x, y - long - wide * .45, z), (x + wide / 2, y - long, z), (x + wide / 2, y, z), (x - wide / 2, y, z)]
    h.face(p, [c.at(0, .1), c.at(.3, 0), c.at(.6, .1), c.at(.6, 1), c.at(0, 1)], c.picture, c.tint)
    # A black sun on it
    d = CLOTH.dyed(.12, .1, .13)
    m = np.array([x, y - long * .5, z + .015])
    n, r = 16, wide * .34
    ring = [m + (math.cos(2 * math.pi * k / n) * r * (1 if k % 2 else .58), math.sin(2 * math.pi * k / n) * r * (1 if k % 2 else .58), 0) for k in range(n)]
    for a, b in zip(ring, ring[1:] + ring[:1]):
        h.face([m, a, b], [d.at(.5, .5), d.at(.6, .5), d.at(.6, .6)], d.picture, d.tint)


def spike(h, x, y, z, high=1.2, r=.16, metal=paint.IRON.dyed(.5, .48, .52)):
    h.round_at((x, y, z), [(r, 0), (r * 1.3, r), (r * .7, r * 2), (0, high)], metal, 6)


# The houses

def mushroom_farm():
    """A vault of rock and brick in which it is always dark, beds before it and mushrooms as high as a man."""
    h = House(61)
    rock = paint.GREEN_ROCK.dyed(.85, .85, .8)
    mound(h, -.2, -4.2, 4.1, 3.7, rock, 1.5, 2.6)
    # A front of brick with a round gate
    f = -.75
    with h.on((-2.3, f), (2.3, f)):
        h.flat([(0, -.3), (4.6, -.3), (4.6, 2.5), (3.6, 3.3), (2.3, 3.6), (1.0, 3.3), (0, 2.5)], DARK_STONES, holes=[h.gap(2.3, 1.7, 2.5)], start=(0, 0))
        with h.dyed(.6, .5, .46):
            arched(h, 2.3, 1.7, 2.5, stone=DARK_STONE.dyed(1.5, 1.6, 1.7))
        for s in (-1, 1):
            h.round_hole(2.3 + s * 1.55, 1.7, .26, paint.BEAM)
    line = [(-2.3, 2.5), (-1.3, 3.3), (0, 3.6), (1.3, 3.3), (2.3, 2.5)]
    for a, b in zip(line, line[1:]):
        h.beam((a[0], a[1] + .06, f - .25), (b[0], b[1] + .06, f - .25), .62, .22, DARK_STONE, DARK_STONE, up=(0, 1, 0))
    for s in (-1, 1):
        h.box((s * 2.3 - .3, -.3, f - .6), (s * 2.3 + .3, 2.6, f + .16), DARK_STONE)
        spike(h, s * 2.3, 2.6, f - .2, .9)
    # Holes for air with small roofs on the hill
    for x, y, z in ((-1.7, 3.0, -4.6), (1.5, 3.05, -4.4)):
        h.round_at((x, y - .5, z), [(.42, 0), (.38, 1.1)], DARK_STONES, 9)
        with h.at(x, y + .6, z):
            h.disc(.37, 0, paint.HOLLOW.dyed(.3, .3, .3), 9)
            for a in (45, 135, 225, 315):
                with h.at(turn=a):
                    h.beam((0, -.1, .33), (0, .42, .33), .07, .07, paint.BEAM, closed=False)
            h.round([(.62, .38), (0, .82)], paint.SHAKES.dyed(.7, .65, .7), 8, repeat=2)
            h.round([(0, .7), (.6, .36)], paint.DARK_ALONG, 8, repeat=2)
    # Mushrooms on the hill and around it
    many = [(-3.7, -1.7, 2.3, 1.05, (.6, .27, .7), 0), (-4.4, -3.0, 1.5, .75, (.7, .3, .6), 0), (3.7, -1.6, 1.9, .95, (.52, .26, .72), 0), (4.2, -2.8, 2.7, 1.2, (.62, .28, .72), 0), (3.1, -.75, 1.0, .55, (.72, .32, .58), 0),
            (.3, -4.4, 1.5, .85, (.55, .27, .72), 3.35), (-2.7, -5.6, 1.3, .7, (.66, .3, .66), 2.0), (2.6, -5.9, 1.2, .65, (.6, .27, .7), 2.0), (-3.0, -.5, .8, .42, (.72, .32, .58), 0)]
    for k, (x, z, high, cap, tint, y) in enumerate(many):
        mushroom(h, x, z, high, cap, tint, y, h.rnd(-5, 7), k * 70)
    # Beds with small ones, in boxes of planks
    for x, z, turn in ((-2.75, 1.0, 8), (2.75, .9, -6)):
        with h.at(x, 0, z, turn=turn):
            h.box((-1.15, -.2, -.6), (1.15, .3, .6), paint.BOARDS.dyed(.75, .7, .72), top=CLOTH.dyed(.2, .15, .14))
            for k in range(10):
                mushroom(h, -.92 + .46 * (k % 5) + h.rnd(-.06, .06), -.27 + .54 * (k // 5) + h.rnd(-.06, .06), h.rnd(.24, .42), h.rnd(.15, .23), ((.6, .27, .7), (.86, .78, .66), (.72, .32, .5))[k % 3], .28, turn=k * 50, dots=False)
    brazier(h, -1.25, .55)
    basket(h, 1.35, .5, CLOTH.dyed(.62, .3, .7), .38)
    basket(h, 1.2, 1.35, CLOTH.dyed(.86, .78, .66), .34)
    h.log((1.65, -.1, -.2), (1.95, 1.9, -.5), .045, paint.BRIGHT, sides=5)
    h.entry = [0, 0, -.3]
    return h


def dark_temple():
    """Steps of black stone, four towers and a hall that is open to the sky, where the fire never goes out."""
    h = House(62)
    z = -4.9
    # Three steps, each smaller than the one below
    sizes = ((4.7, 0.0, 1.0), (4.0, 1.0, 1.95), (3.3, 1.95, 2.8))
    for k, (w, low, high) in enumerate(sizes):
        slope = .22
        a, b = w, w - slope
        for turn in (0, 90, 180, 270):
            with h.at(0, 0, z, turn=turn):
                y0 = low - (.3 if k == 0 else 0)
                h.flat([(-a, 0), (a, 0), (b, math.hypot(high - y0, slope)), (-b, math.hypot(high - y0, slope))], DARK_STONES, (0, y0, a), (1, 0, 0), (0, high - y0, -slope), start=(0, 0))
        h.box((-b - .12, high - .16, z - b - .12), (b + .12, high + .04, z + b + .12), DARK_STONE, top=BLACK_MARBLE if k == 2 else paint.FLAGS.dyed(.5, .48, .55))
    # The great stair to the front
    n = 11
    for k in range(n):
        y = 2.84 * (n - k) / n
        front = z + 3.05 + (k + 1) * .36
        h.box((-1.25, -.3, front - .4), (1.25, y, front), DARK_STONE, top=BLACK_MARBLE)
    for s in (-1, 1):
        line = [(z + 3.0, 3.1), (z + 3.05 + n * .36, .35)]
        p = [(-.3, z + 3.0), (-.3, line[1][0] + .25), (.35, line[1][0] + .25), (3.1, z + 3.0)]
        for q, o in ((s * 1.25, -s), (s * 1.62, s)):
            points = [(q, y, c) for y, c in p]
            uv = [DARK_STONES.at((c - p[0][1]) / 4.6, (y + .3) / DARK_STONES.high) for y, c in p]
            n0 = np.cross(np.subtract(points[1], points[0]), np.subtract(points[2], points[0]))[0]
            h.face(points if n0 * o > 0 else points[::-1], uv if n0 * o > 0 else uv[::-1], DARK_STONES.picture, DARK_STONES.tint)
        a, b = np.array([s * 1.435, 3.12, z + 3.0]), np.array([s * 1.435, .37, line[1][0] + .25])
        h.beam(a, b, .46, .1, DARK_STONE, DARK_STONE)
        h.box((s * 1.435 - .32, -.3, line[1][0] + .1), (s * 1.435 + .32, .9, line[1][0] + .74), BLACK_MARBLE, ends=BLACK_MARBLE)
        with h.at(s * 1.435, .9, line[1][0] + .42):
            h.round([(.2, 0), (.12, .12), (.12, .3), (.36, .5), (.4, .62), (.32, .58)], paint.IRON.dyed(.6, .55, .55), 9, repeat=3)
            h.disc(.34, .58, paint.FIRE.of(bottom=110), 8)
            h.burst("fire", (0, .66, 0))
    # The hall on top
    y = 2.84
    with h.at(0, y, z):
        w, high = 2.35, 3.0
        walls(h, w, w, high, 0, 0, holes=[h.gap(w, 1.4, 2.4)], paint_=paint.PLASTER.dyed(.3, .27, .34), band=paint.BAND.dyed(.6, .35, .38), low=0)
        with h.on((-w, w), (w, w)), h.dyed(.55, .42, .4):
            arched(h, w, 1.4, 2.4, stone=DARK_STONE, step=False)
        for a, b in (((-w, -w), (-w, w)), ((w, w), (w, -w)), ((w, -w), (-w, -w))):
            with h.on(a, b):
                banner(h, w, 2.65, 1.5, .9)
                for q in (.85, 2 * w - .85):
                    lattice(h, q, 1.1, .5, stone=DARK_STONE)
        cornice(h, w, w, high, 0, 0, .24, .2, DARK_STONE)
        h.box((-w - .2, high + .2, -w - .2), (w + .2, high + .26, w + .2), BLACK_MARBLE)
        for s in (-1, 1):
            h.crenels((-w - .15, w + .15) if s > 0 else (w + .15, -w - .15), (w + .15, w + .15) if s > 0 else (-w - .15, -w - .15), high + .24, .45, .35, .8, DARK_STONES)
            h.crenels((w + .15, w + .15) if s > 0 else (-w - .15, -w - .15), (w + .15, -w - .15) if s > 0 else (-w - .15, w + .15), high + .24, .45, .35, .8, DARK_STONES)
        # The porch: a beam on black columns
        for x in (-1.75, -1.15, 1.15, 1.75):
            with h.dyed(.36, .32, .4):
                column(h, x, w + .46, high - .32, .21, 0, sides=8)
        h.box((-2.15, high - .32, w - .05), (2.15, high - .04, w + .84), DARK_STONE, ends=DARK_STONE, top=BLACK_MARBLE, bottom=True)
        h.panel(-2.0, high - .3, 2.0, high - .06, paint.WAVES.dyed(.55, .5, .6), w + .855)
        # The great bowl with its fire
        h.round([(1.3, high + .24), (1.1, high + .6), (.75, high + .8), (.7, high + 1.2), (1.2, high + 1.6), (1.35, high + 1.95), (1.15, high + 1.85)], BLACK_MARBLE, 12, repeat=4)
        h.disc(1.2, high + 1.84, paint.FIRE.of(bottom=110), 12)
        h.burst("fire", (0, high + 1.95, 0))
        h.burst("fire", (.4, high + 1.95, .2))
        h.burst("smoke", (0, high + 2.8, 0))
    # Towers at the corners of the second step, pointed as teeth
    for sx in (-1, 1):
        for sz in (-1, 1):
            with h.at(sx * 3.35, 1.0, z + sz * 3.35):
                h.round([(.62, -.05), (.55, 2.6), (.68, 2.8), (.68, 3.1)], DARK_STONES, 9, repeat=3)
                h.round([(.86, 3.0), (.45, 4.1), (0, 5.6)], paint.BLACK_TILES, 9, repeat=3)
                h.round([(0, 3.7), (.84, 2.98)], paint.DARK_ALONG.dyed(.5, .5, .5), 9, repeat=3)
                spike(h, 0, 5.4, 0, .9, .1)
                with h.at(z=.6 if sz > 0 else -.6, turn=0 if sz > 0 else 180):
                    h.panel(-.16, 1.5, .16, 2.1, paint.FIRE, .02, fit=True)
    # Horned guards before the lowest step
    for s in (-1, 1):
        h.box((s * 3.1 - .5, -.3, z + 5.0), (s * 3.1 + .5, .55, z + 6.0), BLACK_MARBLE, ends=BLACK_MARBLE)
        h.warrior(s * 3.1, .75, z + 5.5, .82, -s * 12, (.42, .38, .46))
    h.entry = [0, 0, z + 7.6]
    return h


def manakopter_hall():
    """A hall for machines that fly: one stands on its roof of planks and its wings go round."""
    h = House(63)
    x, z, w, d = -.6, -4.7, 3.3, 2.6
    l, r, f, b = x - w, x + w, z + d, z - d
    walls(h, w, d, 3.9, x, z, holes=[h.gap(-l, 2.4, 2.9)], paint_=DARK_STONES, band=None)
    with h.on((l, f), (r, f)):
        h.hollow(-l - 1.2, 0, -l + 1.2, 2.9, 1.5, floor=paint.BOARDS)
        for s in (-1, 1):
            h.box((-l + s * 1.4 - .22, -.2, 0), (-l + s * 1.4 + .22, 3.0, .24), DARK_STONE)
            with h.at(-l + s * 1.25, 0, .16, turn=s * 58):
                a, c = (0, 1.15) if s > 0 else (-1.15, 0)
                h.box((a, .02, -.05), (c, 2.8, .05), paint.PLANK_GATE.of(fine=56).dyed(.7, .62, .66))
                for y in (.5, 2.2):
                    h.box((a, y, .05), (c, y + .16, .09), paint.IRON)
        h.box((-l - 1.75, 3.0, 0), (-l + 1.75, 3.36, .3), DARK_STONE)
        for q in (.85, 5.75):
            banner(h, q, 3.5, 1.7, .85)
    for a, c, long in (((l, b), (l, f), 2 * d), ((r, f), (r, b), 2 * d), ((r, b), (l, b), 2 * w)):
        with h.on(a, c):
            for q in (long * .22, long * .5, long * .78):
                lattice(h, q, 1.8, .55, stone=DARK_STONE)
    for a, c in ((l, f), (r, f), (r, b), (l, b)):
        h.box((a - .32, -.3, c - .32), (a + .32, 4.3, c + .32), DARK_STONE)
        spike(h, a, 4.3, c, 1.1, .17)
    cornice(h, w, d, 3.8, x, z, .22, .2, DARK_STONE)
    # A flat roof of planks on which it stands, railings around it
    h.box((l - .1, 4.0, b - .1), (r + .1, 4.1, f + .1), DARK_STONE, top=paint.BOARDS.dyed(.75, .68, .7))
    corners = [(l, f), (r, f), (r, b), (l, b)]
    for p, q in zip(corners, corners[1:] + corners[:1]):
        h.beam((p[0], 4.75, p[1]), (q[0], 4.75, q[1]), .1, .1, paint.IRON)
        for k in range(1, 5):
            t = k / 5
            h.beam((p[0] + (q[0] - p[0]) * t, 4.1, p[1] + (q[1] - p[1]) * t), (p[0] + (q[0] - p[0]) * t, 4.75, p[1] + (q[1] - p[1]) * t), .07, .07, paint.IRON, closed=False)
    with h.at(x, 4.1, z, turn=-24):
        flyer(h, True)
    # The furnace at the side: a kettle, a pipe that leads up
    with h.at(3.75, 0, -4.7):
        h.round([(.95, -.2), (.95, 1.0), (.8, 1.1)], DARK_STONES, 12, repeat=3)
        h.round([(.8, 1.05), (.86, 1.6), (.8, 2.3), (.45, 2.75), (.2, 2.85)], paint.RUST.dyed(.8, .6, .6), 12, repeat=3)
        for y in (1.35, 2.1):
            h.round([(.88, y - .07), (.9, y), (.88, y + .07)], paint.IRON, 12, repeat=4)
        h.panel(-.36, .1, .36, .7, paint.FIRE, .96, fit=True)
        h.burst("fire", (0, .5, 1.05))
        h.round([(.2, 2.8), (.2, 5.1), (.3, 5.15), (.3, 5.35)], paint.IRON.dyed(.6, .55, .55), 8, repeat=2)
        h.burst("smoke", (0, 5.5, 0))
        h.log((-.7, 2.0, 0), (-1.25, 2.0, 0), .13, paint.IRON, paint.IRON, 7)
    # Before it: a half built one, wings, crystals of mana, a cart of coal
    with h.at(-3.3, .32, -.05, turn=28):
        flyer(h, False)
    for x1, z1, size in ((2.55, -.85, 1.0), (3.05, -.45, .8), (2.85, -1.3, .7)):
        with h.at(x1, 0, z1, turn=h.rnd(0, 90), lean=h.rnd(-14, 14)):
            h.round([(.17 * size, -.1), (.2 * size, .7 * size), (0, 1.2 * size)], MANA, 6, repeat=1, smooth=False)
    cart(h, 2.9, .95, -62, paint.LUMPS)
    crate(h, 1.65, -1.2, .75, turn=14)
    h.barrel(4.35, -1.9, .4, .95)
    h.entry = [0, 0, -1.6]
    return h


def flyer(h, whole=True):
    """The machine: a boat of planks with a mast, on it wings that go round."""
    ribs = [(-1.25, .16, .5), (-.8, .5, .18), (0, .62, .1), (.8, .5, .18), (1.25, .16, .5)]
    hull = paint.CAMP_WOOD.dyed(.75, .6, .55)
    grid = []
    for z, w, low in ribs:
        grid.append([(-w, .95, z), (-w * .85, (.95 + low) / 2 - .05, z), (0, low, z), (w * .85, (.95 + low) / 2 - .05, z), (w, .95, z)])
    p = np.array(grid)
    h.grid(p, hull)
    h.grid(p, hull.dyed(.6, .55, .5), flip=True)
    for i in range(len(ribs) - 1):
        for s in (0, 4):
            h.beam(p[i, s], p[i + 1, s], .1, .1, paint.BEAM)
    for s in (-1, 1):
        h.beam((s * .55, -.02, -.8), (s * .55, -.02, .8), .1, .1, paint.BEAM)
        for c in (-.5, .5):
            h.beam((s * .55, 0, c), (s * .4, .5, c), .07, .07, paint.IRON)
    if not whole:
        h.log((0, .2, 0), (0, 1.5, 0), .08, paint.BEAM, sides=6)
        return
    h.box((-.5, .6, -.6), (.5, .66, .6), paint.BOARDS)
    h.ball(0, .9, -.55, .27, MANA, 8, 4)
    h.log((0, .2, 0), (0, 2.3, 0), .08, paint.BEAM, sides=6)
    for s in (-1, 1):
        h.string((s * .5, .95, .5), (0, 2.1, 0), .05, paint.ROPE)
        h.string((s * .5, .95, -.5), (0, 2.1, 0), .05, paint.ROPE)
    # Its rudder
    c = CLOTH.dyed(*EMBER)
    for flip in (False, True):
        q = [(0, .7, -1.2), (0, .75, -2.0), (0, 1.75, -2.15), (0, 1.4, -1.25)]
        uv = [c.at(0, 0), c.at(.4, 0), c.at(.4, .5), c.at(0, .5)]
        h.face(q[::-1] if flip else q, uv[::-1] if flip else uv, c.picture, c.tint)
    with h.moving("work", "spin", (0, 2.3, 0), (0, 1, 0), 360, 1.6):
        h.round([(.16, 2.2), (.18, 2.35), (0, 2.5)], paint.IRON, 7, repeat=1)
        for k in range(4):
            with h.at(turn=90 * k):
                h.beam((0, 2.33, 0), (0, 2.33, 2.1), .07, .07, paint.BEAM)
                sail = CLOTH.dyed(.85, .78, .7) if k % 2 else c
                p = [(-.04, 2.36, .35), (.42, 2.2, .5), (.46, 2.2, 2.0), (-.04, 2.36, 2.1)]
                uv = [sail.at(0, 0), sail.at(.3, 0), sail.at(.3, .8), sail.at(0, .8)]
                h.face(p[::-1], uv[::-1], sail.picture, sail.tint)
                h.face(p, uv, sail.picture, tuple(.7 * v for v in sail.tint))


HOUSES = {"mushroom-farm": mushroom_farm, "dark-temple": dark_temple, "manakopter-hall": manakopter_hall}
