# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""More houses for the Chinese of The Settlers II - 10th Anniversary: what the peoples of the other games need that are
shown as Chinese. Where they live, are healed and trained, their great temple and works. See `chinese.py`."""
import math
import numpy as np
from kit import House
import paint
from chinese import END, GLAZE, JUICE, WOOD, armour, basket, board, crest, gate, grapes, hole, jar, lantern, leaves, pavilion, plinth, post, rail, swept, tub, vase, walls
from roman_town import laundry

SULPHUR = paint.PLASTER.dyed(1.1, .92, .22)
SAND = paint.MUD.dyed(1.25, 1.12, .92)
STONE = paint.PALE_BLOCKS.dyed(.86, .85, .82)
RED = paint.LACQUER.dyed(1.3, .7, .65)
STEEL = paint.IRON.dyed(1.2, 1.2, 1.25)


# Small things

def sides(w, d, x=0.0, z=0.0):
    """The four walls of a house, each as `House.on` wants it: from left to right for whoever stands before it."""
    f, r = [(x - w, z + d), (x + w, z + d)], [(x + w, z + d), (x + w, z - d)]
    return {"f": f, "r": r, "b": [(x + w, z - d), (x - w, z - d)], "l": [(x - w, z - d), (x - w, z + d)]}


def panes(h, wall, middles, low, high, wide=.95, area=paint.PAPER):
    with h.on(*wall):
        for m in middles:
            board(h, m - wide / 2, low, m + wide / 2, high, area)


def garden_wall(h, a, b, high=1.9, roof=paint.ROOF_BLACK, moon=None, thick=.3, r=.95):
    """Plastered, with tiles on it; `moon`: how far from `a` it has a round door."""
    long, t = math.dist(a, b), thick / 2
    paint_, foot = paint.CREAM, .42
    with h.on(a, b):
        for s in (1, -1):
            place = ((0, 0, t), (1, 0, 0)) if s > 0 else ((long, 0, -t), (-1, 0, 0))
            m = moon if s > 0 or moon is None else long - moon
            spans = [(0, long)] if moon is None else [(0, m - r - .3), (m + r + .3, long)]
            for l, e in spans:
                h.flat([(l, -.3), (e, -.3), (e, foot), (l, foot)], paint.RUBBLE_FOOT, *place)
                h.flat([(l, foot), (e, foot), (e, high), (l, high)], paint_, *place)
            if moon is not None:
                y, n, q = r + .08, 16, r + .3
                def far(k):
                    # Where a ray from the middle of the door leaves the piece of wall around it
                    c, e = math.cos(k), math.sin(k)
                    way = min(q / max(abs(c), 1e-6), ((high - y) if e > 0 else (y + .3)) / max(abs(e), 1e-6))
                    return m + c * way, y + e * way
                turns = np.linspace(0, 2 * math.pi, n, endpoint=False) + math.pi / n
                ends = [math.atan2(e, c) % (2 * math.pi) for c, e in ((q, high - y), (-q, high - y), (-q, -y - .3), (q, -y - .3))]
                for k0 in turns:
                    k1 = k0 + 2 * math.pi / n
                    inner = [(m + math.cos(k) * r, y + math.sin(k) * r) for k in (k0, k1)]
                    corner = [far(k) for k in ends if k0 < k < k1 or k0 < k + 2 * math.pi < k1]
                    h.flat([inner[1], inner[0], far(k0), *corner, far(k1)], paint_, *place)
                    rim = [(m + math.cos(k) * (r + .14), y + math.sin(k) * (r + .14)) for k in (k0, k1)]
                    o = (place[0][0], 0, place[0][2] + s * .04)
                    h.flat([inner[1], inner[0], rim[0], rim[1]], STONE, o, place[1])
                    if s > 0:
                        a3 = [(m + math.cos(k) * r, y + math.sin(k) * r) for k in (k0, k1)]
                        p = [(*a3[0], -t - .04), (*a3[1], -t - .04), (*a3[1], t + .04), (*a3[0], t + .04)]
                        h.face(p, [STONE.at(*c) for c in ((0, 0), (.3, 0), (.3, .3), (0, .3))], STONE.picture, STONE.tint)
        for x, e in ((0, -1), (long, 1)):
            h.box((x - .02 if e > 0 else x, -.3, -t), (x if e > 0 else x + .02, high, t), paint_)
        # Two rows of tiles and the round ones above them
        low = roof[0]
        w = t + .24
        way = np.array([0, .3, -w])
        length = float(np.linalg.norm(way))
        for s in (1, -1):
            o, right = ((-.08, high - .02, w), (1, 0, 0)) if s > 0 else ((long + .08, high - .02, -w), (-1, 0, 0))
            h.flat([(0, 0), (long + .16, 0), (long + .16, length), (0, length)], low, o, right, tuple(way * (1, 1, s) / length))
            h.flat([(0, 0), (long + .16, 0), (long + .16, w), (0, w)], WOOD.dyed(.7, .65, .6), o, right, (0, 0, -s))
        crest(h, [(-.12, high + .3, 0), (long / 2, high + .3, 0), (long + .12, high + .3, 0)], .15)


def stone_lamp(h, x, z, size=1.0, y=0.0):
    """Of stone, a light in it."""
    with h.at(x, y, z, turn=h.rnd(0, 60), size=size):
        h.round([(.32, -.1), (.32, .12), (.12, .22), (.11, .85), (.28, .97), (.28, 1.06)], STONE, 8, repeat=2)
        h.round([(.19, 1.06), (.19, 1.38)], paint.PLASTER.dyed(1.7, 1.25, .5), 6, repeat=2)
        h.round([(.48, 1.36), (.24, 1.6), (.08, 1.68), (.1, 1.78), (0, 1.9)], STONE.dyed(.8, .8, .8), 6, repeat=2)
        h.disc(.46, 1.36, STONE.dyed(.4, .4, .4), 6, down=True)


def tree(h, x, z, high=3.0, y=0.0, tint=(.75, .95, .7), size=1.0, lean=1):
    """A crooked pine in layers."""
    with h.at(x, y, z, size=size):
        line = [(0, -.2, 0), (.25 * lean, high * .4, .1), (-.05 * lean, high * .72, -.05), (.15 * lean, high * .95, 0)]
        for (p, q, r) in zip(line, line[1:], (.16, .12, .08)):
            h.log(p, q, r, paint.BARK, sides=6, thin=.75)
        for (a, c, b, r) in ((.95, .1, .52, .75), (-.8, .25, .66, .7), (.1, -.75, .74, .6), (.12, .05, 1.0, .72)):
            if b < 1:
                h.log((line[1][0], high * (b - .1), .05), (a * lean, high * b, c), .06, paint.BARK, sides=5)
            h.bush(a * lean, c, r, tint, high * b - .12)


def cabbage(h, x, z, r=.24, y=.05):
    a = paint.CREAM.dyed(.42, .62, .22)
    h.ball(x, y + r * .6, z, r * .72, a, 7, 4)
    turn = h.rnd(0, 90)
    for k in range(5):
        leaves(h, x + math.sin(math.radians(turn + 72 * k)) * r * .45, y, z + math.cos(math.radians(turn + 72 * k)) * r * .45, r * 1.5, r * 1.3, turn + 72 * k, 42, (1, 1.05, .8), both=False)


def banner(h, x, z, high=4.4, turn=0.0, cloth=paint.DRAGON_CLOTH, wide=.9, long=2.0):
    """Upright, on a pole with an arm."""
    with h.at(x, 0, z, turn=turn):
        h.log((0, -.2, 0), (0, high, 0), .07, WOOD, END, 6)
        h.ball(0, high + .06, 0, .1, paint.GILT, 6, 4)
        h.log((-.08, high - .25, 0), (wide + .14, high - .25, 0), .045, WOOD, END, 5)
        for back in (False, True):
            p = [(.08, high - .28 - long, 0), (.08 + wide, high - .28 - long, .02), (.08 + wide, high - .28, 0), (.08, high - .28, 0)]
            uv = [cloth.at(0, 1), cloth.at(0, 0), cloth.at(1, 0), cloth.at(1, 1)]
            h.face(p[::-1] if back else p, uv[::-1] if back else uv, cloth.picture, cloth.tint, solid=False)


def gourd(h, x, y, z, size=.5):
    """The sign of those who heal."""
    with h.at(x, y, z, size=size):
        skin = paint.CREAM.dyed(.82, .56, .24)
        h.round([(0, 0), (.32, .06), (.5, .36), (.42, .7), (.2, .92), (.3, 1.14), (.27, 1.36), (.1, 1.54), (.06, 1.7), (0, 1.72)], skin, 10, repeat=2)
        h.round([(.22, .86), (.24, .92), (.22, .98)], RED, 10, repeat=2)
        h.string((.2, .9, .1), (.42, .3, .32), .08, RED)


def gong(h, x, z, turn=0.0, size=1.0):
    """The great drum on its stand."""
    with h.at(x, 0, z, turn=turn, size=size):
        for s in (-1, 1):
            h.beam((s * .75, -.1, 0), (s * .75, 1.9, 0), .13, .13, paint.RED_BEAM, END)
            h.beam((s * .75, .06, -.5), (s * .75, .06, .5), .14, .12, paint.RED_BEAM, END)
        h.beam((-1.0, 1.85, 0), (1.0, 1.85, 0), .14, .16, paint.RED_BEAM, END)
        with h.at(0, 1.05, -.42, lean=90):
            h.round([(.5, 0), (.62, .25), (.62, .6), (.5, .85)], RED, 14, repeat=3)
            for y in (.05, .74):
                h.round([(.545, y), (.555, y + .07)], paint.GILT, 14, repeat=3)
            h.disc(.5, .85, paint.CREAM, 14)
            h.disc(.5, 0, paint.CREAM, 14, down=True)
        h.log((.95, .1, .4), (.75, 1.3, .12), .035, WOOD, END, 5)


def dummy(h, x, z, turn=0.0, spin=False):
    """A post with arms of wood against which they fight; its body is a bundle of straw."""
    def body():
        h.round([(.27, .75), (.34, 1.2), (.32, 1.75), (.2, 1.95)], paint.ROOF_STRAW[1], 9, repeat=1)
        for y in (.95, 1.55):
            h.round([(.35, y), (.35, y + .1)], paint.ROPE, 9, repeat=1)
        h.ball(0, 2.16, 0, .22, paint.CREAM.dyed(.85, .7, .5), 8, 5)
        h.round([(.46, 2.2), (.2, 2.4), (0, 2.5)], paint.BAMBOO_WALL, 9, repeat=2)
        for y, a in ((1.7, 30), (1.7, -30), (1.2, 0), (1.35, 180)):
            with h.at(0, y, 0, turn=a):
                h.log((0, 0, .1), (0, 0, .95), .06, WOOD, END, 6, thin=.7)
    with h.at(x, 0, z, turn=turn):
        h.log((0, -.2, 0), (0, .9, 0), .13, WOOD, END, 7)
        for a in (45, 135):
            with h.at(turn=a):
                h.beam((-.5, .05, 0), (.5, .05, 0), .13, .12, WOOD, END)
        if spin:
            with h.moving("work", "swing", (0, 0, 0), (0, 1, 0), 50, 1.7):
                body()
        else:
            body()


def target(h, x, z, turn=0.0, r=.8):
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.log((s * .7, -.15, .1), (s * .1, 2.3, -.12), .07, paint.BAMBOO, paint.GREEN_WOOD, 6)
        h.log((0, -.15, -1.0), (0, 2.25, -.14), .07, paint.BAMBOO, paint.GREEN_WOOD, 6)
        with h.at(0, 1.25, .08, lean=80):
            h.round([(r, -.1), (r, .1)], paint.ROPE, 14, repeat=2)
            for k, (a, c) in enumerate(((1, (1, .95, .85)), (.72, (.8, .2, .14)), (.44, (1, .95, .85)), (.2, (.8, .2, .14)))):
                h.disc(r * a, .1 + .012 * k, paint.CREAM.dyed(*c), 14)
            h.disc(r, -.1, paint.BAMBOO_WALL.dyed(.7, .6, .5), 14, down=True)
        for a, b in ((.2, 1.45), (-.28, 1.1), (.05, 1.2)):
            h.log((a, b, .15), (a + .05, b + .2, .95), .022, WOOD, END, 4)


def halberds(h, x, z, turn=0.0, wide=2.1, many=6):
    """Weapons with long shafts, upright in a red frame."""
    with h.at(x, 0, z, turn=turn):
        for s in (-1, 1):
            h.beam((s * wide / 2, -.1, 0), (s * wide / 2, 1.5, 0), .13, .13, paint.RED_BEAM, END)
            h.beam((s * wide / 2, .06, -.45), (s * wide / 2, .06, .45), .14, .12, paint.RED_BEAM, END)
        for y in (.45, 1.4):
            h.beam((-wide / 2 - .15, y, 0), (wide / 2 + .15, y, 0), .12, .1, paint.RED_BEAM, END)
        for k in range(many):
            a = (k - (many - 1) / 2) * wide / many
            h.log((a, .05, .1), (a, 2.45, .06), .035, WOOD if k % 2 else RED, END, 5)
            with h.at(a, 2.42, .06):
                if k % 2:
                    # A broad blade to one side
                    p = [(0, 0, 0), (.2, .12, 0), (.26, .42, 0), (.06, .75, 0), (0, .5, 0)]
                    uv = [STEEL.at(.2 + c[0], .1 + c[1]) for c in p]
                    h.face(p, uv, STEEL.picture, STEEL.tint, solid=False)
                    h.face(p[::-1], uv[::-1], STEEL.picture, STEEL.tint, solid=False)
                else:
                    h.round([(.03, 0), (.09, .14), (0, .52)], STEEL, 4, repeat=1, smooth=False)
                h.round([(.05, -.12), (.1, -.05), (.03, .02)], RED, 6, repeat=1)


# Where people live

def cottage():
    """One room below a brown roof, a bed of cabbages behind bamboo, the washing beside it."""
    h = House(81)
    x, z = .3, -2.6
    plinth(h, 2.15, 1.6, .3, x, z)
    walls(h, 2.15, 1.6, .3, 2.65, x, z, [hole(1.85, 1.2, 1.95, .3)], paint_=paint.WARM_CREAM, wood=paint.RED_BEAM, frieze=paint.FRIEZE_LINE.of(fine=110), posts=(.55,))
    s = sides(2.15, 1.6, x, z)
    with h.on(*s["f"]):
        gate(h, 1.85, 1.2, 1.95, .3, paint.PLAIN_DOOR, paint.RED_BEAM, out=.18)
    panes(h, s["f"], (.62,), .95, 1.95, .8)
    panes(h, s["f"], (3.42,), .95, 1.95, 1.0, paint.PAPER_WIDE)
    for k in "lr":
        panes(h, s[k], (1.6,), .9, 2.0, .95)
    panes(h, s["b"], (1.1, 3.2), .95, 1.95, .8)
    swept(h, 2.15, 1.6, 2.65, 4.9, .95, .75, .42, x, z, paint.ROOF_BROWN, r=.18, tail=.25)
    lantern(h, -.95, 1.6, z + 2.1, .5, .5)
    # The bed, its fence of bamboo
    h.box((-4.5, -.2, -3.4), (-2.45, .06, 1.2), paint.MUD.dyed(.62, .5, .42))
    for a in (-4.0, -3.35, -2.8):
        for c in np.linspace(-2.95, .75, 5):
            cabbage(h, a + h.rnd(-.06, .06), c + h.rnd(-.08, .08), h.rnd(.2, .28))
    h.fence([(-2.3, -.6), (-2.3, 1.4), (-4.7, 1.4), (-4.7, -3.6)], .62, 1.0, 2, paint.BAMBOO)
    # The washing
    for a, c in ((3.1, .6), (4.4, -2.6)):
        h.log((a, -.2, c), (a, 2.15, c), .07, paint.BAMBOO, paint.GREEN_WOOD, 6)
    laundry(h, (3.1, .6), (4.4, -2.6), 2.05)
    tub(h, 2.35, .35, .55, .5, paint.LAKE.dyed(1, 1, 1))
    jar(h, 1.55, -.45, .75, cover=False)
    stone_lamp(h, -1.35, .35, .8)
    basket(h, -1.75, 1.35, .36, .4, paint.CREAM.dyed(.42, .62, .22))
    return h


def house():
    """Two floors, a gallery above the door; a round door in the garden's wall, a pine and a pond behind it."""
    h = House(82)
    x, z = 1.0, -3.7
    w, d, low, mid, top = 2.5, 1.9, .4, 3.05, 5.35
    plinth(h, w, d, low, x, z)
    walls(h, w, d, low, mid, x, z, [hole(1.5, 1.35, 2.1, low)], posts=(.25,))
    s = sides(w, d, x, z)
    with h.on(*s["f"]):
        gate(h, 1.5, 1.35, 2.1, low, out=.18, area=paint.LATTICE_DOOR)
    panes(h, s["f"], (3.75,), 1.05, 2.3, 1.7, paint.BARS.of(right=130))
    for k in "lr":
        panes(h, s[k], (1.05, 2.75), 1.05, 2.4)
    panes(h, s["b"], (1.2, 3.8), 1.05, 2.4)
    # The upper floor of red timber; before it the gallery
    h.box((x - w - .1, mid - .02, z - d - .1), (x + w + .1, mid + .14, z + d + 1.05), WOOD, top=paint.FAIR_BOARDS, bottom=True)
    walls(h, w, d, mid + .14, top, x, z, paint_=paint.WARM_CREAM, wood=paint.RED_BEAM, frieze=None, posts=(-1.35, 0, 1.35), rail=top - .3)
    panes(h, s["f"], (.62, 1.82, 3.18, 4.38), mid + .4, top - .5, .92, paint.PAPER_TALL)
    for k in "lr":
        panes(h, s[k], (1.05, 2.75), mid + .55, top - .5, 1.0)
    panes(h, s["b"], (1.2, 3.8), mid + .55, top - .5, 1.0)
    f = z + d + .95
    for a in (x - w, x, x + w):
        post(h, a, f, top, 0, .1)
    for a, b in (((x - w, f), (x + w, f)), ((x + w, f), (x + w, z + d)), ((x - w, z + d), (x - w, f))):
        rail(h, a, b, mid + .14, .6, posts=False)
    h.beam((x - w - .2, top - .08, f), (x + w + .2, top - .08, f), .16, .22, paint.RED_BEAM, END)
    swept(h, w, d + .48, top, 8.0, 1.3, .75, .5, x, z + .48, paint.ROOF_RED, deep=2.4)
    for a in (x - 1.7, x + 1.7):
        lantern(h, a, 3.95, f + .35, .6, .5)
    # The garden
    garden_wall(h, (-4.9, -1.35), (x - w - .1, -1.35), 2.35, moon=1.6)
    garden_wall(h, (-4.9, -5.5), (-4.9, -1.35), 2.0)
    garden_wall(h, (x - w - .1, -5.5), (-4.9, -5.5), 2.0)
    h.box((-4.75, -.2, -5.35), (x - w - .15, .05, -1.5), paint.MOSSY)
    with h.at(-3.4, 0, -3.2):
        h.disc(.95, .08, paint.LAKE.dyed(1, 1, 1.05), 12)
        for k in range(11):
            a = 2 * math.pi * k / 11
            h.stone(math.sin(a) * 1.02, .08, math.cos(a) * 1.0, h.rnd(.16, .27), STONE, seed=k)
    tree(h, -3.9, -4.6, 2.7)
    h.bush(-2.1, -4.7, .5, (1, 1, .8))
    stone_lamp(h, -2.2, -2.2, .85)
    # Before the house
    for k, c in enumerate((-1.95, 3.9)):
        vase(h, c, -.35 if k else -.75, .95, area=paint.BLUE_VASE)
        h.bush(c, -.35 if k else -.75, .34, (1, 1.1, .8), 1.05)
    return h


