# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Still more houses for the Africans of The Settlers II - 10th Anniversary: what the peoples of the other games that are
shown as Africans dig, grow, keep and trade. See `african.py`."""
import math
import numpy as np
from kit import House
import paint
from african import CLAY, WOOD, basket, drum, jar, mask, on, porch, sheet, shield, shutter, skin, skull, thatch, tub
from african_town import SAND, SULPHUR, canopy, granary, mud_wall, palisade
from roman_country import cart, heap, mound, rails

AGAVE = paint.PLASTER.dyed(.36, .56, .42)
HEART = paint.WICKER.of(fine=110).dyed(1.0, .95, .62)
FISH = paint.FISH


# Small things

def agave(h, x, z, size=1.0, y=0.0, blades=15, turn=None):
    """A rosette of stiff pointed leaves."""
    with h.at(x, y, z, turn=h.rnd(0, 360) if turn is None else turn, size=size):
        for k in range(blades):
            t = k / (blades - 1)
            # The outer ones lie lower, the inner ones stand
            tilt = math.radians(14 + 66 * t ** .8 + h.rnd(-5, 5))
            long = 1.0 - .3 * t
            with h.at(turn=k * 137.5 + h.rnd(-8, 8)):
                line = [(.05, .02, .1), (.05 + .42 * long * math.cos(tilt), .02 + .42 * long * math.sin(tilt), .115)]
                bow = tilt + .22
                line.append((line[1][0] + .3 * long * math.cos(bow), line[1][1] + .3 * long * math.sin(bow), .075))
                line.append((line[2][0] + .3 * long * math.cos(bow + .1), line[2][1] + .3 * long * math.sin(bow + .1), 0))
                shade = .82 + .3 * t
                tint = tuple(shade * c for c in AGAVE.tint)
                for (z0, y0, w0), (z1, y1, w1) in zip(line, line[1:]):
                    for s in (-1, 1):
                        # Each leaf is a channel: its middle lies lower than its edges
                        p = [(0, y0 - .035, z0 + .02), (s * w0, y0 + .02, z0), (s * w1, y1 + .02, z1), (0, y1 - (.03 if w1 else -.02), z1 + .015)]
                        uv = [AGAVE.at(*c) for c in ((0, 0), (.25, 0), (.25, .3), (0, .3))]
                        if not w1:
                            p, uv = p[:3], uv[:3]
                        n = (-s * .45, math.cos(tilt), -math.sin(tilt))
                        h.face(p, uv, AGAVE.picture, tint, [n] * len(p), solid=False)


def heart(h, x, y, z, r=.34):
    """What is left of an agave when its leaves are cut off, as a great pineapple."""
    with h.at(x, y + r * .8, z, turn=h.rnd(0, 360), lean=h.rnd(-35, 35)):
        a = np.linspace(-math.pi / 2, math.pi / 2, 6)
        h.round([(max(math.cos(k) * r, 0), math.sin(k) * r * 1.12) for k in a], HEART, 9, repeat=3)
        h.round([(r * .3, r * 1.0), (r * .42, r * 1.3), (0, r * 1.2)], AGAVE, 6, repeat=1)


def stall(h, x, z, turn, cloth, wares, wide=2.1):
    """A counter of wickerwork below a cloth on four sticks; `wares`: puts things on it."""
    with h.at(x, .1, z, turn=turn):
        for s in (-1, 1):
            h.log((s * wide / 2, -.1, .5), (s * wide / 2, 2.12, .62), .075, WOOD, sides=6)
            h.log((s * wide / 2, -.1, -.85), (s * wide / 2, 2.72, -.9), .075, WOOD, sides=6)
        h.log((-wide / 2 - .2, 2.1, .62), (wide / 2 + .2, 2.1, .62), .05, WOOD, sides=5)
        h.log((-wide / 2 - .2, 2.7, -.9), (wide / 2 + .2, 2.7, -.9), .05, WOOD, sides=5)
        e = wide / 2 + .22
        sheet(h, ((-e, 1.98, .95), (e, 1.98, .95), (e, 2.78, -1.0), (-e, 2.78, -1.0)), cloth, rows=3, sag=.13)
        h.box((-wide / 2 + .1, 0, -.12), (wide / 2 - .1, .78, .42), paint.WICKER.of(fine=70), top=paint.OLD_BOARDS)
        h.box((-wide / 2 + .02, .78, -.2), (wide / 2 - .02, .86, .5), paint.OLD_BOARDS)
        with h.at(0, .86, .14):
            wares()


def canoe(h, x, y, z, long=4.2, turn=0.0, roll=0.0, wide=.42):
    """Hollowed out of one trunk."""
    with h.at(x, y, z, turn=turn, roll=roll):
        def shell(k, deep):
            rows = []
            for t in np.linspace(-1, 1, 9):
                w = wide * k * max(1 - t * t, 0) ** .55 + .02
                keel, rim, m = deep + .26 * t ** 2, .5 + .36 * t ** 4, t * long / 2 * (k if k < 1 else 1)
                rows.append([(w * a, keel + (rim - keel) * b, m) for a, b in ((-1, 1), (-.86, .45), (0, 0), (.86, .45), (1, 1))])
            return rows
        bark = WOOD.of(fine=60)
        h.grid(shell(1.0, 0.0), bark.dyed(1.1, .95, .85))
        h.grid([row[::-1] for row in shell(.86, .09)], bark.dyed(.7, .58, .5))
        for t in (-.35, .3):
            h.box((-wide * .9, .4, t * long / 2 - .1), (wide * .9, .46, t * long / 2 + .1), paint.OLD_BOARDS, bottom=True)


# Dug, kept and traded

def sulphur_mine():
    """A hill of yellow rock, its way in below a roof of straw; the shaft has a little roof of its own."""
    h = House(71)
    rock = paint.GREEN_ROCK.dyed(1.0, .86, .5)
    mound(h, 0, -3.9, 3.9, 3.4, rock, 1.3, 2.3)
    # The way in
    with h.at(0, 0, -.9):
        h.hollow(-.95, 0, .95, 2.36, 1.7, paint.DARK_UP.dyed(.5, .42, .36))
        for c in (.05, -.85):
            for s in (-1, 1):
                h.log((s * 1.0, -.2, c), (s * .86, 2.35, c), .15, WOOD, sides=7)
            h.log((-1.3, 2.36, c), (1.3, 2.4, c), .16, WOOD, paint.RINGS, 7)
    # Mud on both sides of it, and the roof that keeps the rain off
    for s in (-1, 1):
        h.round_at((s * 1.4, 0, -.75), [(.55, -.3), (.42, 1.5), (.3, 2.1), (0, 2.3)], paint.MUD, 9)
        for c, y in ((.95, 2.5), (-.85, 2.6)):
            h.log((s * 1.35, -.3, c), (s * 1.3, y + .35, c), .13, WOOD, sides=7)
    with h.at(0, 0, .0):
        with h.at(lean=5):
            thatch(h, 2.35, 2.75, 5.0, 2.2, skirts=2, sides=9, bend=1.2, tip=.12, knob=False)
        h.round([(.35, 4.4), (1.3, 3.5), (2.2, 2.85)], paint.STRAW_WALL.dyed(.42, .38, .34), 18, repeat=4)
    h.log((-1.45, 2.62, 1.0), (1.45, 2.66, 1.0), .11, WOOD, sides=7)
    skull(h, 0, 2.05, 1.75, .85)
    for s in (-1, 1):
        h.string((s * .22, 2.7, 1.74), (s * .22, 2.95, 1.6), .05, paint.ROPE)
    rails(h, -2.3, 2.3)
    cart(h, 0, 1.5, 4, SULPHUR)
    # The shaft: four posts, a drum with a rope that turns, a roof of straw
    with h.at(.7, 2.85, -4.7):
        h.round([(1.05, -.4), (.95, .25), (.75, .25), (.7, -.2)], paint.STONES, 12, repeat=6)
        h.disc(.76, .02, paint.HOLLOW.dyed(.3, .25, .25), 12)
        for a in (-1, 1):
            for c in (-1, 1):
                h.log((a * .85, -.4, c * .85), (a * .78, 2.35, c * .78), .09, WOOD, sides=6)
        thatch(h, 1.6, 2.1, 3.95, 1.4, skirts=2, sides=8, bend=1.2, tip=.14, knob=False)
        with h.moving("work", "spin", (0, 1.25, 0), (1, 0, 0), 360, 3.5):
            h.log((-1.15, 1.25, 0), (1.15, 1.25, 0), .07, WOOD, sides=6)
            h.log((-.35, 1.25, 0), (.35, 1.25, 0), .17, paint.ROPE.of(fine=60), sides=9)
            h.log((1.1, 1.25, 0), (1.1, 1.75, 0), .05, WOOD, sides=5)
        h.string((0, 1.25, .16), (0, .1, .16), .06, paint.ROPE)
    # What came out
    for x, z, size in ((-2.9, -.75, .55), (-3.45, -1.8, .45), (3.0, -1.0, .6), (3.6, -2.2, .42), (2.35, -.15, .33)):
        h.stone(x, size * .5, z, size, SULPHUR, 1.0, seed=round(x * 10) % 97)
    for x, z, turn in ((-2.5, .0, 10), (3.2, .05, -30)):
        for k in range(4):
            with h.at(x + h.rnd(-.25, .25), 0, z + h.rnd(-.25, .25), turn=turn + 90 * k, lean=h.rnd(8, 32)):
                h.round([(.13, -.1), (.13, h.rnd(.45, .8)), (0, h.rnd(.9, 1.1))], SULPHUR.dyed(1, 1, .8), 5, repeat=1, smooth=False)
    heap(h, 2.75, 1.45, .8, .75, SULPHUR)
    for x, z in ((-2.25, 1.3), (-1.55, 1.95), (-3.0, 1.75)):
        basket(h, x, z, .44, .52, what=SULPHUR)
        h.ball(x, .42, z, .3, SULPHUR, 7, 4, .6)
    h.log((3.45, 1.05, .8), (3.3, -.05, 1.05), .045, WOOD, sides=5)
    h.beam((3.15, 1.02, .75), (3.75, 1.08, .82), .08, .08, paint.IRON)
    h.burst("smoke", (-1.8, 2.9, -4.4))
    h.entry = [0, 0, -.6]
    return h


def market():
    """A round place, a pole of masks in its middle and stalls below coloured cloths."""
    h = House(72)
    z = -4.1
    with h.at(0, 0, z):
        h.round([(4.95, -.3), (4.9, .1)], paint.STONES, 24, repeat=12)
        h.disc(4.92, .1, SAND, 24)
        h.ring(0, 1.5, .11, paint.FLAGS, 12)
        # The pole: two faces to each side, a skull with great horns above them
        h.round([(.75, .1), (.62, .55), (.5, .6)], paint.STONES, 10, repeat=5)
        h.disc(.5, .6, paint.FLAGS, 10)
        h.log((0, .3, 0), (0, 5.3, 0), .3, WOOD, paint.RINGS, 9)
        for turn in (0, 180):
            mask(h, 0, .75, .24 if not turn else -.24, 1.75, turn=turn)
            mask(h, 0, 2.55, .24 if not turn else -.24, 1.5, turn=turn)
        for y in (2.45, 4.15):
            h.round_at((0, y, 0), [(.36, 0), (.36, .16)], paint.ROPE, 9)
        h.log((-1.0, 4.45, 0), (1.0, 4.45, 0), .1, WOOD, paint.RINGS, 6)
        for s in (-1, 1):
            h.string((s * .85, 4.4, 0), (s * .85, 3.7, 0), .05, paint.ROPE)
            h.ball(s * .85, 3.6, 0, .13, paint.BONE, 6, 4)
        skull(h, 0, 4.55, .3, .95)
    turned = lambda n, y=0.0, s=.45: [jar(h, a, .0, s * h.rnd(.85, 1.1), y, t) for a, t in zip(np.linspace(-.7, .7, n), ((.92, .62, .44), (.55, .62, .7), (.85, .75, .45), (.7, .4, .3)))]

    def fruit():
        for a, what in ((-.62, paint.MUD.dyed(.9, .4, .12)), (0, paint.MUD.dyed(.45, .6, .18)), (.62, paint.MUD.dyed(.95, .75, .2))):
            basket(h, a, 0, .29, .2, what=what)
            for k in range(6):
                h.ball(a + math.cos(k * 1.05) * .15, .24, math.sin(k * 1.05) * .15, .1, what, 5, 3)
            h.ball(a, .33, 0, .11, what, 5, 3)

    def meal():
        for a, what in ((-.6, paint.MEAL), (.02, SULPHUR), (.62, paint.CARBON)):
            basket(h, a, 0, .29, .26, what=what)
            h.round_at((a, .16, 0), [(.26, 0), (.12, .2), (0, .28)], what, 8)

    def hides():
        for k, c in enumerate(paint.CLOTHS):
            h.log((-.62 + k * .62, .12, -.25), (-.62 + k * .62, .12, .3), .13, c, c, 7)
            h.log((-.3 + k * .3, .34, -.22), (-.3 + k * .3, .34, .28), .11, paint.CLOTHS[(k + 1) % 3], paint.CLOTHS[(k + 1) % 3], 7)

    red, brown = paint.SEWN.dyed(1.25, .85, .7), paint.SEWN.dyed(1.2, 1.15, .85)
    stall(h, -3.35, -3.9, 78, brown, fruit)
    stall(h, -2.05, -6.75, 30, paint.CLOTHS[2], lambda: turned(4))
    stall(h, 2.05, -6.75, -30, paint.CLOTHS[0], meal)
    stall(h, 3.35, -3.9, -78, red, hides)
    # Skins to look at, wares on the ground, a gate of two horned poles
    for s in (-1, 1):
        h.log((s * 1.55, -.3, .5), (s * 1.5, 2.6, .5), .12, WOOD, sides=7)
        skull(h, s * 1.5, 2.2, .62, .65)
    for x, c, s in ((-2.35, -.9, 1.0), (-2.95, -1.35, .85), (-1.75, -1.1, .75)):
        jar(h, x, c, s, .1)
    basket(h, 2.2, -.95, .42, .5, .1, what=paint.MEAL)
    basket(h, 2.85, -1.45, .38, .45, .1, what=CLAY.dyed(1, .6, .3))
    with h.at(0, 0, -8.1):
        for x in (-1.0, 1.0):
            h.log((x, 0, 0), (x, 2.4, 0), .09, WOOD, sides=6)
        h.log((-1.25, 2.3, 0), (1.25, 2.3, 0), .08, WOOD, sides=6)
        skin(h, paint.ZEBRA, -.5, .75, .08, 1.5)
        skin(h, paint.LEOPARD, .5, .75, .08, 1.5)
    h.entry = [0, .1, -.7]
    return h


def stockyard():
    """A sandy place for wares between stones; two roofs of straw and a store on feet stand at its end."""
    h = House(73)
    l, r, b, f = -4.6, 4.6, -8.2, .1
    corner, n = 1.6, 5
    line = []
    for cx, cz, a0 in ((r - corner, f - corner, 0), (r - corner, b + corner, 90), (l + corner, b + corner, 180), (l + corner, f - corner, 270)):
        line += [(cx + math.sin(math.radians(a0 + 90 * k / (n - 1))) * corner, cz + math.cos(math.radians(a0 + 90 * k / (n - 1))) * corner) for k in range(n)]
    c = SAND
    middle = np.array([(l + r) / 2, (b + f) / 2])
    for p, q in zip(line, line[1:] + line[:1]):
        # A border of stones, the sand within it
        at = lambda v, k: tuple(middle + (np.array(v) - middle) * k)
        (x0, z0), (x1, z1), (u0, w0), (u1, w1) = p, q, at(p, .95), at(q, .95)
        long = math.hypot(x1 - x0, z1 - z0)
        m = min(1, long / paint.STONES.wide)
        h.face([(x0, -.3, z0), (x1, -.3, z1), (x1, .12, z1), (x0, .12, z0)], [paint.STONES.at(*e) for e in ((0, 0), (m, 0), (m, .1), (0, .1))], paint.STONES.picture, paint.STONES.tint)
        h.face([(x0, .12, z0), (x1, .12, z1), (u1, .12, w1), (u0, .12, w0)], [paint.STONES.at(*e) for e in ((0, .2), (m, .2), (m, .25), (0, .25))], paint.STONES.picture, paint.STONES.tint)
    h.flat([(x, -z) for x, z in (tuple(middle + (np.array(p) - middle) * .95) for p in line)], c, (0, .1, 0), (1, 0, 0), (0, 0, -1))
    # Stakes with ropes around it, open to the front
    posts = [(l + .25, -1.6), (l + .25, -3.6), (l + .25, -5.6), (r - .25, -1.6), (r - .25, -3.6), (r - .25, -5.6), (-1.7, f - .15), (1.7, f - .15), (l + 1.0, f - .45), (r - 1.0, f - .45)]
    for k, (x, z) in enumerate(posts):
        h.log((x, -.3, z), (x + h.rnd(-.05, .05), 1.25, z), .12, WOOD, paint.RINGS, 7)
        if k in (6, 7):
            skull(h, x, .95, z + .12, .5)
    for a, e in ((0, 1), (1, 2), (3, 4), (4, 5), (0, 8), (8, 6), (3, 9), (9, 7)):
        p, q = np.array([posts[a][0], 1.05, posts[a][1]]), np.array([posts[e][0], 1.05, posts[e][1]])
        last = p
        for k in range(1, 4):
            now = p + (q - p) * k / 3 - (0, math.sin(k / 3 * math.pi) * .25, 0)
            h.string(last, now, .09, paint.ROPE)
            last = now
    # The roofs
    for x, top, s in ((-2.35, 5.0, -1), (2.35, 5.0, 1)):
        with h.at(x, .1, b + 1.75):
            canopy(h, 2.25, 2.35, top, 5, sides=8, skirts=2, tip=.12, thick=.11)
    for x, z, s in ((-3.2, .2, 1.1), (-2.4, -.15, 1.25), (-1.65, .3, 1.0), (-2.85, .95, .85), (-2.0, 1.0, .8)):
        jar(h, x, b + 1.7 + z, s, .1)
    for x, z, what in ((1.5, .1, paint.MEAL), (2.4, -.1, None), (3.2, .25, CLAY.dyed(1.0, .55, .25)), (2.0, .95, paint.MEAL)):
        basket(h, x, b + 1.75 + z, .46, .6, .1, what=what)
    h.pile(2.95, b + 2.75, 1.2, .13, 3, 4, y=.1)
    granary(h, 0, b + 1.35, .95)
    for k, x in enumerate((-.55, .0, .55)):
        h.sack(x, b + 2.9, .3, .6, .1)
    h.entry = [0, .1, -.6]
    return h


def landing():
    """A place at the shore where ships lay to: a hut on posts, a crane of tree trunks, a pier and a boat."""
    h = House(74)
    l, r = -4.3, 4.3
    h.box((l, -.6, -7.6), (r, .1, -.4), paint.MUD_BRICKS, top=SAND)
    for k in range(9):
        h.stone(l + .3 + k * (r - l - .6) / 8, -.05, -.35 + h.rnd(-.08, .08), h.rnd(.32, .45), paint.STONES if k % 2 else paint.BOULDERS, seed=k)
    # The hut, its floor of boards on posts
    with h.at(-.9, .1, -5.0):
        for k in range(9):
            a = 2 * math.pi * (k + .5) / 9
            h.log((math.sin(a) * 2.35, -.2, math.cos(a) * 2.35), (math.sin(a) * 2.35, .62, math.cos(a) * 2.35), .16, WOOD, sides=6)
        h.round([(2.65, .55), (2.65, .75)], paint.OLD_BOARDS, 18, repeat=6)
        h.disc(2.65, .75, paint.OLD_BOARDS, 18)
        h.disc(2.6, .56, paint.OLD_BOARDS.dyed(.4, .36, .33), 18, down=True)
        with h.at(0, .75, 0):
            out = drum(h, 2.1, 2.9, foot=None, wall=paint.PALISADE.of(fine=52), sides=16, gap=(20, 2.05), lean=.95, low=0)
            for y in (.6, 2.3):
                q = out(y) + .05
                h.round([(q, y - .07), (q, y + .07)], paint.ROPE, 16, repeat=8, half=(22, 338) if y < 2 else None)
            with h.at(roll=2):
                thatch(h, 3.2, 2.45, 6.4, out(2.6), sides=10, bend=1.28, tip=.1)
            for a in (-75, 75, 180):
                with on(h, out, a, 1.5, 2):
                    shutter(h, 0, 0, .8, .08)
        for k in range(3):
            h.box((-.75, -.2, 2.55 + .32 * k), (.75, .56 - .19 * k, 2.95 + .32 * k), paint.OLD_BOARDS, ends=paint.OLD_BOARDS)
    with h.at(-.9, .75 + .1, -5.0):
        porch(h, 2.3, 1.2, 2.0, .7, top=2.5, broad=1.9, step=False)
    skull(h, -.9, 3.2, -2.62, .6)
    # The crane: three trunks and a long arm, a stone as its counterweight
    with h.at(3.0, .1, -3.0):
        for k in range(3):
            a = 2 * math.pi * (k + .5) / 3
            h.log((math.sin(a) * 1.05, -.2, math.cos(a) * 1.05), (-math.sin(a) * .08, 3.35, -math.cos(a) * .08), .13, WOOD, sides=7)
        h.round_at((0, 3.0, 0), [(.2, 0), (.22, .35)], paint.ROPE, 8)
        with h.moving("work", "swing", (0, 3.3, 0), (0, 1, 0), 24, 5):
            h.log((0, 2.75, -2.1), (0, 4.45, 4.1), .13, paint.BARK, sides=7, thin=.65)
            h.net((-.3, 2.6, -1.9), (.3, 2.6, -1.9), (.2, 1.9, -1.9), (-.2, 1.9, -1.9))
            h.stone(0, 2.0, -1.95, .42, paint.BOULDERS, 1.0, seed=4)
            h.string((0, 2.75, -1.95), (0, 2.3, -1.95), .07, paint.ROPE)
            h.string((0, 4.4, 3.95), (0, 2.35, 3.95), .06, paint.ROPE)
            with h.at(0, 1.55, 3.95):
                h.round([(.36, 0), (.45, .55)], paint.WICKER.of(fine=80), 10, repeat=2)
                h.disc(.44, .5, paint.MEAL, 10)
                for s in (-1, 1):
                    h.string((s * .42, .55, 0), (0, .85, 0), .05, paint.ROPE)
                    h.string((0, .55, s * .42), (0, .85, 0), .05, paint.ROPE)
    # The pier
    h.box((-1.05, .02, -.5), (1.05, .16, 2.7), paint.OLD_BOARDS, bottom=True)
    for z in (.1, 1.25, 2.4):
        for s in (-1, 1):
            h.log((s * 1.1, -.9, z), (s * 1.1, .8 if z != 1.25 else .4, z), .15, WOOD, paint.RINGS, 7)
    for s in (-1, 1):
        h.round_at((s * 1.1, .45, 2.4), [(.18, 0), (.2, .06), (.18, .12)], paint.ROPE, 8)
        skull(h, s * 1.1, .72, 2.5, .42)
    # A boat lies on two logs, beside it nets and fish that dry
    for z in (-2.5, -1.35):
        h.log((-3.95, .22, z), (-2.3, .22, z), .13, sides=7)
    canoe(h, -2.95, .33, -1.9, 3.1, turn=48)
    h.log((-2.2, .82, -1.0), (-3.6, .86, -2.7), .035, WOOD, sides=5)
    for c in (-3.4, -5.6):
        h.log((-4.1, 0, c), (-4.1, 2.25, c), .09, WOOD, sides=6)
    h.log((-4.1, 2.15, -3.2), (-4.1, 2.15, -5.8), .07, WOOD, sides=6)
    for k in range(5):
        with h.at(-4.02, 1.45, -3.7 - .42 * k, turn=90 + h.rnd(-12, 12), roll=90):
            h.panel(-.02, -.12, .62, .14, FISH, 0, fit=True, solid=False)
    for x, c, s in ((1.45, -1.15, 1.0), (1.95, -1.6, .85), (2.2, -.95, .75)):
        jar(h, x, c, s, .1)
    basket(h, -1.6, -1.05, .42, .5, .1, what=FISH.dyed(.8, .8, .8))
    h.net((3.6, .75, -5.2), (3.6, .75, -6.8), (4.1, .12, -6.8), (4.1, .12, -5.2))
    h.log((3.6, .7, -5.0), (3.6, .7, -7.0), .07, WOOD, sides=5)
    for c in (-5.1, -6.9):
        h.log((3.6, 0, c), (3.6, .78, c), .08, WOOD, sides=5)
    h.entry = [-.9, .1, -1.5]
    return h


# Agaves, and what is made of them

def agave_farm():
    """A hut between its plants, their hearts are piled up beside it."""
    h = House(75)
    with h.at(0, 0, -3.0):
        out = drum(h, 2.25, 2.9, foot=paint.GREEN_FOOT, sides=16, gap=(19, 2.08))
        with h.at(roll=3):
            thatch(h, 3.3, 2.45, 6.5, out(2.6), sides=10, bend=1.3, tip=.1)
        for a in (-60, 118, 180, -120):
            with on(h, out, a, 1.95):
                shutter(h, 0, 0, .8)
    porch(h, -.45, 1.25, 2.05, 1.05, top=2.65, broad=2.05)
    # The field behind its stakes
    palisade(h, [(-2.0, 2.3), (-5.4, 2.3), (-5.4, -4.6)], .8, .5, .08, (.55,))
    h.box((-5.2, -.2, -4.5), (-2.75, .07, -.9), paint.MUD.dyed(.62, .5, .4))
    h.box((-5.2, -.2, -.9), (-1.95, .068, 2.1), paint.MUD.dyed(.62, .5, .4))
    for x, z, s in ((-4.6, 1.4, 1.0), (-3.2, 1.35, 1.1), (-4.6, .05, 1.15), (-3.1, -.05, .95), (-4.5, -1.35, 1.05), (-4.55, -2.7, .95), (-3.45, -2.05, .8), (-4.5, -3.85, .8)):
        agave(h, x, z, s, .05, blades=13)
    # The hearts, and the block on which the leaves are cut off
    for x, y, z in ((2.55, 0, -.3), (3.25, 0, -.2), (3.95, 0, -.35), (2.9, 0, -.95), (3.6, 0, -.95), (2.9, .5, -.55), (3.55, .5, -.55), (3.25, .95, -.6)):
        heart(h, x, y, z, .37)
    with h.at(2.35, 0, 1.25):
        h.log((0, -.1, 0), (0, .55, 0), .42, sides=9)
        heart(h, 0, .5, 0, .3)
        h.log((.35, .7, .3), (.95, 1.05, .5), .045, WOOD, sides=5)
        h.box((.05, .62, .2), (.42, .8, .26), paint.IRON)
    for k in range(6):
        with h.at(3.35 + h.rnd(-.4, .4), .04, 1.45 + h.rnd(-.35, .35), turn=h.rnd(0, 360)):
            p = [(-.09, 0, 0), (.09, 0, 0), (.08, .04, .5), (0, .05, .85), (-.08, .04, .5)]
            h.face(p[::-1], [AGAVE.at(*e) for e in ((0, 0), (.2, 0), (.2, .3), (.1, .5), (0, .3))][::-1], AGAVE.picture, AGAVE.tint, [(0, 1, 0)] * 5)
    granary(h, 4.1, -3.2, 1.0, -25)
    jar(h, 1.6, .15, .95)
    basket(h, -1.5, .25, .4, .48, what=AGAVE)
    h.entry = [0, 0, .05]
    return h


def distillery():
    """The juice of the agaves boils in a pot of clay, its steam runs through bamboo into a tub and drips into jars."""
    h = House(76)
    with h.at(-.7, 0, -3.5):
        out = drum(h, 2.4, 3.6, foot=paint.BOARD_FOOT, sides=16)
        with h.at(roll=-3, lean=1):
            thatch(h, 3.45, 3.1, 7.4, out(3.2), sides=10, bend=1.25, tip=.1)
        for a in (-55, -118, 180):
            with on(h, out, a, 2.3):
                shutter(h, 0, 0, .85)
        h.burst("smoke", (0, 7.6, 0))
    porch(h, -.75, 1.3, 2.1, 1.2, top=2.8, broad=2.15)
    skull(h, 0, 2.62, -.7, .6)
    # The roof over the still
    for x, z, y in ((2.0, .6, 3.05), (5.0, .5, 2.5), (5.0, -4.6, 2.6), (2.2, -4.7, 3.2)):
        h.log((x, -.3, z), (x + h.rnd(-.06, .06), y, z), .12, WOOD, sides=7)
    h.log((1.7, 3.02, .6), (5.3, 2.45, .5), .09, WOOD, sides=6)
    h.log((1.9, 3.18, -4.7), (5.3, 2.55, -4.6), .09, WOOD, sides=6)
    sheet(h, ((5.45, 2.38, 1.0), (5.45, 2.52, -5.0), (1.35, 3.42, -5.05), (1.35, 3.3, .95)), paint.SEWN.dyed(1.1, 1.0, .85), rows=4, sag=.2)
    # The still: an oven of bricks, the pot, its hood and the pipe
    clay = paint.MUD_BRICKS.dyed(.85, .72, .64)
    with h.at(3.1, 0, -2.6):
        h.round([(1.2, -.3), (1.12, .95), (.7, 1.0)], clay, 14, repeat=4)
        with h.at(turn=-12):
            h.box((-.42, 0, .85), (.42, .8, 1.32), clay, top=paint.STONES)
            h.panel(-.28, .06, .28, .6, paint.EMBERS, 1.33, fit=True)
            h.burst("fire", (0, .3, 1.35))
        pot = CLAY.of(fine=80)
        h.round([(.68, .95), (.95, 1.3), (.9, 1.7), (.55, 2.0), (.5, 2.1), (.6, 2.15)], pot, 13, repeat=3)
        h.round([(.92, 1.38), (.9, 1.62)], paint.ZIGZAG, 13, repeat=4)
        h.round([(.58, 2.13), (.5, 2.42), (.22, 2.62), (0, 2.66)], pot.dyed(.85, .8, .8), 13, repeat=3)
        h.log((.1, 2.5, .1), (1.0, 2.35, 1.1), .085, WOOD, paint.RINGS, 7)
        h.log((.98, 2.38, 1.05), (1.3, .95, 1.75), .075, WOOD, paint.RINGS, 7)
    tub(h, 4.35, -.75, .72, .95, paint.LAKE.dyed(1, 1, 1.1))
    h.log((4.35, .7, -.35), (4.05, .62, .45), .055, WOOD, sides=6)
    jar(h, 4.0, .62, .62)
    # What waits and what is ready
    for x, y, z in ((2.2, 0, -.55), (2.85, 0, -.2), (2.5, .45, -.4)):
        heart(h, x, y, z, .33)
    for x, z, s in ((-2.5, .25, 1.15), (-3.25, -.25, 1.0), (-3.2, .75, .95), (-2.45, 1.15, .85), (-1.75, .85, .75)):
        jar(h, x, z, s)
    mud_wall(h, [(-4.4, -1.9), (-4.3, 1.4), (-3.3, 2.05)], .7, .34, knobs=False)
    basket(h, 1.75, 1.0, .42, .5, what=AGAVE)
    agave(h, -4.9, -.2, .9)
    agave(h, 1.45, -4.9, .8)
    h.entry = [0, 0, -.2]
    return h


HOUSES = {
    "sulfur-mine": sulphur_mine, "market": market, "stockyard": stockyard, "landing": landing, "agave-farm": agave_farm, "distillery": distillery,
}
