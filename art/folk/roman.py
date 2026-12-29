# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Houses that the Romans of The Settlers II - 10th Anniversary lack, built the way its own ones are.

Their door is at x = 0 and the house stands behind it; whoever comes, comes from the front."""
import math
import numpy as np
from kit import House, unit
import paint

STONE = paint.PLASTER.dyed(.98, .98, 1.0)


def walls(h, w, d, eaves, x=0.0, z=0.0, holes=(), left=(), right=(), behind=(), paint_=paint.PLASTER, band=paint.BAND, low=-.3, foot=0.0, peaks=(None, None, None, None), sides="frbl"):
    """Four walls around x and z, `w` and `d` half as wide and deep; below them the painted band. `peaks`: the gables' tops: front, right, back, left."""
    corner = [(x - w, z + d), (x + w, z + d), (x + w, z - d), (x - w, z - d)]
    top = foot + (band.high if band else 0)
    for k, (side, gaps) in enumerate(zip("frbl", (holes, right, behind, left))):
        if side not in sides:
            continue
        a, b = corner[k], corner[(k + 1) % 4]
        if band:
            h.wall(a, b, top, band, foot, gaps, start=(h.rnd(0, .3), 0))
            if low < foot:
                h.wall(a, b, foot, paint.COBBLES, low, gaps)
        h.wall(a, b, eaves, paint_, top if band else low, gaps, peaks[k])