def courtyard():
    """A great family's: a hall of two floors, two wings and a gate around a paved yard."""
    h = House(83)
    f, y = -.2, .14
    h.box((-5.0, -.3, -8.6), (5.0, y, f), paint.RUBBLE, top=paint.PALE_BLOCKS)
    # The hall
    z, w, d, low, mid, top = -6.6, 3.2, 1.6, .5, 3.0, 5.2
    plinth(h, w, d, low, 0, z, more=.14)
    walls(h, w, d, low, mid, 0, z, posts=(-1.9, -.65, .65, 1.9))
    s = sides(w, d, 0, z)
    panes(h, s["f"], (.68, 1.93, 4.47, 5.72), low + .35, mid - .5, .95, paint.PAPER_TALL)
    panes(h, s["f"], (3.2,), low, mid - .4, 1.15, paint.LATTICE_DOOR)
    for k in "lr":
        panes(h, s[k], (.9, 2.3), 1.1, 2.4)
    panes(h, s["b"], (1.1, 3.2, 5.3), 1.1, 2.4)
    h.box((-w - .16, mid - .02, z - d - .16), (w + .16, mid + .14, z + d + .16), WOOD, bottom=True)
    walls(h, w - .1, d - .1, mid + .1, top, 0, z, paint_=paint.WARM_CREAM, wood=paint.RED_BEAM, frieze=paint.FRIEZE.of(fine=130), posts=(-1.9, -.65, .65, 1.9))
    s = sides(w - .1, d - .1, 0, z)
    panes(h, s["f"], (.58, 1.83, 3.1, 4.37, 5.62), mid + .42, top - .62, .9, paint.PAPER_TALL.of(top=paint.PAPER_TALL.top + 40))
    for k in "lr":
        panes(h, s[k], (1.5,), mid + .45, top - .62, 1.2, paint.PAPER_WIDE)
    panes(h, s["b"], (1.1, 3.1, 5.1), mid + .45, top - .62, .9)
    swept(h, w, d, top, 7.7, 1.9, .85, .6, 0, z, paint.ROOF_CRIMSON, paint.GILT)
    for a in (-1, 1):
        h.box((a * .8 - .15, -.1, z + d + .1), (a * .8 + .15, low + .25, z + d + .7), STONE)
    h.box((-.65, -.1, z + d + .1), (.65, low - .2, z + d + .55), paint.PALE_BLOCKS)
    # The wings; each looks into the yard
    for k in (-1, 1):
        with h.at(k * 3.75, 0, -2.75, turn=-90 * k):
            walls(h, 1.75, 1.0, y, 2.55, frieze=None, paint_=paint.CREAM, posts=(-.55, .55), rail=2.2)
            s = sides(1.75, 1.0)
            panes(h, s["f"], (.62, 2.88), .85, 1.95, .8)
            panes(h, s["f"], (1.75,), y, 2.1, .9, paint.PLAIN_DOOR)
            for e in "lr":
                panes(h, s[e], (1.0,), .95, 1.95, .8)
            panes(h, s["b"], (.9, 2.6), .95, 1.95, .8)
            swept(h, 1.75, 1.0, 2.55, 4.25, .95, .6, .35, 0, 0, paint.ROOF_CRIMSON, r=.16, tail=.2)
    # The gate, walls to both sides of it
    walls(h, 1.25, .55, y, 2.65, 0, f - .75, [hole(1.25, 1.5, 2.15, y)], paint_=paint.CREAM, wood=paint.RED_BEAM, frieze=None)
    with h.on((-1.25, f - .2), (1.25, f - .2)):
        gate(h, 1.25, 1.5, 2.15, y, paint.DRAGON_GATE, paint.RED_BEAM, two=True, out=.2)
    swept(h, 1.25, .55, 2.65, 4.05, .85, .55, .4, 0, f - .75, paint.ROOF_CRIMSON, r=.16, tail=.22)
    for k in (-1, 1):
        a, b = (-4.9, f - .75), (-1.25, f - .75)
        garden_wall(h, a if k < 0 else (1.25, b[1]), b if k < 0 else (4.9, a[1]), 1.75)
        lantern(h, k * 1.05, 1.75, f + .2, .5, .5)
        stone_lamp(h, k * 1.75, .45, .95)
    tree(h, -1.75, -3.4, 2.4, y, size=.85)
    with h.at(1.7, y, -3.3):
        h.round([(.5, 0), (.58, .3), (.68, .42), (.58, .42), (.55, .3)], STONE, 10, repeat=3)
        h.disc(.57, .34, paint.LAKE, 10)
    return h


# Who helps them

def healer():
    """Herbs dry on bamboo and stand in jars at the counter, a gourd is the sign; the sick lie in a pavilion."""
    h = House(84)
    x, z = -1.0, -3.1
    plinth(h, 2.4, 1.8, .35, x, z)
    walls(h, 2.4, 1.8, .35, 2.95, x, z, [hole(3.4, 1.25, 2.05, .35)], posts=(.2,), wood=paint.RED_BEAM)
    s = sides(2.4, 1.8, x, z)
    with h.on(*s["f"]):
        gate(h, 3.4, 1.25, 2.05, .35, wood=paint.RED_BEAM, out=.18)
        # The counter: shelves with jars behind an open shutter
        board(h, .35, 1.15, 2.3, 2.4, paint.GLOOM.dyed(.8, .75, .7), .0, .03)
        h.box((.25, 1.02, 0), (2.4, 1.14, .55), WOOD, bottom=True)
        for k, t in enumerate(((.5, .62, .8), (.9, .5, .3), (.55, .7, .4), (.9, .8, .6), (.7, .35, .3))):
            c = paint.CREAM.dyed(*t)
            for y, r in ((1.14, .15), (1.72, .12)):
                h.round_at((.55 + k * .4, y, .28 if y < 1.5 else .16), [(r * .7, 0), (r, r * .9), (r * .8, r * 1.9), (r * .5, r * 2.1), (r * .6, r * 2.4), (0, r * 2.45)], c, 7)
        h.box((.35, 1.66, .02), (2.3, 1.72, .3), WOOD, bottom=True)
    for k in "lr":
        panes(h, s[k], (.95, 2.65), 1.0, 2.3)
    panes(h, s["b"], (1.2, 3.6), 1.0, 2.3)
    swept(h, 2.4, 1.8, 2.95, 5.6, 1.15, .8, .5, x, z, paint.ROOF_GREEN)
    # The sign
    h.log((1.62, -.2, .45), (1.62, 3.1, .45), .08, WOOD, END, 6)
    h.log((1.55, 2.95, .45), (2.6, 2.95, .45), .055, WOOD, END, 6)
    h.string((2.35, 2.95, .45), (2.35, 2.55, .45), .05, paint.ROPE)
    gourd(h, 2.35, 1.6, .45, .58)
    # The pavilion with the one who is ill
    px, pz = 3.55, -2.9
    h.box((px - 1.4, -.3, pz - 1.5), (px + 1.4, .22, pz + 1.5), paint.RUBBLE, top=paint.PALE_BLOCKS)
    pavilion(h, px, pz, 1.2, 1.3, 2.6, 4.3, paint.ROOF_GREEN)
    rail(h, (px + 1.2, pz + 1.3), (px + 1.2, pz - 1.3), .22, .6, posts=False)
    rail(h, (px + 1.2, pz - 1.3), (px - 1.2, pz - 1.3), .22, .6, posts=False)
    with h.at(px + .15, .22, pz):
        h.box((-.45, .28, -.95), (.55, .42, 1.0), WOOD, top=paint.BAMBOO_WALL, bottom=True)
        for a in (-.38, .48):
            for c in (-.85, .9):
                h.beam((a, 0, c), (a, .3, c), .1, .1, WOOD, closed=False)
        blanket = RED.dyed(.9, .9, 1.1)
        h.round_at((.05, .4, -.15), [(.44, 0), (.4, .16), (.2, .26), (0, .28)], blanket, 9)
        h.box((-.42, .42, -.35), (.52, .56, .95), blanket)
        h.log((-.3, .5, -.75), (.4, .5, -.75), .11, paint.CREAM, paint.CREAM, 7)
        h.ball(.05, .62, -.6, .17, paint.CREAM.dyed(1, .78, .58), 7, 5)
    # Herbs on bamboo
    for c in (.7, 2.0):
        h.log((-4.45, -.2, c - .1), (-4.4, 2.05, c - .1), .07, paint.BAMBOO, paint.GREEN_WOOD, 6)
    for y in (1.3, 1.95):
        h.log((-4.42, y, .35), (-4.42, y, 2.15), .045, paint.BAMBOO, paint.GREEN_WOOD, 5)
        for k in range(4):
            with h.at(-4.4, y - .02, .62 + k * .36, turn=90 + h.rnd(-20, 20), roll=180):
                leaves(h, 0, 0, 0, .36, .55 + h.rnd(-.05, .12), tint=((1, 1, .8), (.8, .95, .6), (1.15, .75, .5), (1, .9, .4))[(k + int(y)) % 4])
    # What he mixes: a pot on its fire, a mortar, flat baskets in the sun
    with h.at(-2.9, 0, .55):
        h.round([(.5, -.1), (.46, .5), (.3, .52)], STONE.dyed(.8, .74, .7), 10, repeat=3)
        h.panel(-.2, .05, .2, .4, paint.BLAZE, .49, fit=True)
        h.round([(.26, .5), (.42, .66), (.42, .85), (.3, .98), (.36, 1.04), (.28, 1.02)], paint.COPPER, 11, repeat=1)
        h.disc(.3, .96, JUICE.of(tint=(.3, .42, .16)), 11)
        h.burst("fire", (0, .15, .5))
        h.burst("whitesmoke", (0, 1.05, 0))
    with h.at(-1.55, 0, .75):
        h.round([(.24, 0), (.16, .12), (.3, .45), (.22, .45), (.12, .2)], STONE, 9, repeat=2)
        h.log((.02, .2, 0), (.24, .85, .1), .045, WOOD, END, 6)
    for a, c, t in ((-3.3, 1.75, (1, .95, .5)), (-2.35, 1.85, (.55, .75, .35))):
        h.round_at((a, .02, c), [(.36, 0), (.46, .12), (.42, .12), (.38, .06)], paint.BAMBOO_WALL.of(fine=110), 11)
        with h.at(a, .07, c):
            h.disc(.4, 0, paint.CREAM.dyed(*t), 11)
    for a, c, q in ((-4.15, -.7, .8), (-3.7, -.35, .6)):
        jar(h, a, c, q)
    lantern(h, x - .4, 2.05, z + 2.4, .5, .5)
    return h