def cap(h, a, b, drop, wide=.34, paint_=paint.RIDGE, lift=.1):
    """A row of round tiles over an edge from `a` to `b`; `drop`: how much the roof falls beside it for each unit."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    along = unit(b - a)
    long = np.linalg.norm(b - a)
    n = max(1, round(long / paint_.wide * 2))
    drops = np.broadcast_to(drop, 2)
    for s, fall in zip((1, -1), drops):
        out = unit(np.cross(along, (0, 1, 0))) * s * wide - np.array([0, wide * fall, 0])
        for k in range(n):
            p, q = a + (b - a) * k / n + (0, lift, 0), a + (b - a) * (k + 1) / n + (0, lift, 0)
            u0, u1 = (0, .5) if k % 2 == 0 else (.5, 1)
            middle, edge = .55, (.0 if s > 0 else 1.0)
            points = [p + out, q + out, q, p]
            uv = [paint_.at(u0, edge), paint_.at(u1, edge), paint_.at(u1, middle), paint_.at(u0, middle)]
            if s < 0:
                points, uv = points[::-1], uv[::-1]
            n0 = unit(np.cross(points[1] - points[0], points[2] - points[0]))
            up = unit(n0 + np.array([0, .6, 0]))
            low = unit(n0 - np.array([0, .2, 0]))
            h.face(points, uv, paint_.picture, paint_.tint, [low, low, up, up] if s > 0 else [up, up, low, low])


def gabled(h, l, r, half, eaves, ridge, z=0.0, over=.45, ends=(.35, .35), paint_=paint.TILES, thick=.2, back=None, along="x", x=0.0, board=paint.PLASTER, sides=(1, 1), crest=paint.RIDGE):
    """A roof of tiles along x from `l` to `r` (or along z when so told, from `l` behind to `r` in front, around `x`)."""
    def place():
        # Along z: what is right in the drawing goes to the front
        return h.at(0, 0, z) if along == "x" else h.at(x, 0, 0, turn=-90)
    with place():
        l, r = l - ends[0], r + ends[1]
        for s, reach in ((1, half), (-1, back or half)):
            if not sides[0 if s > 0 else 1]:
                continue
            steep = (ridge - eaves) / reach
            far = reach + over
            low = ridge - steep * far
            long = math.hypot(far, ridge - low)
            right = np.array([s, 0, 0], float)
            up = np.array([0, ridge - low, -s * far])
            o = np.array([l if s > 0 else r, low, s * far])
            h.flat([(0, 0), (r - l, 0), (r - l, long), (0, long)], paint_, o, right, up, start=(0, 0))
            # The tiles' ends, the board below them and what one sees from below
            n = np.cross(right, unit(up))
            h.flat([(0, 0), (r - l, 0), (r - l, thick), (0, thick)], paint_.of(top=paint_.bottom - thick * paint_.fine).dyed(.8, .75, .7), o - (0, thick, 0), right, start=(0, 0))
            under = o - n * .02 - np.array([0, thick, 0])
            h.flat([(0, 0), (long, 0), (long, r - l), (0, r - l)], paint.DARK_ALONG.dyed(.7, .7, .7), under, up, right)
            for end, out in ((l, -1), (r, 1)):
                a, b = np.array([end, low - thick * .4, s * far]), np.array([end, ridge - thick * .4, 0])
                h.beam(a, b, .2, .26, board, board, up=(0, 1, 0))
        cap(h, (l, ridge, 0), (r, ridge, 0), ((ridge - eaves) / half, (ridge - eaves) / (back or half)), paint_=crest)


def hipped(h, w, d, eaves, ridge, half=0.0, x=0.0, z=0.0, over=.45, paint_=paint.TILES, thick=.2, caps=True, crest=paint.RIDGE):
    """Rises from all four sides to a ridge `half` long to each side along x (a point when 0)."""
    with h.at(x, 0, z):
        steep = (ridge - eaves) / d
        low = ridge - steep * (d + over)
        ow, od = half + (w - half) * (d + over) / d, d + over
        for right, out, a, o, top in (((1, 0, 0), (0, 0, 1), ow, od, half), ((-1, 0, 0), (0, 0, -1), ow, od, half),
                                      ((0, 0, 1), (-1, 0, 0), od, ow, 0), ((0, 0, -1), (1, 0, 0), od, ow, 0)):
            right, out = np.array(right, float), np.array(out, float)
            up = np.array([0, ridge - low, 0]) - out * (od if abs(out[2]) else ow - half)
            long = np.linalg.norm(up)
            points = [(0, 0), (2 * a, 0)] + ([(a + top, long), (a - top, long)] if top else [(a, long)])
            base = out * o + (0, low, 0) - right * a
            h.flat(points, paint_, base, right, up, start=(0, 0))
            h.flat([(0, 0), (2 * a, 0), (2 * a, thick), (0, thick)], paint_.of(top=paint_.bottom - thick * paint_.fine).dyed(.8, .75, .7), base - (0, thick, 0), right, start=(0, 0))
        h.flat([(-ow, -od), (ow, -od), (ow, od), (-ow, od)], paint.DARK_ALONG.dyed(.6, .6, .6), (0, low - thick, 0), (1, 0, 0), (0, 0, 1), solid=False)
        if caps:
            for sx in (-1, 1):
                for sz in (-1, 1):
                    cap(h, (sx * ow, low, sz * od), (sx * half, ridge, 0), .55, .3, crest)
            if half:
                cap(h, (-half - .1, ridge, 0), (half + .1, ridge, 0), steep, paint_=crest)


def pediment(h, l, r, y, relief, z=0.0, deep=.4, side=STONE):
    """A gable of stone with its relief, upright on the wall; returns its height."""
    picture, corners = relief
    (x0, y0), (x1, _) = corners[0], corners[1]
    k = (r - l) / (x1 - x0)
    p = [(l + (a - x0) * k, y + (y0 - b) * k) for a, b in corners]
    h.face([(a, b, z) for a, b in p], corners, picture)
    h.flat([(-a, b) for a, b in p[::-1]], side, (0, 0, z - deep), (-1, 0, 0))
    for (a, b), (c, e) in zip(p[1:], p[2:] + p[:1]):
        d = np.array([c - a, e - b, 0])
        h.flat([(0, 0), (deep, 0), (deep, np.linalg.norm(d)), (0, np.linalg.norm(d))], side, (a, b, z), (0, 0, -1), d)
    return max(b for _, b in p) - y


def column(h, x, z, high, r=.3, y=0.0, shaft=paint.GROOVES, sides=10):
    with h.at(x, y, z):
        h.box((-r * 1.35, 0, -r * 1.35), (r * 1.35, .16, r * 1.35), STONE)
        h.round([(r * 1.25, .16), (r * 1.25, .24), (r, .34), (r * .86, high - .42), (r * 1.0, high - .36)], shaft, sides, repeat=2)
        for turn in (0, 90, 180, 270):
            with h.at(turn=turn):
                h.panel(-r * 1.45, high - .42, r * 1.45, high - .1, paint.SCROLL, r * 1.12, fit=True)
        h.box((-r * 1.4, high - .12, -r * 1.4), (r * 1.4, high, r * 1.4), STONE)


def arched(h, middle, wide=1.2, high=2.1, low=0.0, stone=STONE, deep=.5, opens=True, thick=.22, step=True):
    """A round-headed door in the wall one works on; its hole is `gap(…)` with the same numbers."""
    picture, l, t, r, b, rise = paint.ARCH_DOOR
    k = high / (b - t)
    a = np.linspace(0, math.pi, 9)
    arch = [(math.cos(q) * wide / 2, high - rise * k + math.sin(q) * rise * k) for q in a]
    outline = [(-wide / 2, 0), (wide / 2, 0)] + arch
    uv = [(l + (p[0] / wide + .5) * (r - l), b - p[1] / k) for p in outline]
    h.hollow(middle - wide / 2, low, middle + wide / 2, low + high, .8)
    with h.moving("door", "swing", (middle - wide / 2, low, -.14), (0, 1, 0), 100, .5):
        h.face([(middle + p[0], low + p[1], -.14) for p in outline], uv, picture)
        h.face([(middle + p[0], low + p[1], -.2) for p in outline[::-1]], uv[::-1], picture)
    # The arch: what the hole takes too much, and stones around it
    line = [(-wide / 2, 0)] + arch[::-1] + [(wide / 2, 0)]
    outer = [(p[0] + n[0] * thick, p[1] + n[1] * thick) for p, n in zip(line, [(-1, 0)] + [(-math.cos(q), math.sin(q)) for q in a] + [(1, 0)])]
    for i in range(len(line) - 1):
        p, q, o, s = line[i], line[i + 1], outer[i + 1], outer[i]
        c = stone.of(fine=stone.fine)
        long = math.dist(p, q)
        box = [(0, 0), (min(long / c.wide, 1), 0), (min(long / c.wide, 1), thick / c.high), (0, thick / c.high)]
        shade = tuple(v * (.9 if i % 2 else 1) for v in c.tint)
        h.face([(middle + v[0], low + v[1], .1) for v in (q, p, s, o)][::-1], [c.at(*v) for v in box], c.picture, shade)
        h.face([(middle + p[0], low + p[1], .1), (middle + q[0], low + q[1], .1), (middle + q[0], low + q[1], -.14), (middle + p[0], low + p[1], -.14)], [c.at(*v) for v in box], c.picture, tuple(.8 * v for v in shade))
        h.face([(middle + s[0], low + s[1], 0), (middle + o[0], low + o[1], 0), (middle + o[0], low + o[1], .1), (middle + s[0], low + s[1], .1)], [c.at(*v) for v in box], c.picture, shade)
    for s in (-1, 1):
        side = [v for v in arch if v[0] * s >= -1e-6]
        corner = (s * wide / 2, high)
        for p, q in zip(side, side[1:]):
            t3 = [(middle + v[0], low + v[1], .015) for v in (corner, p, q)]
            if np.cross(np.subtract(t3[1], t3[0]), np.subtract(t3[2], t3[0]))[2] < 0:
                t3 = t3[::-1]
            h.face(t3, [stone.at(.5 + (v[0] - middle) / stone.wide, (v[1] - low) / stone.high) for v in t3], stone.picture, stone.tint)
    if step:
        h.box((middle - wide / 2 - .25, low - .3, 0), (middle + wide / 2 + .25, low + .06, .5), paint.FLAGS)
    h.entry = h.world((middle, low, .5)).tolist()


def lattice(h, x, y, wide=.55, high=None, stone=STONE):
    """A narrow window with a grate, in a frame of stone."""
    high = high or wide * 1.75
    l, r, t = x - wide / 2, x + wide / 2, y + high
    h.panel(l, y, r, t, paint.LATTICE, .03, fit=True)
    e = .11
    h.box((l - e, y - e, 0), (l, t, .1), stone)
    h.box((r, y - e, 0), (r + e, t, .1), stone)
    h.box((l - e * 1.8, y - e * 1.5, 0), (r + e * 1.8, y, .16), stone)
    h.beam((l - e * 1.4, t - .02, .06), (x, t + wide * .32, .06), .14, .14, stone, stone)
    h.beam((x, t + wide * .32, .06), (r + e * 1.4, t - .02, .06), .14, .14, stone, stone)
    h.face([(l, t, .04), (r, t, .04), (x, t + wide * .32, .04)], [stone.at(0, 0), stone.at(.3, 0), stone.at(.15, .1)], stone.picture, tuple(.6 * v for v in stone.tint))


def cornice(h, w, d, y, x=0.0, z=0.0, high=.22, out=.16, paint_=STONE):
    h.box((x - w - out, y, z - d - out), (x + w + out, y + high, z + d + out), paint_)
    h.box((x - w - out * .5, y - high * .7, z - d - out * .5), (x + w + out * .5, y, z + d + out * .5), paint_.dyed(.9, .9, .9))


def chimney(h, x, y, z, high, wide=.9, paint_=paint.PALE):
    a = wide / 2
    h.box((x - a, y, z - a), (x + a, y + high, z + a), paint_)
    h.box((x - a - .14, y + high - .35, z - a - .14), (x + a + .14, y + high - .1, z + a + .14), paint_)
    h.box((x - a * .7, y + high - .1, z - a * .7), (x + a * .7, y + high + .12, z + a * .7), paint_, top=paint.HOLLOW.dyed(.3, .3, .3))
    h.burst("smoke", (x, y + high + .2, z))


def vine(h, x, y, z, wide, high, turn=0.0, lean=0.0, tint=(1, 1, 1), both=True):
    """Leaves with holes between them."""
    a = paint.LEAVES
    with h.at(x, y, z, turn=turn, lean=lean):
        p = [(-wide / 2, 0, 0), (wide / 2, 0, 0), (wide / 2, high, 0), (-wide / 2, high, 0)]
        uv = [a.at(0, 0), a.at(1, 0), a.at(1, 1), a.at(0, 1)]
        up = np.tile(unit((0, .5, .8)), (4, 1))
        h.face(p, uv, a.picture, tint, up, solid=False)
        if both:
            h.face(p[::-1], uv[::-1], a.picture, tuple(.8 * t for t in tint), up * (1, 1, -1), solid=False)


def grapes(h, x, y, z, size=.2, tint=(.2, .07, .26)):
    b = paint.PLASTER.dyed(*tint)
    for dx, dy, r in ((-.45, 0, .62), (.45, -.05, .62), (.05, -.8, .6), (0, -1.5, .42)):
        h.ball(x + dx * size, y + dy * size, z + (.3 if dx < .1 else 0) * size, r * size, b, 5, 3)


def amphora(h, x, z, y=0.0, size=1.0, tint=(.86, .5, .34), lying=None):
    c = paint.PLASTER.dyed(*tint)
    with h.at(x, y + (.3 * size if lying is not None else 0), z, turn=lying or 0, lean=90 if lying is not None else 0, size=size):
        h.round([(.1, 0), (.3, .35), (.34, .7), (.26, 1.0), (.1, 1.18), (.1, 1.36), (.16, 1.44)], c, 9, repeat=2)
        h.disc(.13, 1.42, paint.HOLLOW.dyed(.4, .3, .3), 8)
        for s in (-1, 1):
            h.beam((s * .1, 1.34, 0), (s * .26, 1.26, 0), .06, .06, c)
            h.beam((s * .26, 1.28, 0), (s * .27, .96, 0), .06, .06, c)


def temple():
    h = House(31)
    w, d = 3.7, 3.6
    # Three steps all around, then the hall and before it four columns
    back = -8.6
    for k in range(3):
        o = .9 - k * .3
        h.box((-w - .6 - o, -.3 if k == 0 else .17 * k, back - .2 - o), (w + .6 + o, .17 * (k + 1), .9 + o), paint.FLAGS if k < 2 else paint.MARBLE, ends=paint.FLAGS, top=paint.FLAGS if k < 2 else paint.MARBLE)
    y, eaves = .51, 5.0
    with h.at(0, y, 0):
        walls(h, 3.4, 2.9, eaves - .5, 0, -5.4, holes=[h.gap(3.4, 1.5, 2.7)], low=0)
        for s in (-1, 1):
            for z in (-2.55, -4.45, -6.35, -8.25):
                h.box((s * 3.42 - .3, 0, z - .28), (s * 3.42 + .3, eaves - .5, z + .28), paint.PILASTER.of(fine=48), ends=paint.PILASTER.of(fine=48))
            with h.on((3.4, -2.5) if s > 0 else (-3.4, -8.3), (3.4, -8.3) if s > 0 else (-3.4, -2.5)):
                for x in (1.0, 2.9, 4.8):
                    lattice(h, x, 2.1)
            with h.on((-3.4, -2.5), (3.4, -2.5)):
                h.panel(3.4 + s * 2.1 - .65, 1.75, 3.4 + s * 2.1 + .65, 3.3, paint.ARCADE.of(left=2, right=66, top=244), .03, fit=True)
        with h.on((-3.4, -2.5), (3.4, -2.5)):
            arched(h, 3.4, 1.5, 2.7, step=False)
        for x in (-3.3, -1.25, 1.25, 3.3):
            column(h, x, .2, eaves - .5, .36)
        # The beam they carry
        for s in (-1, 1):
            h.box((s * 3.42 - .34, eaves - .5, back + .1), (s * 3.42 + .34, eaves, .55), paint.WAVES.of(fine=92), ends=paint.WAVES.of(fine=92))
        h.box((-3.76, eaves - .5, -.15), (3.76, eaves, .57), paint.WAVES.of(fine=92))
        h.box((-3.76, eaves - .5, back + .1), (3.76, eaves, back + .6), STONE)
        h.box((-3.95, eaves, back - .05), (3.95, eaves + .16, .72), STONE)
        high = pediment(h, -4.0, 4.0, eaves + .16, paint.SHIELD, .7, .45)
        peak = eaves + .16 + high
        low = eaves + .16 + high * 32 / 131
        gabled(h, back, .3, 3.95, eaves + .3, peak - .3, along="z", ends=(.1, 0), over=.3)
        h.face([(3.95, eaves + .1, back), (-3.95, eaves + .1, back), (0, peak - .35, back)], [STONE.at(0, 0), STONE.at(1, 0), STONE.at(.5, .8)], STONE.picture, STONE.tint)
        for x, t in ((-3.75, low + .1), (0, peak), (3.75, low + .1)):
            h.round_at((x, t - .1, .48), [(.14, 0), (.2, .25), (.3, .5), (.12, .62), (.2, .72), (0, .95)], paint.IRON.dyed(1, .8, .35), 8)
    # The altar and what one brings
    with h.at(-3.0, 0, 3.3):
        h.box((-.62, -.2, -.5), (.62, .2, .5), paint.MARBLE)
        h.box((-.48, .2, -.38), (.48, 1.0, .38), paint.SLAB.of(fine=140))
        h.box((-.6, 1.0, -.48), (.6, 1.18, .48), paint.MARBLE)
        h.round([(.3, 1.18), (.42, 1.36), (.36, 1.36), (.25, 1.26)], paint.IRON, 9)
        h.disc(.34, 1.3, paint.FIRE.of(bottom=110), 8)
        h.burst("fire", (0, 1.4, 0))
    amphora(h, 2.7, 3.1)
    amphora(h, 3.35, 2.8, size=1.1)
    amphora(h, 3.2, 3.6, size=.9)
    h.entry = [0, .5, 1.9]
    return h


def vineyard():
    """A villa with vines on a trellis beside it and the vat where the grapes are trodden."""
    h = House(32)
    # The house: two floors to the left, a lower wing to the right, a porch before the door
    walls(h, 2.5, 2.3, 5.4, -.4, -3.0, holes=[h.gap(2.9, 1.25, 2.2)], peaks=(None, 7.15, None, 7.15))
    gabled(h, -2.9, 2.1, 2.3, 5.4, 7.2, z=-3.0)
    with h.on((-2.9, -.7), (2.1, -.7)):
        arched(h, 2.9, 1.25, 2.2)
        lattice(h, .95, 3.6)
        lattice(h, 2.9, 3.75)
        lattice(h, 4.2, 3.6)
        h.panel(.45, 1.35, 1.45, 2.4, paint.WOOD_WINDOW, .04, fit=True)
    with h.on((-2.9, -5.3), (-2.9, -.7)):
        lattice(h, 1.2, 3.6)
        lattice(h, 3.4, 3.6)
        h.panel(1.8, 1.35, 2.8, 2.4, paint.WOOD_WINDOW, .04, fit=True)
    with h.on((2.1, -5.3), (-2.9, -5.3)):
        for x in (1.0, 2.5, 4.0):
            lattice(h, x, 3.5)
    chimney(h, -1.9, 5.6, -3.9, 2.4, .8)
    walls(h, 1.6, 1.9, 3.1, 3.7, -3.4, sides="frb")
    gabled(h, 2.1, 5.3, 1.9, 3.1, 4.6, z=-3.4, ends=(0, .35))
    h.face([(5.3, 3.1, -1.5), (5.3, 3.1, -5.3), (5.3, 4.5, -3.4)], [STONE.at(0, 0), STONE.at(1, 0), STONE.at(.5, .7)], STONE.picture, STONE.tint)
    with h.on((2.1, -1.5), (5.3, -1.5)):
        h.panel(.9, 1.35, 1.9, 2.4, paint.WOOD_WINDOW, .04, fit=True)
    with h.on((5.3, -1.5), (5.3, -5.3)):
        lattice(h, 1.9, 1.7, .6)
    # The porch
    for s in (-1, 1):
        column(h, s * 1.15, .95, 2.5, .2)
    h.box((-1.4, 2.5, -.7), (1.4, 2.72, 1.2), STONE)
    high = pediment(h, -1.55, 1.55, 2.72, paint.VASES, 1.25, .25)
    gabled(h, -.7, 1.0, 1.4, 2.78, 2.72 + high - .1, along="z", ends=(0, 0), over=.2)
    h.box((-1.5, -.3, -.7), (1.5, .08, 1.35), paint.FLAGS)
    # The trellis: posts, beams across, leaves on top and grapes below them
    wood = paint.TIMBER.dyed(.9, .85, .8)
    for x in (-5.7, -3.9):
        for z in (-4.6, -2.2, .2, 2.4):
            h.beam((x, -.3, z), (x, 2.75, z), .2, .2, wood, closed=False)
            vine(h, x + .02, 0, z + .12, .9, 1.9 + h.rnd(0, .6), turn=h.rnd(-40, 40))
        h.beam((x, 2.85, -5.0), (x, 2.85, 2.8), .18, .2, wood)
    for z in np.linspace(-4.8, 2.6, 9):
        h.beam((-6.1, 3.02, z), (-3.5, 3.02, z + h.rnd(-.06, .06)), .12, .14, wood)
    for k, z in enumerate((-4.0, -2.3, -.6, 1.1)):
        for x in (-5.4, -4.2):
            vine(h, x + h.rnd(-.15, .15), 3.12 + h.rnd(0, .16), z + 1.5 + h.rnd(-.1, .1), 1.9, 2.1, lean=-86 + h.rnd(-6, 4), turn=h.rnd(-14, 14), tint=(1, 1, .9) if k % 2 else (.86, .95, .8))
    for x, z in ((-5.5, 2.75), (-4.7, 2.75), (-4.0, 2.75), (-5.6, .6), (-4.1, -1.2), (-3.45, 1.4), (-3.45, -.4), (-3.45, -2.4)):
        grapes(h, x, 2.6, z, .24)
    for x in (-5.4, -4.2):
        vine(h, x, 1.75, 2.86, 1.7, 1.35, both=False)
    for z in (1.6, -.4):
        vine(h, -6.15, 1.75, z, 1.8, 1.35, turn=-90, both=False)
        vine(h, -3.45, 1.75, z, 1.8, 1.35, turn=90, both=False)
    # The vat with its grapes
    with h.at(3.6, 0, .9):
        h.round([(1.15, -.2), (1.25, .85)], paint.PLANK_GATE.of(fine=90), 14, repeat=4)
        h.round([(1.25, .85), (1.1, .85), (1.08, .6)], paint.LOG_END.of(fine=200), 14, repeat=4)
        h.disc(1.09, .66, paint.PLASTER.dyed(.2, .05, .2), 14)
        for hoop in (.18, .62):
            h.round([(1.2 + .06 * hoop, hoop - .05), (1.21 + .06 * hoop, hoop + .05)], paint.IRON, 14, repeat=4)
        for k in range(9):
            a, r = k * 2.4, .25 + .08 * k
            grapes(h, math.cos(a) * r, .78, math.sin(a) * r, .24, (.24, .08, .3) if k % 3 else (.36, .45, .12))
    for x, z, t in ((5.2, .2, 0), (5.35, 1.35, 30)):
        with h.at(x, 0, z, turn=t):
            h.round([(.34, 0), (.46, .55)], paint.BALE.of(fine=150), 9, repeat=2)
            h.disc(.44, .46, paint.PLASTER.dyed(.2, .06, .22), 9)
            for k in range(4):
                grapes(h, math.cos(k * 1.7) * .22, .62, math.sin(k * 1.7) * .22, .17)
    amphora(h, 2.0, .3, size=.9)
    h.entry = [0, 0, .9]
    return h


def winery():
    """The press stands in an open shed beside the cellar; its barrels lie before it."""
    h = House(33)
    walls(h, 2.4, 2.2, 4.9, -.7, -2.3, holes=[h.gap(3.1, 1.3, 2.3)])
    hipped(h, 2.4, 2.2, 4.9, 7.0, .5, -.7, -2.3, over=.5)
    cornice(h, 2.4, 2.2, 4.12, -.7, -2.3)
    with h.on((-3.1, -.1), (1.7, -.1)):
        arched(h, 3.1, 1.3, 2.3)
        lattice(h, 1.0, 3.0)
        lattice(h, 3.1, 3.1)
        # Its sign: a barrel's end
        with h.at(1.05, 1.75, .06, lean=90):
            h.round([(.62, 0), (.56, .28)], paint.PLANK_GATE.of(fine=110), 12, repeat=3)
            h.disc(.56, .26, paint.PLANK_ENDS, 12)
            h.round([(.64, .06), (.62, .16)], paint.IRON, 12, repeat=3)
    with h.on((-3.1, -4.5), (-3.1, -.1)):
        lattice(h, 1.2, 3.0)
        lattice(h, 3.2, 3.0)
    with h.on((1.7, -4.5), (-3.1, -4.5)):
        for x in (1.2, 3.6):
            lattice(h, x, 3.0)
    for x, z in ((-3.1, -.1), (1.7, -.1), (1.7, -4.5), (-3.1, -4.5)):
        h.box((x - .22, 0, z - .22), (x + .22, 4.5, z + .22), paint.PILASTER.of(fine=40))
    chimney(h, -2.2, 5.4, -3.2, 2.2, .8)
    # The shed to the right
    wood = paint.TIMBER.dyed(.9, .85, .8)
    for x in (2.1, 4.7):
        h.beam((x, -.3, .9), (x, 2.9, .9), .26, .26, wood, closed=False)
    h.beam((4.7, -.3, -4.1), (4.7, 2.9, -4.1), .26, .26, wood, closed=False)
    h.beam((1.7, 2.95, .9), (5.0, 2.95, .9), .26, .26, wood)
    h.beam((4.7, 2.95, -4.4), (4.7, 2.95, 1.2), .24, .24, wood)
    for x in (2.1, 4.7):
        for s in (-1, 1):
            h.beam((x, 2.2, .9), (x + s * .55, 2.85, .9), .13, .13, wood)
    top, low = (1.75, 4.35), (5.15, 2.95)
    long = math.hypot(low[0] - top[0], top[1] - low[1])
    h.flat([(0, 0), (5.9, 0), (5.9, long), (0, long)], paint.TILES, (low[0], low[1], 1.35), (0, 0, -1), (top[0] - low[0], top[1] - low[1], 0), start=(0, 0))
    h.flat([(0, 0), (5.9, 0), (5.9, long), (0, long)], paint.DARK_ALONG, (low[0], low[1] - .14, -4.55), (0, 0, 1), (top[0] - low[0], top[1] - low[1], 0))
    h.flat([(0, 0), (5.9, 0), (5.9, .2), (0, .2)], paint.TILES.of(top=490).dyed(.8, .75, .7), (low[0], low[1] - .2, 1.35), (0, 0, -1), start=(0, 0))
    for z in (1.35, -4.55):
        h.beam((low[0], low[1] - .06, z), (top[0], top[1] - .06, z), .18, .24, paint.PLASTER, paint.PLASTER)
    h.wall((4.7, -4.1), (1.7, -4.1), 2.9, paint.STONES, -.3)
    h.wall((1.7, -4.05), (4.7, -4.05), 2.9, paint.STONES, -.3)
    # The press: a screw between two posts pushes a board on the grapes
    with h.at(3.35, 0, -.6):
        h.box((-1.05, -.1, -.75), (1.05, .3, .75), paint.STONES)
        h.round([(.68, .3), (.74, 1.15)], paint.PLANK_GATE.of(fine=110), 12, repeat=3)
        for y in (.42, 1.0):
            h.round([(.75, y - .05), (.76, y + .05)], paint.IRON, 12, repeat=3)
        h.disc(.72, 1.06, paint.PLASTER.dyed(.2, .05, .2), 12)
        for s in (-1, 1):
            h.beam((s * .95, .2, 0), (s * .95, 2.75, 0), .24, .3, paint.BEAM, closed=False)
        h.beam((-1.2, 2.45, 0), (1.2, 2.45, 0), .4, .34, paint.BEAM)
        with h.moving("work", "spin", (0, 0, 0), (0, 1, 0), 360, 6):
            h.round([(.13, 1.3), (.13, 2.95)], paint.ROPE.of(fine=40), 8, repeat=1)
            h.beam((-.75, 1.75, 0), (.75, 1.75, 0), .11, .11, paint.BEAM)
            h.round([(.62, 1.14), (.62, 1.28), (0, 1.3)], paint.PLANK_ENDS, 12, repeat=3)
        h.box((-.18, .08, .7), (.18, .3, 1.15), paint.STONES)
        h.barrel(0, 1.45, .36, .55, -.02, open=paint.PLASTER.dyed(.2, .03, .12))
    # Barrels and jars
    for x, y in ((-3.0, 0), (-2.05, 0), (-2.52, .82)):
        h.barrel(x, 1.35, .48, 1.25, y, lying=0)
    h.barrel(4.35, 2.1, .45, 1.1)
    h.barrel(3.35, 2.5, .4, 1.0, open=paint.PLASTER.dyed(.2, .03, .12))
    amphora(h, 2.35, 1.75)
    amphora(h, 1.75, 1.35, size=.85)
    h.entry = [0, 0, .5]
    return h


def charburner():
    """A hut of planks between its kiln, the wood it burns and the coal it has made."""
    h = House(34)
    planks, shakes = paint.UP.dyed(.95, .85, .75), paint.SHAKES
    x, w, d = -.6, 2.3, 2.0
    with h.at(x, 0, -3.0):
        for a, b, holes, peak in (((-w, d), (w, d), [h.gap(w - x, 1.25, 2.2)], None), ((w, d), (w, -d), [], 5.0), ((w, -d), (-w, -d), [], None), ((-w, -d), (-w, d), [], 5.0)):
            h.wall(a, b, .6, paint.STONES, -.3, holes)
            h.wall(a, b, 3.0, planks, .6, holes, peak)
        for a, b in ((-w, d), (w, d), (w, -d), (-w, -d)):
            h.log((a, -.3, b), (a, 3.0, b), .2)
        with h.on((-w, d), (w, d)):
            h.door(w - x, 1.25, 2.2, paint.PLANK_DOOR)
            h.panel(.55, 1.2, 1.3, 1.95, paint.WOOD_WINDOW, .05, fit=True)
        h.roof(-w, w, d, 3.0, 5.0, shakes, paint.RAGGED, rise=.1, belly=-.05, flare=.2, thick=.2, cap=False)
        h.log((-w - .7, 5.12, 0), (w + .7, 5.12, 0), .17)
        for s in (-1, 1):
            for q in (-1, 1):
                h.beam((s * (w + .5), 5.6, -q * .42), (s * (w + .5), 2.5, q * (d + .55)), .14, .22, paint.BEAM)
    # The kiln: a dome of stones and clay with a glowing mouth
    with h.at(3.7, 0, -2.6):
        h.round([(2.1, -.3), (2.05, .9), (1.75, 1.9), (1.2, 2.7), (.62, 3.2), (.5, 3.9)], paint.COBBLES.of(fine=48), 14, repeat=5)
        h.round([(.5, 3.9), (.62, 3.95), (.62, 4.2), (.4, 4.2), (.38, 3.8)], paint.PALE, 12, repeat=2)
        h.disc(.4, 3.95, paint.HOLLOW.dyed(.3, .3, .3), 10)
        h.burst("smoke", (0, 4.3, 0))
        with h.at(turn=-12):
            h.box((-.95, -.2, 1.3), (.95, 1.75, 2.35), paint.STONES)
            h.box((-1.1, 1.7, 1.3), (1.1, 1.95, 2.5), paint.PALE)
            with h.at(z=2.37):
                h.panel(-.5, .1, .5, 1.25, paint.FIRE, fit=True)
                h.frame(-.5, .1, .5, 1.25, .16, .16, paint.IRON, sill=False)
            h.burst("fire", (0, .5, 2.5))
        for k in range(5):
            h.stone(2.1 * math.sin(k * .8 + 1.2), .1, 2.1 * math.cos(k * .8 + 1.2), .35)
    # Coal
    coal = paint.BLACK_TILES.dyed(.9, .9, .95)
    with h.at(3.6, 0, 1.4):
        h.round([(1.15, 0), (.85, .45), (.35, .8), (0, .92)], coal, 9, repeat=2, wild=.12)
        for k in range(16):
            a, r = k * 2.4, .2 + .07 * k
            h.stone(math.cos(a) * r, max(.86 - r * .62, .06), math.sin(a) * r, h.rnd(.14, .24), coal, seed=k)
        h.beam((.5, .3, .6), (1.35, 1.75, .5), .09, .09)
    for a, b in ((1.7, 1.8), (2.1, 2.5)):
        with h.at(a, 0, b, turn=30 * a):
            h.round([(.36, 0), (.44, .55)], paint.BALE.of(fine=150), 9, repeat=2)
            h.disc(.42, .47, coal, 9)
            for k in range(4):
                h.stone(math.cos(k * 1.6) * .2, .5, math.sin(k * 1.6) * .2, .16, coal, seed=k)
    # The wood that waits
    h.pile(-4.6, -2.7, 2.6, .24, 5, 6, turn=90)
    for s in (-1, 1):
        for z in (-3.6, -1.8):
            h.beam((-4.6 + s * 1.55, -.2, z), (-4.6 + s * 1.55, 2.2, z), .16, .16)
    h.pile(-3.6, 1.2, 1.7, .2, 3, 4, turn=8)
    with h.at(-1.9, 0, 1.6):
        h.log((0, -.1, 0), (0, .62, 0), .42, sides=9)
        h.beam((0, .6, 0), (.42, 1.45, .1), .08, .08, paint.BRIGHT)
        h.box((-.12, .55, -.05), (.2, .82, .05), paint.IRON)
    h.entry = [0, 0, -.5]
    return h


def skinner():
    """A hut of logs; hides hang and dry all around it."""
    h = House(35)
    w, d = 2.1, 1.7
    with h.at(-.4, 0, -1.7):
        for a, b, holes in (((-w, d), (w, d), [h.gap(w + .4, 1.15, 2.0)]), ((w, d), (w, -d), []), ((w, -d), (-w, -d), []), ((-w, -d), (-w, d), [])):
            h.wall(a, b, 2.6, paint.ALONG.dyed(.9, .8, .7), -.3, holes, 4.3 if a[0] == b[0] else None)
        for y in np.arange(.12, 2.6, .36):
            for s in (-1, 1):
                h.log((-w - .3, y, s * d), (w + .3, y, s * d), .2, sides=6) if s < 0 else [h.log((l, y, d), (r, y, d), .2, sides=6) for l, r in (((-w - .3, w + .4 - .8 - w), (w + .4 + .8 - w, w + .3)) if y < 2.15 else ((-w - .3, w + .3),))]
                h.log((s * w, y + .18, -d - .3), (s * w, y + .18, d + .3), .2, sides=6)
        with h.on((-w, d), (w, d)):
            with h.at(z=.12):
                h.door(w + .4, 1.15, 2.0, paint.PLANK_DOOR)
        h.roof(-w, w, d, 2.6, 4.3, paint.SHAKES, paint.RAGGED, rise=.1, belly=-.05, flare=.2, thick=.2, cap=False)
        h.log((-w - .7, 4.42, 0), (w + .7, 4.42, 0), .15)
        # A hide over the roof's edge and horns above the door
        for s in (-1, 1):
            h.log((.4 + s * .1, 2.62, d + .55), (.4 + s * .55, 2.85, d + .62), .07, STONE, STONE, 6, .7)
            h.log((.4 + s * .55, 2.85, d + .62), (.4 + s * .62, 3.25, d + .62), .05, STONE, STONE, 6, .3)
        h.box((.22, 2.35, d + .5), (.58, 2.8, d + .68), STONE)
    skins(h)
    chop(h, 1.3, 1.6)
    h.barrel(-2.75, .75, .42, .95, open=paint.WATER)
    h.entry = [0, 0, .7]
    return h


def pelt(h, x, y, z, wide=1.3, high=1.5, tint=(1, 1, 1), turn=0.0, lean=0.0):
    """A hide, its legs to the four corners, seen from both sides."""
    a = paint.HIDE.of(turned=False)
    shape = [(-.5, 0), (-.34, .1), (0, .02), (.34, .1), (.5, 0), (.38, .3), (.36, .68), (.52, .96), (.3, .9), (.12, 1.0), (-.12, 1.0), (-.3, .9), (-.52, .96), (-.36, .68), (-.38, .3)]
    with h.at(x, y, z, turn=turn, lean=lean):
        middle = (0, high * .5, .05)
        for flip in (False, True):
            for p, q in zip(shape, shape[1:] + shape[:1]):
                t = [middle, (p[0] * wide, p[1] * high, 0), (q[0] * wide, q[1] * high, 0)]
                uv = [a.at(.5 + v[0] / wide * .9, min(max(v[1] / high, 0), 1)) for v in t]
                if flip:
                    t, uv = [(v[0], v[1], v[2] - .02) for v in t[::-1]], uv[::-1]
                h.face(t, uv, a.picture, tuple(c * (.72 if flip else 1) for c in tint), solid=False)


def rack(h, x, z, turn=0.0, tint=(1, 1, 1), wide=1.5, high=1.9):
    """A frame that leans, with a hide stretched in it."""
    with h.at(x, 0, z, turn=turn, lean=-14):
        w = wide / 2
        for s in (-1, 1):
            h.log((s * w, -.1, 0), (s * w * .96, high + .25, 0), .075, paint.BEAM, sides=6)
        for y in (.32, high):
            h.log((-w - .2, y, 0), (w + .2, y, 0), .07, paint.BEAM, sides=6)
        pelt(h, 0, .48, .03, wide * .78, high - .66, tint)
        for a, b, c, e in ((-.5, .0, -1, .3), (.5, 0, 1, .3), (-.52, .96, -1, 1), (.52, .96, 1, 1), (0, 1, 0, 1.06)):
            p = (a * wide * .78, .48 + b * (high - .66), .03)
            h.string(p, (c * w, .35 + (high - .35) * min(e, 1), .03), .05, paint.ROPE)
    with h.at(x, 0, z, turn=turn):
        h.log((0, -.1, -1.15), (0, high * .96, -.42), .065, paint.BEAM, sides=6)


def skins(h):
    rack(h, -2.9, 2.3, 22, (.95, .85, .75))
    rack(h, 3.0, .6, -28, (1, .95, .85))
    rack(h, 3.1, -2.2, -58, (.72, .6, .52))


def chop(h, x, z, tool=True):
    with h.at(x, 0, z):
        h.log((0, -.1, 0), (0, .6, 0), .42, sides=9)
        if tool:
            h.box((-.3, .58, -.16), (.3, .64, .16), paint.IRON)


def vat(h, x, z, r=.95, high=.9, what=(.5, .3, .16), stone=False):
    """Round, half in the ground, with what hides lie in."""
    with h.at(x, 0, z):
        p = paint.COBBLES.of(fine=80) if stone else paint.PLANK_GATE.of(fine=100)
        h.round([(r * .96, -.2), (r, high)], p, 12, repeat=3)
        h.round([(r, high), (r * .86, high), (r * .84, high * .7)], STONE if stone else paint.PLANK_ENDS, 12, repeat=3)
        h.disc(r * .86, high * .78, paint.WATER.of(right=250).dyed(*what) if not stone else paint.PLASTER.dyed(*what), 12)
        if not stone:
            for y in (.2, high - .2):
                h.round([(r * 1.0, y - .05), (r * 1.01, y + .05)], paint.IRON, 12, repeat=3)


def tannery():
    """Pits with bark and water before the house, the hides dry under its open loft."""
    h = House(36)
    walls(h, 2.6, 2.1, 3.2, -.5, -2.6, holes=[h.gap(3.1, 1.3, 2.2)])
    wood = paint.TIMBER.dyed(.9, .85, .8)
    with h.at(-.5, 0, -2.6):
        # The loft: posts, a rail, hides between them
        h.box((-2.75, 3.15, -2.25), (2.75, 3.4, 2.25), paint.BEAM, top=paint.BOARDS)
        for x in (-2.55, -.85, .85, 2.55):
            for z in (-2.0, 2.0):
                h.beam((x, 3.4, z), (x, 5.35, z), .22, .22, wood, closed=False)
        for x in (-2.55, 2.55):
            h.beam((x, 3.4, 0), (x, 5.35, 0), .22, .22, wood, closed=False)
            h.beam((x, 4.1, -2.0), (x, 4.1, 2.0), .1, .12, wood)
        for z in (-2.0, 2.0):
            h.beam((-2.7, 5.3, z), (2.7, 5.3, z), .2, .22, wood)
            h.beam((-2.7, 5.05, z * .82), (2.7, 5.05, z * .82), .09, .09, paint.BRIGHT)
        for z, tints in ((1.68, ((.9, .75, .6), (1, .95, .85), (.7, .52, .4))), (-1.68, ((.8, .65, .5), (.95, .85, .7), (.75, .6, .5)))):
            for x, t in zip((-1.7, 0, 1.7), tints):
                pelt(h, x, 3.62, z, 1.4, 1.42, t)
        for x in (-2.42, 2.42):
            pelt(h, x, 3.62, .95, 1.4, 1.35, (.85, .7, .55), turn=90 if x > 0 else -90)
            pelt(h, x, 3.62, -.95, 1.4, 1.35, (1, .9, .78), turn=90 if x > 0 else -90)
        gabled(h, -2.6, 2.6, 2.1, 5.4, 7.0, z=0, over=.55)
        for s in (-1, 1):
            p = [(s * 2.6, 5.35, 2.05 * s), (s * 2.6, 5.35, -2.05 * s), (s * 2.6, 6.85, 0)]
            h.face(p, [paint.UP.at(0, 0), paint.UP.at(1, 0), paint.UP.at(.5, .6)], paint.UP.picture, (.8, .72, .62))
    with h.on((-3.1, -.5), (2.1, -.5)):
        arched(h, 3.1, 1.3, 2.2)
        h.panel(.55, 1.4, 1.5, 2.4, paint.WOOD_WINDOW, .04, fit=True)
    with h.on((-3.1, -4.7), (-3.1, -.5)):
        for x in (1.1, 3.1):
            lattice(h, x, 1.6)
    # A low shed with bark for the pits, to the right
    with h.at(3.35, 0, -2.9):
        for x, z in ((1.2, 1.3), (1.2, -1.4)):
            h.beam((x, -.3, z), (x, 2.0, z), .2, .2, wood, closed=False)
        top, low = (-1.35, 3.0), (1.65, 1.95)
        long = math.hypot(low[0] - top[0], top[1] - low[1])
        h.flat([(0, 0), (3.4, 0), (3.4, long), (0, long)], paint.TILES, (low[0], low[1], 1.7), (0, 0, -1), (top[0] - low[0], top[1] - low[1], 0), start=(0, 0))
        h.flat([(0, 0), (3.4, 0), (3.4, long), (0, long)], paint.DARK_ALONG, (low[0], low[1] - .14, -1.7), (0, 0, 1), (top[0] - low[0], top[1] - low[1], 0))
        for z in (1.7, -1.7):
            h.beam((low[0], low[1] - .06, z), (top[0], top[1] - .06, z), .16, .22, wood)
        h.pile(-.1, .1, 2.2, .2, 4, 5, turn=90)
    # The pits
    vat(h, -2.6, 1.5, 1.05, .75, (.55, .34, .18), stone=True)
    vat(h, 2.5, 1.35, 1.0, .75, (.42, .22, .12), stone=True)
    vat(h, 4.6, .9, .8, .95, (.75, .55, .35))
    pelt(h, 2.5, .3, 2.42, 1.0, .75, (.8, .62, .48))
    h.beam((1.75, .55, 1.9), (3.3, 1.25, .7), .08, .08, paint.BRIGHT)
    with h.at(4.6, 0, 2.6):
        # A beam over which a hide is scraped
        h.log((-.55, .1, .35), (.55, .95, -.35), .2, paint.BEAM)
        h.log((.45, -.1, -.05), (.42, .85, -.28), .08, paint.BEAM)
        pelt(h, 0, .42, .16, .95, 1.0, (.95, .8, .66), lean=-62, turn=28)
    h.entry = [0, 0, .1]
    return h


def cuirass(h, x, y, z, turn=0.0, tint=(.8, .5, .34), size=1.0, stand=True):
    """A breastplate of leather on a stand, with straps over its shoulders and flaps below."""
    c = paint.HIDE.dyed(*tint)
    with h.at(x, y, z, turn=turn, size=size):
        if stand:
            h.beam((0, 0, 0), (0, 1.0, 0), .12, .12, paint.BEAM)
            h.beam((-.4, .05, 0), (.4, .05, 0), .14, .1, paint.BEAM)
            h.beam((0, .05, -.4), (0, .05, .4), .14, .1, paint.BEAM)
        h.round([(.36, .85), (.4, 1.1), (.48, 1.55), (.4, 1.85), (.2, 1.95), (.16, 1.92)], c, 10, repeat=2)
        for k in range(10):
            with h.at(turn=36 * k + 18):
                h.panel(-.11, .5, .11, .9, c.dyed(.8, .8, .8), .39)
        h.round([(.42, .84), (.43, .94)], paint.IRON, 10, repeat=3)
        for s in (-1, 1):
            h.round_at((s * .4, 1.5, 0), [(.14, 0), (.2, .16), (.1, .32), (0, .36)], paint.IRON, 7)


def leather():
    """The workshop is open to the front of its wing; the armour stands before it."""
    h = House(37)
    walls(h, 2.2, 2.4, 5.2, -.7, -2.7, holes=[h.gap(2.9, 1.3, 2.3)])
    cornice(h, 2.2, 2.4, 4.95, -.7, -2.7, .2)
    high = pediment(h, -3.15, 1.75, 5.2, paint.SHIELD, -.2, .4)
    h.flat([(-1.75, 5.2), (3.15, 5.2), (.7, 5.2 + high - .3)], STONE, (0, 0, -5.1), (-1, 0, 0))
    gabled(h, -5.1, -.55, 2.3, 5.45, 5.2 + high - .25, x=-.7, along="z", ends=(.35, 0), over=.35)
    with h.on((-2.9, -.3), (1.5, -.3)):
        arched(h, 2.9, 1.3, 2.3)
        lattice(h, .95, 3.0)
        lattice(h, 2.9, 3.15)
        # Its sign: a shield
        h.shield(.95, 1.95, .55, .05, ((.75, .2, .12), (.9, .75, .4)))
    with h.on((-2.9, -5.1), (-2.9, -.3)):
        for x in (1.2, 3.5):
            lattice(h, x, 3.0)
    for x, z in ((-2.9, -.3), (1.5, -.3), (1.5, -5.1), (-2.9, -5.1)):
        h.box((x - .2, 0, z - .2), (x + .2, 4.8, z + .2), paint.PILASTER.of(fine=42))
    # The wing
    walls(h, 1.7, 1.8, 3.1, 3.2, -3.1, sides="rb")
    hipped(h, 1.7, 2.3, 3.2, 4.65, 0, 3.2, -2.6, over=.35, caps=True)
    column(h, 4.7, -.5, 2.9, .22)
    column(h, 1.95, -.5, 2.9, .22)
    h.box((1.6, 2.75, -.75), (4.95, 3.0, -.25), STONE)
    h.box((1.5, -.2, -4.9), (4.95, .1, -.2), paint.FLAGS)
    # In it: a table with leather and tools, rolls against the wall
    h.box((2.2, .85, -2.4), (4.3, 1.0, -1.4), paint.BOARDS)
    for x in (2.35, 4.15):
        for z in (-2.25, -1.55):
            h.beam((x, .1, z), (x, .85, z), .14, .14)
    with h.at(3.0, 1.02, -1.45, lean=-88):
        pelt(h, 0, 0, 0, 1.1, .8, (.85, .6, .42))
    h.box((3.7, 1.0, -1.8), (3.95, 1.12, -1.65), paint.IRON)
    for k, t in enumerate(((.8, .5, .34), (.6, .36, .25), (.9, .68, .48))):
        h.log((2.2 + k * .5, .1, -4.4), (2.2 + k * .5, 1.7, -4.7), .2, paint.HIDE.dyed(*t), paint.LOG_END.dyed(*t), 8)
    cuirass(h, 3.1, .02, .75, -8)
    cuirass(h, 4.35, .02, .35, 14, (.62, .38, .26))
    rack(h, -3.6, .9, 20, (.85, .62, .45))
    h.barrel(2.0, .6, .36, .85)
    h.entry = [0, 0, .3]
    return h


# By the words of the 3D view
HOUSES = {
    "small-temple": temple, "vineyard": vineyard, "winery": winery, "charburner": charburner, "skinner": skinner, "tannery": tannery,
    "leather-works": leather,
}