def great_temple():
    """A tower of three roofs on a high terrace, golden rings on its top."""
    h = House(85)
    z, low = -5.2, 1.1
    h.box((-4.6, -.3, z - 4.1), (4.6, low, z + 3.9), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
    f, b = z + 3.75, z - 3.95
    for p, q in (((-4.5, f), (-1.55, f)), ((1.55, f), (4.5, f)), ((4.5, f), (4.5, b)), ((4.5, b), (-4.5, b)), ((-4.5, b), (-4.5, f))):
        rail(h, p, q, low, .7, paint.RED_FRET, paint.RED_BEAM)
    # Three storeys, one within the other
    walls(h, 2.5, 2.5, low, 3.95, 0, z, [hole(2.5, 1.9, 2.25, low)], posts=(-1.45, 1.45), wood=paint.RED_BEAM)
    s = sides(2.5, 2.5, 0, z)
    with h.on(*s["f"]):
        gate(h, 2.5, 1.9, 2.25, low, paint.DRAGON_GATE, paint.RED_BEAM, two=True, steps=False)
        for a in (.55, 4.45):
            board(h, a - .42, low + .25, a + .42, 3.3, paint.CARVED)
    for k in "lrb":
        panes(h, s[k], (.95, 2.5, 4.05), low + .4, 3.3, 1.0, paint.PAPER_TALL)
    c = 3.25
    for a in (-c, -1.3, 1.3, c):
        for e in (-c, c):
            post(h, a, z + e, 4.0, low)
    for a in (-1, 1):
        for e in (-1.2, 1.2):
            post(h, a * c, z + e, 4.0, low)
        h.beam((-c - .2, 3.9, z + a * c), (c + .2, 3.9, z + a * c), .18, .26, paint.RED_BEAM, END)
        h.beam((a * c, 3.9, z - c - .2), (a * c, 3.9, z + c + .2), .18, .26, paint.RED_BEAM, END)
    gold = dict(roof=paint.ROOF_CRIMSON, tiles=paint.GILT)
    swept(h, c, c, 4.0, 6.7, 0, .85, .6, 0, z, deep=1.9, **gold)
    walls(h, 1.8, 1.8, 4.7, 6.5, 0, z, posts=(-.62, .62), wood=paint.RED_BEAM)
    for k, wall in sides(1.8, 1.8, 0, z).items():
        panes(h, wall, (.6, 1.8, 3.0), 5.2, 6.05, .9, paint.PAPER_TALL.of(top=paint.PAPER_TALL.top + 60))
    swept(h, 1.8, 1.8, 6.5, 8.9, 0, .85, .55, 0, z, **gold)
    walls(h, 1.1, 1.1, 7.1, 8.6, 0, z, wood=paint.RED_BEAM)
    for k, wall in sides(1.1, 1.1, 0, z).items():
        panes(h, wall, (1.1,), 7.6, 8.2, 1.3, paint.GEMS)
    swept(h, 1.1, 1.1, 8.6, 10.9, 0, .8, .5, 0, z, r=.17, **gold)
    with h.at(0, 10.75, z):
        h.round([(.34, 0), (.3, .2), (.12, .3), (.1, .5), (.32, .56), (.1, .64), (.09, .82), (.26, .87), (.08, .94), (.07, 1.1), (.2, 1.14), (.06, 1.2), (.14, 1.4), (0, 1.75)], paint.GILT, 9, repeat=2)
    # Steps, lamps and the bowls for incense
    n = 5
    for k in range(n):
        h.box((-1.35, -.3, z + 3.9), (1.35, low - low / n * (k + .15), f + .5 + .33 * k), paint.PALE_BLOCKS)
    for a in (-1, 1):
        h.box((a * 1.55 - .18, -.3, f - .15), (a * 1.55 + .18, low + .65, f + .3), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
        h.box((a * 1.55 - .18, -.3, f + .3), (a * 1.55 + .18, .55, f + 1.75), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
        stone_lamp(h, a * 1.55, f + 1.4, .85, .55)
        lantern(h, a * 2.3, 2.75, z + c + .35, .75, .6)
        with h.at(a * 3.35, 0, f + 1.25):
            for k in range(3):
                e = 2.1 * k + .4
                h.log((math.sin(e) * .5, -.1, math.cos(e) * .5), (math.sin(e) * .38, .5, math.cos(e) * .38), .09, paint.GILT, paint.GILT, 6)
            h.round([(.3, .38), (.62, .6), (.68, .9), (.55, 1.05), (.66, 1.16), (.54, 1.16), (.5, 1.0)], paint.GILT.dyed(.75, .72, .7), 12, repeat=3)
            h.disc(.56, 1.05, paint.CREAM.dyed(.6, .58, .55), 12)
            for k in range(3):
                h.log((-.15 + .15 * k, 1.0, .05 * k), (-.17 + .17 * k, 1.75, .04), .02, paint.RED_POST, paint.BLAZE, 4)
            h.burst("whitesmoke", (0, 1.75, 0))
    h.entry = [0, 0, f + 1.9]
    return h


def training():
    """The fighters' hall below black tiles; beside it sand, where they fight against wood and straw."""
    h = House(86)
    x, z = -1.2, -3.3
    w, d, low, top = 2.7, 1.9, .5, 3.3
    plinth(h, w, d + .9, low, x, z + .0)
    walls(h, w, d, low, top, x, z, [hole(3.9, 1.6, 2.2, low)], posts=(.15,), wood=paint.RED_BEAM)
    s = sides(w, d, x, z)
    with h.on(*s["f"]):
        gate(h, 3.9, 1.6, 2.2, low, paint.IRON_GATE, paint.RED_BEAM, two=True, out=1.08)
    panes(h, s["f"], (.65, 1.95), low + .35, 2.65, .95, paint.PAPER_TALL)
    for k in "lr":
        panes(h, s[k], (1.0, 2.8), 1.2, 2.6)
    panes(h, s["b"], (1.2, 4.2), 1.2, 2.6)
    f = z + d + .75
    for a in (x - w, x - .3, x + w):
        post(h, a, f, top + .1, low, .13)
    h.beam((x - w - .25, top, f), (x + w + .25, top, f), .18, .24, paint.RED_BEAM, END)
    swept(h, w, d + .38, top + .1, 6.3, 1.4, .8, .55, x, z + .38, paint.ROOF_BLACK, paint.CREST, deep=2.2)
    with h.on((x - w, f), (x + w, f)):
        board(h, w - .75, top - .72, w + .75, top - .1, paint.HALL_SIGN, -.02)
    # The sand within its border of wood
    l, r, b, e = 1.95, 5.3, -5.4, 1.1
    h.box((l, -.2, b), (r, .08, e), WOOD, top=SAND)
    for p, q in (((l, e), (r, e)), ((r, e), (r, b)), ((r, b), (l, b)), ((l, b), (l, e))):
        h.beam((p[0], .08, p[1]), (q[0], .08, q[1]), .2, .2, WOOD, END)
    dummy(h, 3.1, -.7, 10, spin=True)
    dummy(h, 4.35, -2.0, -25)
    target(h, 4.35, -4.6, -8)
    halberds(h, 2.6, -4.75, 14, 1.7, 5)
    # The drum, banners, armour
    gong(h, -3.35, .75, 22, .95)
    banner(h, -4.45, -.6, 4.9)
    banner(h, 5.15, .95, 4.4, 180)
    armour(h, 1.35, 1.0, -14, .95)
    for k, c in enumerate((-1.9, -1.45)):
        h.round_at((c, 0, .95 + .3 * k), [(.2, 0), (.24, .1), (.2, .32), (.12, .36), (.12, .42), (0, .44)], STEEL.dyed(.5, .5, .5), 8)
    return h


# Works

def cannon(h, x, z, turn=0.0, wheels=(0, 1), barrel=True, y=0.0):
    """Of bronze on a carriage; without its barrel or a wheel while they build it."""
    with h.at(x, y, z, turn=turn):
        for s in (-1, 1):
            h.beam((s * .3, .95, .55), (s * .34, .12, -1.75), .16, .34, RED, END)
        for c, a in ((-.2, .72), (-1.15, .36)):
            h.beam((-.34, a, c), (.34, a, c), .18, .16, WOOD, END)
        h.log((-.95, .68, .18), (.95, .68, .18), .075, paint.IRON, paint.IRON, 7)
        for k, s in enumerate((-1, 1)):
            if k in wheels:
                h.wheel(s * .78, .68, .18, .68, turn=90 * s, wood=WOOD, spokes=8)
        if barrel:
            with h.at(0, .98, -.55, lean=78):
                bronze = paint.GILT.dyed(.72, .66, .6)
                h.round([(0, -.22), (.1, -.18), (.1, -.08), (.3, 0), (.33, .12), (.29, .2), (.28, .62), (.33, .66), (.33, .74), (.26, .8), (.22, 1.6), (.29, 1.7), (.3, 1.86), (.16, 1.86), (.15, 1.5)], bronze, 11, repeat=2)
                h.disc(.16, 1.7, paint.GLOOM.dyed(.2, .2, .2), 8)
                h.round([(.27, 1.05), (.27, 1.13)], RED, 11, repeat=2)


def powder_mill():
    """Thick walls of rubble; a hammer stamps coal and sulphur, rockets and kegs stand ready."""
    h = House(87)
    x, z = -1.3, -3.2
    low = .3
    plinth(h, 2.2, 1.8, low, x, z)
    walls(h, 2.2, 1.8, low, 2.75, x, z, [hole(3.5, 1.3, 2.05, low)], paint_=paint.RUBBLE, frieze=None, posts=(), rail=None)
    s = sides(2.2, 1.8, x, z)
    with h.on(*s["f"]):
        gate(h, 3.5, 1.3, 2.05, low, paint.PLAIN_DOOR, out=.18)
        board(h, .75, 1.2, 1.95, 2.1, paint.BARS.of(right=88, top=246))
    for k in "lrb":
        panes(h, s[k], (1.8,), 1.3, 2.1, .9, paint.BARS.of(right=66, top=256))
    swept(h, 2.2, 1.8, 2.75, 5.0, 1.0, .75, .42, x, z, paint.ROOF_PLUM)
    # A thick chimney at its left side
    h.box((-4.45, -.3, -4.6), (-3.45, 3.0, -3.4), paint.RUBBLE)
    h.box((-4.3, 3.0, -4.45), (-3.6, 5.1, -3.55), paint.RUBBLE)
    h.box((-4.42, 5.1, -4.57), (-3.48, 5.3, -3.43), STONE, top=paint.GLOOM.dyed(.3, .3, .3))
    h.burst("smoke", (-3.95, 5.4, -4.0))
    # The hammer below its own roof
    px, pz = 3.15, -2.6
    h.box((px - 1.8, -.3, pz - 1.6), (px + 1.8, .18, pz + 1.6), paint.RUBBLE, top=paint.PALE_BLOCKS)
    pavilion(h, px, pz, 1.6, 1.4, 2.85, 4.75, paint.ROOF_PLUM, red=False)
    with h.at(px, .18, pz):
        h.round([(.52, 0), (.42, .16), (.58, .62), (.44, .62), (.3, .3)], STONE, 11, repeat=3)
        h.disc(.42, .5, paint.LUMPS.dyed(1.2, 1.2, 1.3), 11)
        for s_ in (-1, 1):
            h.beam((.95, 0, s_ * .28), (.95, 1.25, s_ * .28), .15, .15, WOOD, END)
        with h.moving("work", "swing", (.95, 1.05, 0), (0, 0, 1), 9, .9):
            h.log((.95, 1.05, -.42), (.95, 1.05, .42), .06, paint.IRON, paint.IRON, 6)
            h.beam((-.25, 1.22, 0), (1.5, .98, 0), .2, .2, WOOD, END)
            h.log((0, 1.45, 0), (0, .62, 0), .13, paint.GREY_WOOD, END, 8)
            h.round_at((0, .52, 0), [(.12, 0), (.16, .04), (.16, .2)], paint.IRON, 8)
    # Rockets in their stand
    with h.at(1.75, 0, .95, turn=-12):
        for a in (-.75, .75):
            h.beam((a, -.1, 0), (a, 1.0, 0), .1, .1, WOOD, END)
        h.beam((-.85, .95, 0), (.85, .95, 0), .1, .1, WOOD, END)
        for k in range(6):
            a = -.6 + k * .24
            h.log((a, .02, .22), (a, 1.25, -.05), .022, paint.BAMBOO, paint.GREEN_WOOD, 4)
            with h.at(a, 1.0, .02, lean=-12):
                h.round([(.08, 0), (.08, .55)], RED if k % 2 else paint.LANTERN, 7, repeat=1)
                h.round([(.11, .55), (0, .8)], paint.GILT, 7, repeat=1)
    # Kegs with a red paper each, sulphur, coal
    def keg(a, c, y=0.0, r=.38, high=.85, turn=0.0):
        h.barrel(a, c, r, high, y, wood=paint.BANDED)
        with h.at(a, y + high * .5, c, turn=turn):
            q = r * 1.12
            h.flat([(0, -.24), (.24, 0), (0, .24), (-.24, 0)], paint.LANTERN, (0, 0, q), solid=False)
    for a, c, y, t in ((3.4, .75, 0, -10), (4.25, .6, 0, 20), (3.85, 1.45, 0, 0), (3.85, .85, .86, 5)):
        keg(a, c, y, turn=t)
    for a, c, what in ((-1.75, -.2, SULPHUR), (-2.65, .05, paint.LUMPS), (-2.15, .75, paint.CREAM)):
        basket(h, a, c, .44, .5, what)
        if what is paint.LUMPS:
            for k in range(4):
                h.stone(a + math.cos(k * 1.6) * .2, .47, c + math.sin(k * 1.6) * .2, .16, paint.LUMPS.dyed(1.5, 1.5, 1.6), seed=k)
        else:
            h.ball(a, .4, c, .32, what, 8, 4, .7)
    # A wall that catches what may fly about
    h.box((-4.5, -.3, -1.2), (-3.6, 1.0, -.7), paint.RUBBLE)
    jar(h, -3.9, .5, .8, cover=False)
    return h


def works():
    """A shed for the smiths and a high open hall, in which they put a cannon on its wheels."""
    h = House(88)
    x, z = -1.7, -3.4
    low = .35
    plinth(h, 2.3, 1.9, low, x, z)
    walls(h, 2.3, 1.9, low, 3.0, x, z, [hole(4.0 - .05, 1.15, 2.05, low)], posts=(-.35, .95), frieze=paint.FRIEZE_LINE.of(fine=100))
    s = sides(2.3, 1.9, x, z)
    with h.on(*s["f"]):
        gate(h, 3.95, 1.15, 2.05, low, paint.PLAIN_DOOR, out=.18)
        board(h, .3, 1.05, 1.75, 2.3, paint.BARS.of(right=110))
        board(h, 2.05, .9, 3.15, 2.3, paint.REPAIR_SIGN.of(top=paint.REPAIR_SIGN.top), .02)
    for k in "lb":
        panes(h, s[k], (1.1, 2.8), 1.05, 2.35)
    swept(h, 2.3, 1.9, 3.0, 5.7, 1.1, .8, .5, x, z, paint.ROOF_BROWN)
    h.box((-4.35, 2.6, -4.9), (-3.65, 5.6, -4.2), paint.RUBBLE)
    h.box((-4.47, 5.6, -5.02), (-3.53, 5.8, -4.08), STONE, top=paint.GLOOM.dyed(.3, .3, .3))
    h.burst("smoke", (-4.0, 5.9, -4.55))
    # The hall
    px, pz = 3.0, -3.6
    h.box((px - 2.3, -.3, pz - 2.3), (px + 2.3, .16, pz + 2.3), paint.RUBBLE, top=paint.PALE_BLOCKS)
    pavilion(h, px, pz, 2.05, 2.0, 3.7, 6.4, paint.ROOF_BROWN, red=True, over=.7, rise=.45, half=.6)
    for a, b in (((px + 2.05, pz - 2.0), (px - 2.05, pz - 2.0)),):
        h.wall(a, b, 1.5, paint.UPRIGHT, .16)
        h.wall(b, a, 1.5, paint.UPRIGHT.dyed(.7, .66, .62), .16)
        h.beam((a[0], 1.52, a[1]), (b[0], 1.52, b[1]), .16, .12, WOOD, END)
    cannon(h, px - .1, pz + .35, 12, (0,), False, .16)
    # Its barrel hangs from the roof on a tackle
    with h.at(px - .1, 1.9, pz - .1, turn=12):
        h.string((0, 1.7, 0), (0, .45, -.45), .06, paint.ROPE)
        h.string((0, 1.7, 0), (0, .45, .6), .06, paint.ROPE)
        with h.at(0, .2, -.9, lean=86):
            bronze = paint.GILT.dyed(.72, .66, .6)
            h.round([(0, -.22), (.1, -.18), (.1, -.08), (.3, 0), (.33, .12), (.29, .2), (.28, .62), (.33, .7), (.26, .8), (.22, 1.6), (.29, 1.7), (.3, 1.86), (.16, 1.86), (.15, 1.5)], bronze, 11, repeat=2)
            h.disc(.16, 1.7, paint.GLOOM.dyed(.2, .2, .2), 8)
    h.wheel(px + 1.55, .82, pz + .9, .66, turn=62, lean=-10, wood=WOOD, spokes=8)
    # One is ready
    cannon(h, 2.6, .85, -24)
    for a, b, c in ((4.35, .2, 0), (4.85, .2, 0), (4.6, .2, -.42), (4.6, .56, -.14)):
        h.ball(a, b, c + .75, .24, STEEL.dyed(.45, .45, .5), 8, 5)
    # Timber and an anvil
    for row, n in ((0, 4), (1, 3), (2, 2)):
        for k in range(n):
            e, q = .2 + row * .34, -.35 + (k - (n - 1) / 2) * .4
            h.log((-4.7, e, q), (-2.2 - h.rnd(0, .2), e, q), .195, paint.GREY_WOOD, END, 7)
    with h.at(-1.55, 0, 1.0):
        h.log((0, -.1, 0), (0, .5, 0), .3, paint.GREY_WOOD, END, 9)
        h.box((-.12, .5, -.2), (.12, .62, .2), paint.IRON)
        h.box((-.17, .62, -.42), (.17, .82, .34), paint.IRON)
        h.log((-.05, .84, -.1), (.55, .92, .2), .035, WOOD, END, 5)
        h.box((-.18, .82, -.18), (.08, 1.0, -.02), STEEL.dyed(.6, .6, .6))
    for k in range(3):
        h.box((-3.95 + .05 * k, .02 + .1 * k, 1.1), (-2.35 - .08 * k, .1 + .1 * k, 1.75 - .05 * k), paint.FAIR_BOARDS)
    return h


# By the words of the 3D view
HOUSES = {
    "small-residence": cottage, "residence": house, "large-residence": courtyard, "healer": healer, "large-temple": great_temple,
    "training": training, "ammo-maker": powder_mill, "vehicle-hall": works,
}
