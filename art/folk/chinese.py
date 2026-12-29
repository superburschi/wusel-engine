# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Houses that the Chinese of The Settlers II - 10th Anniversary lack, built the way its own ones are: a plinth of rubble,
pale walls between dark timber, a painted frieze, and roofs whose corners turn up below dark round tiles.

Their door is at x = 0 and the house stands behind it; whoever comes, comes from the front."""
import math
import numpy as np
from kit import House, cut, large, unit
import paint

WOOD, END = paint.DARK_WOOD, paint.ROUND_WOOD
GLAZE = paint.CREAM.dyed(.5, .27, .16)
JUICE = paint.CREAM.dyed(.36, .06, .16)


def bent(h, outline, where, courses, xs=(), ls=(), flip=False, normal=None):
    """A sheet that is flat in the drawing (`outline`: a convex polygon) and bent by `where(x, l)`; `courses`: which area
    goes from which `l` to which. It bends at `xs` and `ls`."""
    sheet, e = h.sheet(), 1e-3
    def out(x, l):
        n = np.cross(where(x + e, l) - where(x - e, l), where(x, l + e) - where(x, l - e))
        return unit(n) * (-1 if flip else 1)
    for area, l0, l1 in courses:
        rows = sorted({l0, l1} | {l for l in ls if l0 + .02 < l < l1 - .02})
        for r0, r1 in zip(rows, rows[1:]):
            strip = cut(cut(outline, 1, r0, True), 1, r1, False)
            if len(strip) < 3:
                continue
            low, high, w = min(p[0] for p in strip), max(p[0] for p in strip), area.wide
            lines = {k * w for k in range(math.ceil(low / w), math.floor(high / w) + 1)} | set(xs)
            lines = [low] + sorted(x for x in lines if low + .02 < x < high - .02) + [high]
            for x0, x1 in zip(lines, lines[1:]):
                piece = cut(cut(strip, 0, x0, True), 0, x1, False)
                if large(piece) < 1e-4:
                    continue
                n = math.floor((x0 + x1) / 2 / w)
                uv = [area.at(x / w - n, (l - l0) / (l1 - l0)) for x, l in piece]
                points, normals = [where(x, l) for x, l in piece], [out(x, l) for x, l in piece]
                if flip:
                    points, uv, normals, piece = points[::-1], uv[::-1], normals[::-1], piece[::-1]
                h.face(points, uv, area.picture, area.tint, normals, sheet=sheet, lies=piece)


def crest(h, line, r=.2, tiles=paint.CREST, end=paint.CREST_END, start_end=True):
    """Round tiles along a line; what looks up of them."""
    line = [np.asarray(p, float) for p in line]
    angles = np.radians([-105, -52, 0, 52, 105])
    rings = []
    for i, p in enumerate(line):
        t = unit(line[min(i + 1, len(line) - 1)] - line[max(i - 1, 0)])
        side = unit(np.cross(t, (0, 1, 0)))
        up = np.cross(side, t)
        rings.append((p, side, up, [p + (side * math.sin(a) + up * math.cos(a)) * r for a in angles]))
    far, wide, one = 0.0, tiles.wide, 32 / (tiles.right - tiles.left)
    for (p, s0, u0, a), (q, s1, u1, b) in zip(rings, rings[1:]):
        long = float(np.linalg.norm(q - p))
        x0 = round((far / wide % 1) / one) * one
        if x0 + long / wide > 1:
            x0 = 0
        x1 = min(1, x0 + max(1, round(long / wide / one)) * one)
        far += long
        for k in range(4):
            v0, v1 = 1 - k / 4, 1 - (k + 1) / 4
            n = [unit(s * math.sin(c) + u * math.cos(c)) for s, u, c in ((s0, u0, angles[k + 1]), (s0, u0, angles[k]), (s1, u1, angles[k]), (s1, u1, angles[k + 1]))]
            h.face([a[k + 1], a[k], b[k], b[k + 1]], [tiles.at(x0, v1), tiles.at(x0, v0), tiles.at(x1, v0), tiles.at(x1, v1)], tiles.picture, tiles.tint, n)
    picture, mx, my, rx, ry = end
    for (p, _, _, ring), back in ((rings[0], True), (rings[-1], False)):
        if back and not start_end:
            continue
        for k in range(4):
            t3 = [p, ring[k], ring[k + 1]]
            uv = [(mx, my)] + [(mx - abs(math.sin(angles[j])) * rx, my - math.cos(angles[j]) * ry) for j in (k, k + 1)]
            h.face(t3 if back else t3[::-1], uv if back else uv[::-1], picture)


def courses(long, roof):
    """How rows of tiles fill a slope from its eaves up."""
    low, on = roof
    n = max(0, round((long - low.high) / on.high))
    k = long / (low.high + n * on.high)
    marks = [0, low.high * k] + [(low.high + (i + 1) * on.high) * k for i in range(n)]
    return [(low if i == 0 else on, a, b) for i, (a, b) in enumerate(zip(marks, marks[1:]))]


def swept(h, w, d, eaves, ridge, half=0.0, over=.8, rise=.5, x=0.0, z=0.0, roof=paint.ROOF_RED, tiles=paint.CREST, thick=.16, bend=1.45, gables=None, r=.2, tail=.3,
          deep=None, ends=True):
    """A roof over a rectangle `w` and `d` half as wide and deep that stands `eaves` high: steep at its ridge, which reaches
    `half` to both sides, flat at its eaves, and its corners turn up by `rise`. `gables`: what fills its ends, when it has only two slopes;
    `deep`: how far one sees below it. Returns the height of its surface over a place."""
    ow, od = w + over, d + over
    if gables:
        half = ow
    q = (over / od) ** bend if gables else min(over / od, over / (ow - half)) ** bend
    low = (eaves + thick - ridge * q) / (1 - q)
    high = ridge - low
    lift = lambda s, t: rise * min(abs(s), 1) ** 3 * (1 - t) ** 2
    face = lambda t: low + high * t ** bend
    with h.at(x, 0, z):
        parts = [((1, 0, 0), (0, 0, 1), lambda t: ow + (half - ow) * t, lambda t: od * (1 - t)), ((-1, 0, 0), (0, 0, -1), lambda t: ow + (half - ow) * t, lambda t: od * (1 - t))]
        if not gables:
            parts += [((0, 0, -1), (1, 0, 0), lambda t: od * (1 - t), lambda t: half + (ow - half) * (1 - t)), ((0, 0, 1), (-1, 0, 0), lambda t: od * (1 - t), lambda t: half + (ow - half) * (1 - t))]
        for right, out, broad, away in parts:
            right, out = np.array(right, float), np.array(out, float)
            a0, a1 = broad(0), broad(1)
            long = math.hypot(away(0) - away(1), high)
            def where(u, l, down=0.0):
                t = min(max(l / long, 0), 1)
                a = max(broad(t), 1e-3)
                return right * u + out * away(l / long) + np.array([0, face(max(t, 0)) + lift(u / a, t) - down, 0])
            outline = [(-a0, 0), (a0, 0)] + ([(a1, long), (-a1, long)] if a1 > .01 else [(0, long)])
            xs = [k * a0 for k in (-.86, -.62, .62, .86)]
            bent(h, outline, where, courses(long, roof), xs, [long * k for k in (.16, .36, .64)])
            # From below, and its edge
            far = min(1, (deep or over + .35) / (away(0) - away(1))) * long
            below = cut(outline, 1, far, False)
            bent(h, below, lambda u, l: where(u, l, thick), [(paint.GLOOM.of(fine=20).dyed(1.5, 1.4, 1.3), 0, far)], xs, [long * k for k in (.16, .36, .64)], flip=True)
            lines = [-a0, *xs, a0]
            c = roof[0]
            edge = c.of(top=c.bottom - thick * c.fine).dyed(.7, .65, .6)
            for u0, u1 in zip(lines, lines[1:]):
                p = [where(u0, 0, thick), where(u1, 0, thick), where(u1, 0), where(u0, 0)]
                m = max(1, math.ceil((u1 - u0) / c.wide))
                for i in range(m):
                    at = lambda k, j: p[k] + (p[j] - p[k]) * (i / m), lambda k, j: p[k] + (p[j] - p[k]) * ((i + 1) / m)
                    b0 = (u0 / c.wide) % 1
                    b0 = min(b0, 1 - (u1 - u0) / m / c.wide)
                    b1 = b0 + (u1 - u0) / m / c.wide
                    h.face([at[0](0, 1), at[1](0, 1), at[1](3, 2), at[0](3, 2)], [edge.at(b0, 0), edge.at(b1, 0), edge.at(b1, 1), edge.at(b0, 1)], edge.picture, edge.tint)
        # The round tiles over its edges and its ridge
        for sx in (-1, 1):
            for sz in (-1, 1):
                line = [np.array([sx * (ow + (half - ow) * t), face(t) + lift(1, t) + .03, sz * od * (1 - t)]) for t in (0, .1, .25, .45, .7, 1)]
                d0 = unit((line[0] - line[1]) * (1, 0, 1))
                line.insert(0, line[0] + d0 * tail + (0, tail * .62, 0))
                crest(h, line, r * .85, tiles)
        if half > .05:
            up = .28 if ends else 0
            line = [(-half - .15, ridge + .06 + up, 0), (-half * .82, ridge + .06 + up * .3, 0), (-half * .5, ridge + .06, 0), (half * .5, ridge + .06, 0), (half * .82, ridge + .06 + up * .3, 0), (half + .15, ridge + .06 + up, 0)]
            crest(h, line, r * 1.15, tiles)
        if gables:
            # Upright strips below the bent slopes
            n = 6
            zs = np.linspace(-d, d, n + 1)
            top = lambda q_: face(1 - abs(q_) / od) - thick * .5
            for s in (-1, 1):
                for a, b in zip(zs, zs[1:]):
                    if s > 0:
                        h.flat([(-b, eaves), (-a, eaves), (-a, top(a)), (-b, top(b))], gables, (w, 0, 0), (0, 0, -1), start=(.1, 0))
                    else:
                        h.flat([(a, eaves), (b, eaves), (b, top(b)), (a, top(a))], gables, (-w, 0, 0), (0, 0, 1), start=(.1, 0))
                h.beam((s * (w + .05), eaves, -d), (s * (w + .05), eaves, d), .16, .2, WOOD, END)
                h.beam((s * (w + .05), eaves, 0), (s * (w + .05), ridge - .2, 0), .18, .16, WOOD, END, closed=False)
    return lambda px, pz: face(1 - max(abs(pz - z) / od, 0))


def board(h, l, b, r, t, area, z=0.0, thick=.08, side=WOOD):
    """An area with its edge, on the wall one works on."""
    h.panel(l, b, r, t, area, z + thick, fit=True)
    for p, right, long, up in (((l, b, z), (0, 0, 1), t - b, (0, 1, 0)), ((r, b, z + thick), (0, 0, -1), t - b, (0, 1, 0)), ((l, t, z + thick), (1, 0, 0), r - l, (0, 0, -1)), ((l, b, z), (1, 0, 0), r - l, (0, 0, 1))):
        if up == (0, 1, 0):
            h.flat([(0, 0), (thick, 0), (thick, long), (0, long)], side, p, right, up)
        else:
            h.flat([(0, 0), (long, 0), (long, thick), (0, thick)], side, p, right, up)


def plinth(h, w, d, high, x=0.0, z=0.0, paint_=paint.RUBBLE, top=None, more=.18):
    h.box((x - w - more, -.3, z - d - more), (x + w + more, high, z + d + more), paint_, top=top or paint.PALE_BLOCKS)


def walls(h, w, d, low, high, x=0.0, z=0.0, holes=(), left=(), right=(), behind=(), paint_=paint.CREAM, wood=WOOD, frieze=paint.FRIEZE.of(fine=118), posts=(), sides="frbl", rail=None):
    """Between a plinth `low` and the eaves `high`: pale, with timber at its corners and `posts`, and the frieze above."""
    corner = [(x - w, z + d), (x + w, z + d), (x + w, z - d), (x - w, z - d)]
    line = frieze.high if frieze else 0
    for k, (side, gaps) in enumerate(zip("frbl", (holes, right, behind, left))):
        if side not in sides:
            continue
        a, b = corner[k], corner[(k + 1) % 4]
        long = math.dist(a, b)
        h.wall(a, b, high + .12, paint_, low, gaps)
        with h.on(a, b):
            if frieze:
                h.flat([(0, high - line), (long, high - line), (long, high), (0, high)], frieze, (0, 0, .05), start=(0, 0))
            h.beam((0, high - line - .06, .03), (long, high - line - .06, .03), .14, .16, wood, END)
            spans, at = [], 0
            for g in sorted(gaps):
                if g[1] <= low + .3:
                    spans.append((at, g[0]))
                    at = g[2]
            for l, r in spans + [(at, long)]:
                if r - l > .1:
                    h.beam((l, low + .09, .03), (r, low + .09, .03), .14, .18, wood, END)
            if rail:
                h.beam((0, rail, .02), (long, rail, .02), .1, .12, wood, END)
            if side == "f":
                for p in posts:
                    h.beam((p + long / 2, low, .04), (p + long / 2, high - line, .04), .18, .14, wood, closed=False)
    for px, pz in corner:
        h.beam((px, low, pz), (px, high, pz), .26, .26, wood, closed=False)


def gate(h, middle, wide=1.3, high=2.1, low=0.0, area=paint.IRON_GATE, wood=WOOD, two=False, slide=False, steps=True, out=.0):
    """In the wall one works on; its hole is `hole(…)` with the same numbers."""
    l, r, t = middle - wide / 2, middle + wide / 2, low + high
    h.hollow(l, low, r, t, .8, paint=paint.GLOOM)
    def leaf(l, r, u0, u1, z=-.1):
        part = area.of(left=area.left + (area.right - area.left) * u0, right=area.left + (area.right - area.left) * u1)
        h.panel(l, low, r, t, part, z, fit=True)
        h.face([(r, low, z - .05), (l, low, z - .05), (l, t, z - .05), (r, t, z - .05)], [part.at(0, 0), part.at(1, 0), part.at(1, 1), part.at(0, 1)], part.picture, (.7, .7, .7))
    if slide:
        with h.moving("door", "slide", (l, low, -.1), (-1, 0, 0), wide * .92, .5):
            leaf(l, r, 0, 1)
    elif two:
        with h.moving("door", "swing", (l, low, -.1), (0, 1, 0), 95, .5):
            leaf(l, middle, 0, .5)
        leaf(middle, r, .5, 1)
    else:
        with h.moving("door", "swing", (l, low, -.1), (0, 1, 0), 100, .5):
            leaf(l, r, 0, 1)
    for s in (l - .09, r + .09):
        h.beam((s, low, .03), (s, t, .03), .18, .2, wood, closed=False)
    h.beam((l - .28, t + .09, .05), (r + .28, t + .09, .05), .24, .18, wood, END)
    if steps and low > .05:
        n = max(1, math.ceil(low / .22))
        for k in range(n):
            h.box((l - .3, -.3, out), (r + .3, low - low / n * k, out + .3 + .3 * k), paint.PALE_BLOCKS)
        out += .3 + .3 * n
    h.entry = h.world((middle, 0, out + .15)).tolist()


def hole(middle, wide=1.3, high=2.1, low=0.0):
    return (middle - wide / 2, low, middle + wide / 2, low + high)


def post(h, x, z, high, low=0.0, r=.16, foot=True):
    """A red column on its stone."""
    with h.at(x, 0, z):
        if foot:
            h.round([(r * 1.7, low), (r * 1.75, low + .12), (r * 1.2, low + .3)], paint.POST_FOOT.of(fine=100), 8, repeat=2)
        h.round([(r, low + (.28 if foot else 0)), (r * .94, high)], paint.RED_POST.of(fine=120), 8, repeat=2)


def rail(h, a, b, low, high=.75, area=paint.FRET, wood=WOOD, posts=True):
    """Fretwork from `a` to `b` (x and z)."""
    long = math.dist(a, b)
    n = max(1, round(long / (high * area.wide / area.high)))
    with h.on(a, b):
        for k in range(n):
            l, r = long * k / n, long * (k + 1) / n
            uv = [area.at(*c) for c in ((0, 0), (1, 0), (1, 1), (0, 1))]
            h.face([(l, low, .02), (r, low, .02), (r, low + high, .02), (l, low + high, .02)], uv, area.picture, area.tint, solid=False)
            h.face([(r, low, -.02), (l, low, -.02), (l, low + high, -.02), (r, low + high, -.02)], uv, area.picture, area.tint, solid=False)
        h.beam((-.05, low + high + .04, 0), (long + .05, low + high + .04, 0), .13, .1, wood, END)
        if posts:
            for k in range(n + 1):
                if k % 2 == 0 or k == n:
                    h.beam((long * k / n, low - .1, 0), (long * k / n, low + high + .16, 0), .14, .14, wood, END)


def lantern(h, x, y, z, size=.6, up=.3):
    """Red, hangs from a string; `y`: its lower end."""
    with h.at(x, y, z, turn=h.rnd(-20, 20), size=size):
        h.round([(.18, 0), (.42, .16), (.5, .45), (.42, .76), (.18, .92)], paint.LANTERN, 8, repeat=2)
        for a in (-.06, .9):
            h.round([(.2, a), (.2, a + .08)], paint.GILT, 8, repeat=1)
        h.disc(.2, .98, WOOD, 8)
        h.disc(.2, -.06, paint.GILT, 8, down=True)
        h.string((0, .95, 0), (0, .95 + up / size, 0), .04, WOOD)
        h.string((0, -.06, 0), (0, -.42, 0), .12, paint.LANTERN)


def jar(h, x, z, size=1.0, y=0.0, glaze=GLAZE, cover=True):
    """For wine: brown glaze, a red cloth tied over its mouth."""
    with h.at(x, y, z, turn=h.rnd(0, 360), size=size):
        h.round([(.3, 0), (.5, .35), (.52, .65), (.36, .98), (.26, 1.06)], glaze, 10, repeat=2)
        if cover:
            red = paint.LACQUER.dyed(1.3, .7, .65)
            h.round([(.33, .98), (.31, 1.12), (.2, 1.2), (0, 1.22)], red, 10, repeat=2)
            h.round([(.315, 1.04), (.315, 1.1)], paint.GILT, 10, repeat=2)
        else:
            h.round([(.26, 1.06), (.31, 1.12), (.22, 1.12), (.2, .95)], glaze, 10, repeat=2)
            h.disc(.22, 1.0, paint.GLOOM.dyed(.3, .25, .25), 10)


def vase(h, x, z, size=1.0, y=0.0, area=paint.BLUE_VASE):
    with h.at(x, y, z, turn=h.rnd(0, 360), size=size):
        h.round([(.24, 0), (.36, .22), (.42, .55), (.34, .84), (.18, .98), (.18, 1.1), (.25, 1.18)], area, 10, repeat=2)
        h.disc(.2, 1.14, paint.GLOOM.dyed(.4, .4, .4), 10)


def tub(h, x, z, r=.8, high=.8, what=JUICE, sides=12):
    """Staves with iron bands."""
    with h.at(x, 0, z):
        h.round([(r * .94, -.2), (r, high)], paint.BANDED.of(fine=paint.BANDED.fine * 1.0), sides, repeat=4)
        h.round([(r, high), (r * .88, high), (r * .86, high * .7)], WOOD, sides, repeat=2)
        h.disc(r * .88, high * .82, what, sides)


def hide(h, a, b, area, down=1.3, spread=.22, tint=(1, 1, 1)):
    """Hangs over a pole from `a` to `b`, half of it to each side."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    out = unit(np.cross(b - a, (0, 1, 0))) * spread
    for s in (-1, 1):
        o = -out * s
        p = [a + o - (0, down, 0), b + o - (0, down, 0), b + (0, .05, 0), a + (0, .05, 0)]
        uv = [area.at(0, 0), area.at(1, 0), area.at(1, 1), area.at(0, 1)]
        for flip, t in ((s < 0, 1), (s > 0, .6)):
            h.face(p[::-1] if flip else p, uv[::-1] if flip else uv, area.picture, tuple(t * c for c in tint), solid=False)


def stretched(h, x, z, area, turn=0.0, high=2.3, tint=(1, 1, 1), lean=-9):
    """A whole hide in a frame of bamboo, its back upright."""
    w, b, t = .72, .35, high - .15
    with h.at(x, 0, z, turn=turn, lean=lean):
        for s in (-1, 1):
            h.log((s * 1.0, -.15, 0), (s * .94, high + .3, 0), .06, paint.BAMBOO, paint.GREEN_WOOD, 6)
        for y in (.18, high):
            h.log((-1.2, y, 0), (1.2, y + .04, 0), .055, paint.BAMBOO, paint.GREEN_WOOD, 6)
        for s in (-1, 1):
            p = [(0, b, .05), (s * w, b, .0), (s * w, t, .0), (0, t, .05)]
            uv = [area.at(0, 1), area.at(0, 0), area.at(1, 0), area.at(1, 1)]
            for flip, k, back in ((s < 0, 1, 0), (s > 0, .65, .02)):
                q = [(c[0], c[1], c[2] - back) for c in p]
                h.face(q[::-1] if flip else q, uv[::-1] if flip else uv, area.picture, tuple(k * c for c in tint), solid=False)
            for y, u in ((.55, .7), (high - .5, .75)):
                h.string((s * w * u, y, .03), (s * .97, y + .12, .02), .04, paint.ROPE)


def leaves(h, x, y, z, wide, high, turn=0.0, lean=0.0, tint=(1, 1, 1), both=True):
    a = paint.LEAVES
    with h.at(x, y, z, turn=turn, lean=lean):
        p = [(-wide / 2, 0, 0), (wide / 2, 0, 0), (wide / 2, high, 0), (-wide / 2, high, 0)]
        uv = [a.at(0, 0), a.at(1, 0), a.at(1, 1), a.at(0, 1)]
        up = np.tile(unit((0, .5, .8)), (4, 1))
        h.face(p, uv, a.picture, tint, up, solid=False)
        if both:
            h.face(p[::-1], uv[::-1], a.picture, tuple(.8 * t for t in tint), up * (1, 1, -1), solid=False)


def grapes(h, x, y, z, size=.2, tint=(.3, .08, .36)):
    b = paint.CREAM.dyed(*tint)
    for dx, dy, r in ((-.42, 0, .68), (.42, -.08, .66), (0, -.95, .64)):
        h.ball(x + dx * size, y + dy * size, z + (.3 if dx < .1 else 0) * size, r * size, b, 6, 4)


def basket(h, x, z, r=.45, high=.5, what=None):
    with h.at(x, 0, z, turn=h.rnd(0, 360)):
        h.round([(r * .78, 0), (r, high)], paint.BAMBOO_WALL.of(fine=110), 10, repeat=2)
        h.round([(r, high), (r * .88, high), (r * .84, high * .75)], paint.BAMBOO_WALL.of(fine=110).dyed(.8, .75, .7), 10, repeat=2)
        h.disc(r * .9, high * .8, what or paint.GLOOM, 10)


def armour(h, x, z, turn=0.0, size=1.0, y=0.0, metal=(1, 1, 1)):
    """Riveted leather on a stand: chest, shoulders, skirt and a helmet."""
    c = paint.RIVETED.of(fine=130).dyed(*metal)
    with h.at(x, y, z, turn=turn, size=size):
        h.log((0, 0, 0), (0, 1.9, 0), .06, WOOD, END, 6)
        for a in (0, 90):
            with h.at(turn=a + 45):
                h.beam((-.4, .05, 0), (.4, .05, 0), .12, .1, WOOD, END)
        h.round([(.5, .55), (.36, 1.0), (.34, 1.08), (.46, 1.45), (.4, 1.66), (.17, 1.76)], c, 10, repeat=2)
        h.round([(.375, .98), (.36, 1.12)], paint.GILT, 10, repeat=2)
        for s in (-1, 1):
            with h.at(s * .46, 1.38, 0, roll=s * 22):
                h.box((-.13, -.2, -.24), (.13, .26, .24), c, top=c)
        h.round([(.24, 1.86), (.25, 2.0), (.17, 2.2), (.05, 2.32), (.03, 2.46)], paint.GILT.dyed(.85, .8, .8), 9, repeat=1)
        h.ball(0, 2.52, 0, .1, paint.LANTERN, 6, 4, high=1.3)


def pavilion(h, x, z, w, d, high, ridge, roof=paint.ROOF_RED, tiles=paint.CREST, red=True, over=.5, rise=.35, half=0.0):
    """A roof on four columns."""
    for sx in (-1, 1):
        for sz in (-1, 1):
            if red:
                post(h, x + sx * w, z + sz * d, high + .1, r=.12)
            else:
                h.beam((x + sx * w, -.3, z + sz * d), (x + sx * w, high + .1, z + sz * d), .2, .2, WOOD, closed=False)
    for sz in (-1, 1):
        h.beam((x - w - .2, high - .05, z + sz * d), (x + w + .2, high - .05, z + sz * d), .16, .22, WOOD, END)
    for sx in (-1, 1):
        h.beam((x + sx * w, high - .12, z - d - .2), (x + sx * w, high - .12, z + d + .2), .14, .18, WOOD, END)
    swept(h, w, d, high, ridge, half, over, rise, x, z, roof, tiles, r=.15, tail=.22, deep=9)


def temple():
    """A hall of two storeys on a terrace; two dragons stand on its ridge."""
    h = House(61)
    z, low = -5.0, .75
    h.box((-5.0, -.3, -8.7), (5.0, low, -1.35), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
    for a, b in (((-4.9, -1.5), (-1.5, -1.5)), ((1.5, -1.5), (4.9, -1.5)), ((4.9, -1.5), (4.9, -8.55)), ((-4.9, -8.55), (-4.9, -1.5))):
        rail(h, a, b, low, .7)
    walls(h, 3.0, 1.95, low, 3.75, 0, z, [hole(3.0, 1.9, 2.2, low)], paint_=paint.CREAM, posts=(-1.75, 1.75))
    with h.on((-3.0, z + 1.95), (3.0, z + 1.95)):
        gate(h, 3.0, 1.9, 2.2, low, paint.DRAGON_GATE, two=True, steps=False)
        for s in (.68, 5.32):
            board(h, s - .48, low + .22, s + .48, 3.1, paint.CARVED)
        board(h, 2.35, 3.08, 3.65, 3.75, paint.HALL_SIGN, .1)
    for s, (a, b) in ((-1, ((-3.0, z - 1.95), (-3.0, z + 1.95))), (1, ((3.0, z + 1.95), (3.0, z - 1.95)))):
        with h.on(a, b):
            for m in (1.1, 2.8):
                board(h, m - .5, 1.25, m + .5, 2.9, paint.PAPER_TALL)
    # The columns below its lower roof
    for x in (-3.85, -1.45, 1.45, 3.85):
        post(h, x, z + 2.75, 3.85, low)
    for s in (-1, 1):
        for q in (-2.75, 0):
            post(h, s * 3.85, z + q, 3.85, low)
    for s in (-1, 1):
        h.beam((-4.05, 3.72, z + s * 2.75), (4.05, 3.72, z + s * 2.75), .18, .26, paint.RED_BEAM, END)
        h.beam((s * 3.85, 3.72, z - 2.9), (s * 3.85, 3.72, z + 2.9), .18, .26, paint.RED_BEAM, END)
    swept(h, 3.85, 2.75, 3.85, 6.3, 1.4, .85, .6, 0, z, paint.ROOF_GREEN, paint.GILT, deep=2.2, r=.17)
    walls(h, 1.9, 1.2, 5.0, 6.75, 0, z, paint_=paint.CREAM, posts=(-.65, .65))
    with h.on((-1.9, z + 1.2), (1.9, z + 1.2)):
        for m in (.62, 1.9, 3.18):
            board(h, m - .48, 5.45, m + .48, 6.25, paint.PAPER_TALL.of(top=paint.PAPER_TALL.top + 60), .02, .06)
    swept(h, 1.9, 1.2, 6.75, 9.0, 1.15, .85, .6, 0, z, paint.ROOF_GREEN, paint.GILT, r=.17)
    for s in (1, -1):
        with h.at(0, 9.05, z, turn=0 if s > 0 else 180):
            h.panel(-.85, 0, .85, 1.55, paint.DRAGONS, .02, fit=True)
    # The steps, and lamps beside them
    for k in range(4):
        h.box((-1.35, -.3, -1.4), (1.35, low - .19 * k, -1.05 + .36 * k), paint.PALE_BLOCKS)
    for s in (-1, 1):
        h.box((s * 1.5 - .16, -.3, -1.5), (s * 1.5 + .16, low + .55, .1), paint.RUBBLE_FOOT, top=paint.PALE_BLOCKS)
        lantern(h, s * 2.65, 2.5, z + 3.0, .75, .5)
        post(h, s * 2.7, .75, 2.3, r=.1)
        h.beam((s * 2.7, 2.3, .75), (s * 3.45, 2.3, .75), .1, .12, WOOD, END)
        lantern(h, s * 3.3, 1.45, .75, .62, .25)
    # The bowl for incense
    with h.at(-4.2, 0, .2):
        for k in range(3):
            a = 2.1 * k + .4
            h.log((math.sin(a) * .5, -.1, math.cos(a) * .5), (math.sin(a) * .38, .5, math.cos(a) * .38), .09, paint.GILT, paint.GILT, 6)
        h.round([(.3, .38), (.62, .6), (.68, .9), (.55, 1.05), (.66, 1.16), (.54, 1.16), (.5, 1.0)], paint.GILT.dyed(.75, .72, .7), 12, repeat=3)
        h.disc(.56, 1.05, paint.CREAM.dyed(.6, .58, .55), 12)
        for k in range(3):
            h.log((-.15 + .15 * k, 1.0, .05 * k), (-.17 + .17 * k, 1.75, .04), .02, paint.RED_POST, paint.BLAZE, 4)
        h.burst("whitesmoke", (0, 1.75, 0))
    h.entry = [0, 0, .5]
    return h


def vineyard():
    """A farmhouse below straw, vines on bamboo beside it."""
    h = House(62)
    z = -3.4
    plinth(h, 2.7, 1.9, .4, .5, z)
    walls(h, 2.7, 1.9, .4, 3.0, .5, z, [hole(2.2, 1.3, 2.05, .4)], paint_=paint.WARM_CREAM, frieze=None, posts=(-1.35, .45), rail=2.55)
    with h.on((-2.2, z + 1.9), (3.2, z + 1.9)):
        gate(h, 2.2, 1.3, 2.05, .4, out=.18)
        board(h, 3.55, 1.05, 4.95, 2.35, paint.PAPER_WIDE)
        board(h, .3, 1.05, 1.1, 2.35, paint.PAPER)
    with h.on((3.2, z + 1.9), (3.2, z - 1.9)):
        board(h, 1.2, .95, 2.6, 2.35, paint.PAPER_WIDE)
    swept(h, 2.7, 1.9, 3.0, 6.2, 1.3, .85, .28, .5, z, paint.ROOF_STRAW, paint.STRAW_CREST, .22, 1.25, r=.3, tail=.05, ends=False)
    for k in np.linspace(-1.1, 1.1, 5):
        # Sticks hold the straw of the ridge
        for s in (-1, 1):
            h.log((.5 + k - s * .1, 6.62, z - s * .2), (.5 + k + s * .1, 5.85, z + s * .62), .05, WOOD, END, 5)
    lantern(h, -1.05, 1.75, z + 2.55, .55, .8)
    # The trellis
    bamboo = paint.BAMBOO
    for x in (-5.9, -3.7):
        for q in (-4.8, -2.3, .1, 2.4):
            h.log((x, -.3, q), (x + h.rnd(-.06, .06), 2.95, q + h.rnd(-.06, .06)), .09, bamboo, paint.GREEN_WOOD, 6)
            leaves(h, x + .02, 0, q + .13, .9, 1.8 + h.rnd(0, .7), turn=h.rnd(-40, 40))
        h.log((x, 2.8, -5.2), (x, 2.78, 2.8), .08, bamboo, paint.GREEN_WOOD, 6)
    for q in np.linspace(-4.9, 2.6, 8):
        h.log((-6.3, 2.93, q), (-3.3, 2.93, q + h.rnd(-.1, .1)), .06, bamboo, paint.GREEN_WOOD, 5)
    for k, q in enumerate((-4.0, -2.3, -.6, 1.1)):
        for x in (-5.5, -4.2):
            leaves(h, x + h.rnd(-.15, .15), 3.03 + h.rnd(0, .16), q + 1.5 + h.rnd(-.1, .1), 1.9, 2.1, lean=-86 + h.rnd(-6, 4), turn=h.rnd(-14, 14), tint=(1, 1, .9) if k % 2 else (.86, .95, .8))
    for x, q in ((-5.6, 2.75), (-4.8, 2.75), (-4.0, 2.75), (-5.7, .6), (-4.1, -1.2), (-3.3, 1.4), (-3.3, -.4), (-3.3, -2.4)):
        grapes(h, x, 2.6, q, .24)
    for x in (-5.5, -4.2):
        leaves(h, x, 1.75, 2.86, 1.7, 1.35, both=False)
    for q in (1.6, -.4):
        leaves(h, -6.35, 1.75, q, 1.8, 1.35, turn=-90, both=False)
        leaves(h, -3.25, 1.75, q, 1.8, 1.35, turn=90, both=False)
    # What was picked
    tub(h, 3.6, .75, 1.05, .8)
    for k in range(7):
        a, r = k * 2.4, .22 + .09 * k
        grapes(h, 3.6 + math.cos(a) * r, .78, .75 + math.sin(a) * r, .24, (.32, .1, .4) if k % 3 else (.5, .62, .2))
    for x, q in ((5.1, .1), (5.15, 1.25)):
        basket(h, x, q, .48, .55, JUICE)
        for k in range(3):
            grapes(h, x + math.cos(k * 1.7) * .22, .62, q + math.sin(k * 1.7) * .22, .17)
    jar(h, 1.75, -.75, .8, cover=False)
    return h


def winery():
    """The hall where the wine lies, and the press below a roof of its own."""
    h = House(63)
    x, z = -.9, -3.1
    plinth(h, 2.8, 2.0, .45, x, z)
    walls(h, 2.8, 2.0, .45, 3.25, x, z, [hole(3.7, 1.5, 2.1, .45)], posts=(-.1,))
    with h.on((x - 2.8, z + 2.0), (x + 2.8, z + 2.0)):
        gate(h, 3.7, 1.5, 2.1, .45, out=.18)
        board(h, .45, 1.0, 2.4, 2.45, paint.BARS.of(right=130), .0)
    with h.on((x - 2.8, z - 2.0), (x - 2.8, z + 2.0)):
        for m in (1.15, 2.85):
            board(h, m - .5, 1.0, m + .5, 2.5, paint.PAPER)
    with h.on((x + 2.8, z + 2.0), (x + 2.8, z - 2.0)):
        board(h, 2.4, 1.0, 3.4, 2.5, paint.PAPER)
    with h.on((x + 2.8, z - 2.0), (x - 2.8, z - 2.0)):
        for m in (1.4, 4.2):
            board(h, m - .5, 1.0, m + .5, 2.5, paint.PAPER)
    swept(h, 2.8, 2.0, 3.25, 6.3, 1.5, .85, .55, x, z)
    lantern(h, -1.15, 2.05, z + 2.55, .62, .55)
    lantern(h, 1.15, 2.05, z + 2.55, .62, .55)
    # The press: a screw pushes a board on the grapes
    px, pz = 4.1, -1.2
    h.box((px - 1.35, -.3, pz - 1.35), (px + 1.35, .22, pz + 1.35), paint.RUBBLE, top=paint.PALE_BLOCKS)
    pavilion(h, px, pz, 1.2, 1.2, 2.75, 4.35)
    with h.at(px, 0, pz):
        h.round([(.78, .2), (.82, 1.0)], paint.BANDED, 12, repeat=4)
        h.round([(.82, 1.0), (.72, 1.0), (.7, .8)], WOOD, 12, repeat=2)
        h.disc(.74, .9, JUICE, 12)
        h.beam((-1.2, 2.2, 0), (1.2, 2.2, 0), .3, .26, WOOD, END)
        h.box((-.12, .3, .8), (.12, .42, 1.15), WOOD)
        with h.moving("work", "spin", (0, 0, 0), (0, 1, 0), 360, 6):
            h.round([(.1, 1.1), (.1, 2.5)], paint.ROPE.of(fine=40), 8, repeat=1)
            h.log((-.8, 1.55, 0), (.8, 1.55, 0), .05, WOOD, END, 6)
            h.round([(.66, .98), (.66, 1.1), (0, 1.12)], WOOD, 12, repeat=2)
    tub(h, 4.1, .55, .4, .45)
    # What is ready
    for a, b, s in ((-4.15, -.35, 1.15), (-3.3, .15, 1.05), (-4.3, .75, .95), (-3.35, 1.15, .9)):
        jar(h, a, b, s)
    jar(h, 2.35, .95, .95)
    jar(h, 3.1, 1.6, .85)
    basket(h, 5.35, 1.0, .42, .5, JUICE)
    for k in range(3):
        grapes(h, 5.35 + math.cos(k * 1.7) * .2, .56, 1.0 + math.sin(k * 1.7) * .2, .16)
    return h


def charburner():
    """A hut of bamboo between its kiln, the wood it burns and the coal it has made."""
    h = House(65)
    z = -2.9
    plinth(h, 1.9, 1.6, .25, -.3, z)
    walls(h, 1.9, 1.6, .25, 2.7, -.3, z, [hole(2.2, 1.2, 2.0, .25)], paint_=paint.BAMBOO.of(fine=62), frieze=None, posts=(-.75,))
    with h.on((-2.2, z + 1.6), (1.6, z + 1.6)):
        gate(h, 2.2, 1.2, 2.0, .25, paint.PLAIN_DOOR, out=.18)
        board(h, .4, 1.0, 1.25, 1.95, paint.BARS.of(right=66, top=256))
    with h.on((-2.2, z - 1.6), (-2.2, z + 1.6)):
        board(h, 1.1, 1.0, 2.1, 1.95, paint.BARS.of(right=66, top=256))
    swept(h, 1.9, 1.6, 2.7, 5.1, .7, .75, .42, -.3, z, paint.ROOF_PLUM)
    with h.at(-1.65, 0, z + 2.2):
        h.log((0, -.2, 0), (0, 2.3, 0), .07, WOOD, END, 6)
        board(h, -.3, 1.15, .3, 2.2, paint.COAL_SIGN, .06, .06)
    # The kiln
    with h.at(3.75, 0, -2.5):
        h.round([(2.15, -.3), (2.1, .75)], paint.RUBBLE_FOOT, 16, repeat=8)
        clay = paint.WARM_CREAM.dyed(.62, .5, .42)
        h.round([(2.04, .74), (1.85, 1.6), (1.35, 2.35), (.66, 2.85), (.5, 3.4)], clay, 16, repeat=4)
        h.round([(.5, 3.4), (.62, 3.46), (.6, 3.66), (.38, 3.66), (.34, 3.2)], clay.dyed(.7, .65, .6), 10, repeat=2)
        h.disc(.38, 3.45, paint.GLOOM.dyed(.3, .3, .3), 10)
        h.burst("smoke", (0, 3.8, 0))
        with h.at(turn=-10):
            for s in (-1, 1):
                h.box((s * .62 - .2, -.3, 1.4), (s * .62 + .2, 1.35, 2.5), paint.PALE_BLOCKS.dyed(.7, .66, .62))
            h.box((-1.0, 1.35, 1.3), (1.0, 1.65, 2.6), paint.PALE_BLOCKS.dyed(.62, .58, .55), bottom=True)
            h.panel(-.42, 0, .42, 1.35, paint.BLAZE, 2.3, fit=True)
            h.burst("fire", (0, .45, 2.5))
        for k in range(5):
            h.stone(2.3 * math.sin(k * .9 + .9), .08, 2.3 * math.cos(k * .9 + .9), .3, paint.PALE_BLOCKS.dyed(.6, .58, .55))
    # Coal
    with h.at(3.4, 0, 1.6):
        h.round([(1.15, 0), (.85, .45), (.35, .8), (0, .92)], paint.LUMPS.dyed(1.5, 1.5, 1.6), 9, repeat=3, wild=.12)
        for k in range(14):
            a, r = k * 2.4, .2 + .075 * k
            h.stone(math.cos(a) * r, max(.86 - r * .62, .06), math.sin(a) * r, h.rnd(.14, .24), paint.LUMPS.dyed(1.5, 1.5, 1.6), seed=k)
        h.log((.5, .3, .6), (1.35, 1.7, .5), .045, WOOD, END, 5)
    for a, b in ((1.6, 1.3), (1.95, 2.2)):
        basket(h, a, b, .44, .5, paint.LUMPS)
        for k in range(4):
            h.stone(a + math.cos(k * 1.6) * .2, .47, b + math.sin(k * 1.6) * .2, .16, paint.LUMPS.dyed(1.5, 1.5, 1.6), seed=k)
    # The wood that waits
    log = dict(paint=paint.GREY_WOOD, end=END)
    for row, n in ((0, 5), (1, 4), (2, 3), (3, 2)):
        for k in range(n):
            y, q = .22 + row * .38, -3.3 + (k - (n - 1) / 2) * .44
            h.log((-4.75, y, q), (-2.85 - h.rnd(0, .15), y, q), .22, sides=7, **log)
    for row, n in ((0, 4), (1, 3), (2, 2)):
        for k in range(n):
            y, a = .18 + row * .32, -3.55 + (k - (n - 1) / 2) * .37
            h.log((a, y, .2), (a, y, 1.75 + h.rnd(-.12, .12)), .185, sides=7, **log)
    with h.at(-1.9, 0, 1.7):
        h.log((0, -.1, 0), (0, .6, 0), .4, sides=9, **log)
        h.log((0, .58, 0), (.42, 1.45, .1), .045, WOOD, END, 5)
        h.box((-.12, .53, -.05), (.2, .8, .05), paint.IRON)
    return h


def skinner():
    """A small hut; hides hang and are stretched all around it."""
    h = House(66)
    z = -1.9
    plinth(h, 1.5, 1.25, .25, 0, z)
    walls(h, 1.5, 1.25, .25, 2.5, 0, z, [hole(1.5, 1.1, 1.9, .25)], paint_=paint.WARM_CREAM, wood=paint.RED_BEAM, frieze=paint.FRIEZE_LINE.of(fine=110))
    with h.on((-1.5, z + 1.25), (1.5, z + 1.25)):
        gate(h, 1.5, 1.1, 1.9, .25, paint.PLAIN_DOOR, paint.RED_BEAM, out=.18)
    for a, b in (((-1.5, z - 1.25), (-1.5, z + 1.25)), ((1.5, z + 1.25), (1.5, z - 1.25))):
        with h.on(a, b):
            board(h, .8, .8, 1.7, 1.95, paint.PAPER_TALL.of(picture=paint.TRAPPER))
    swept(h, 1.5, 1.25, 2.5, 4.55, .5, .7, .4, 0, z, paint.ROOF_BROWN, r=.17, tail=.25)
    stretched(h, -2.55, 1.25, paint.BROWN_HIDE, 26)
    stretched(h, 2.6, .95, paint.GREY_HIDE, -28)
    # A pole over which two hang
    for q in (-3.1, -.6):
        h.log((2.75, -.2, q), (2.75, 2.15, q), .08, WOOD, END, 6)
    h.log((2.75, 2.0, -3.4), (2.75, 2.02, -.3), .06, paint.BAMBOO, paint.GREEN_WOOD, 6)
    hide(h, (2.75, 2.05, -3.0), (2.75, 2.05, -.75), paint.BROWN_HIDE, 1.0, tint=(.8, .75, .7))
    with h.at(1.2, 0, 1.9):
        h.log((0, -.1, 0), (0, .56, 0), .38, paint.GREY_WOOD, END, 9)
        h.box((-.28, .54, -.15), (.28, .6, .15), paint.IRON)
    basket(h, -1.35, 1.95, .4, .45, paint.BROWN_HIDE)
    jar(h, -2.4, -.6, .75, cover=False)
    lantern(h, -1.05, 1.45, z + 1.85, .5, .55)
    return h


def tannery():
    """Tubs with bark and water before the house; the hides dry in the airy storey above."""
    h = House(67)
    z = -2.9
    plinth(h, 2.6, 1.9, .35, -.3, z)
    walls(h, 2.6, 1.9, .35, 2.85, -.3, z, [hole(2.9, 1.3, 2.05, .35)], posts=(-.75, 1.35), frieze=paint.FRIEZE_LINE.of(fine=100))
    with h.on((-2.9, z + 1.9), (2.3, z + 1.9)):
        gate(h, 2.9, 1.3, 2.05, .35, out=.18)
        board(h, .5, .95, 1.4, 2.2, paint.PAPER)
        board(h, 4.05, .95, 4.95, 2.2, paint.PAPER)
    # Its loft: a floor that stands out, a rail, posts and the hides between them
    x, w, d, low, top = -.3, 2.75, 2.05, 3.0, 5.0
    h.box((x - w - .15, 2.85, z - d - .15), (x + w + .15, low, z + d + .15), WOOD, top=paint.FAIR_BOARDS, bottom=True)
    corner = [(x - w, z + d), (x + w, z + d), (x + w, z - d), (x - w, z - d)]
    for a, b in zip(corner, corner[1:] + corner[:1]):
        rail(h, a, b, low, .55, paint.RED_FRET, paint.RED_BEAM, posts=False)
        h.beam((a[0], low, a[1]), (a[0], top, a[1]), .2, .2, paint.RED_BEAM, closed=False)
        m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        h.beam((m[0], low, m[1]), (m[0], top, m[1]), .16, .16, paint.RED_BEAM, closed=False)
        h.beam((a[0], top - .1, a[1]), (b[0], top - .1, b[1]), .16, .2, paint.RED_BEAM, END)
    for k, (q, t) in enumerate(((-1.35, (1, .95, .9)), (0, (.85, .7, .55)), (1.35, (1, 1, 1)))):
        h.log((x - w, 4.6, z + q), (x + w, 4.6, z + q), .05, paint.BAMBOO, paint.GREEN_WOOD, 5)
        hide(h, (x - 2.5, 4.65, z + q), (x - .15, 4.65, z + q), paint.BROWN_HIDE if k % 2 == 0 else paint.GREY_HIDE, 1.15, tint=t)
        hide(h, (x + 2.5, 4.65, z + q), (x + .15, 4.65, z + q), paint.GREY_HIDE if k == 2 else paint.BROWN_HIDE, 1.1, tint=(.9, .8, .7))
    swept(h, w, d, top, 7.4, 1.5, .8, .5, x, z, paint.ROOF_GREEN, deep=9)
    # The tubs
    tub(h, -2.75, .95, 1.0, .75, JUICE.of(tint=(.3, .16, .08)))
    tub(h, 2.35, .95, .95, .75, JUICE.of(tint=(.42, .24, .12)))
    tub(h, 4.15, .1, .85, .8, paint.LAKE.dyed(1, .9, .75))
    h.log((1.6, .5, 1.5), (3.1, 1.3, .3), .05, paint.BAMBOO, paint.GREEN_WOOD, 5)
    hide(h, (2.0, .82, 1.55), (3.05, .82, 1.25), paint.BROWN_HIDE, .5, .1, (.7, .55, .45))
    with h.at(3.9, 0, 1.95):
        # The log over which a hide is scraped
        h.log((-.6, .15, .3), (.55, .95, -.3), .2, paint.GREY_WOOD, END)
        h.log((.42, -.1, -.05), (.4, .85, -.25), .07, WOOD, END, 5)
        hide(h, (-.45, .45, .22), (.4, 1.05, -.22), paint.GREY_HIDE, .5, .3)
    # Bark
    for k in range(3):
        h.box((3.1, .02 + .16 * k, -3.7 + .1 * k), (4.6 - .1 * k, .16 + .16 * k, -2.0), paint.GREY_WOOD)
    jar(h, -4.05, -.2, .85, cover=False)
    return h


def leather():
    """The workshop is open to its side; what it makes stands before it."""
    h = House(68)
    x, z = -.9, -3.0
    plinth(h, 2.3, 1.9, .4, x, z)
    walls(h, 2.3, 1.9, .4, 3.1, x, z, [hole(3.2, 1.35, 2.1, .4)], posts=(-.15,))
    with h.on((x - 2.3, z + 1.9), (x + 2.3, z + 1.9)):
        gate(h, 3.2, 1.35, 2.1, .4, out=.18)
        board(h, .4, 1.0, 1.95, 2.35, paint.BARS.of(right=130))
    with h.on((x - 2.3, z - 1.9), (x - 2.3, z + 1.9)):
        for m in (1.1, 2.7):
            board(h, m - .48, 1.0, m + .48, 2.4, paint.PAPER)
    swept(h, 2.3, 1.9, 3.1, 6.0, 1.1, .8, .55, x, z, paint.ROOF_BLACK)
    # The banner of the guards, for whom it works
    h.log((-3.0, -.2, .7), (-3.0, 4.6, .7), .07, WOOD, END, 6)
    h.log((-3.0, 4.35, .7), (-1.95, 4.35, .7), .05, WOOD, END, 6)
    c = paint.DRAGON_CLOTH
    for back in (False, True):
        p = [(-2.92, 2.3, .7), (-2.05, 2.3, .72), (-2.05, 4.32, .7), (-2.92, 4.32, .7)]
        uv = [c.at(0, 1), c.at(0, 0), c.at(1, 0), c.at(1, 1)]
        h.face(p[::-1] if back else p, uv[::-1] if back else uv, c.picture, solid=False)
    # The workshop
    px, pz = 3.35, -2.35
    h.box((px - 1.75, -.3, pz - 1.75), (px + 1.75, .2, pz + 1.75), paint.RUBBLE, top=paint.PALE_BLOCKS)
    pavilion(h, px, pz, 1.55, 1.55, 2.75, 4.5, paint.ROOF_BLACK, red=False)
    h.wall((px + 1.55, pz - 1.55), (px - 1.55, pz - 1.55), 2.75, paint.UPRIGHT, .2)
    h.wall((px - 1.55, pz - 1.52), (px + 1.55, pz - 1.52), 2.75, paint.UPRIGHT.dyed(.8, .78, .75), .2)
    h.box((px - 1.1, .85, pz - .55), (px + 1.0, 1.0, pz + .35), paint.FAIR_BOARDS, bottom=True)
    for sx in (-.95, .85):
        for sz in (-.45, .25):
            h.beam((px + sx, .2, pz + sz), (px + sx, .85, pz + sz), .14, .14, WOOD, closed=False)
    c = paint.RIVETED
    h.flat([(-.75, -.25), (.35, -.25), (.35, .35), (-.75, .35)], c.dyed(.95, .8, .7), (px, 1.02, pz - .1), (1, 0, 0), (0, 0, -1))
    h.box((px + .5, 1.0, pz - .2), (px + .78, 1.1, pz - .05), paint.IRON)
    for k, t in enumerate(((1, .85, .7), (.7, .5, .4), (1, .95, .85))):
        h.log((px - 1.05 + k * .45, .2, pz - 1.15), (px - 1.05 + k * .45, 1.75, pz - 1.35), .17, paint.COPPER.dyed(*t), END.dyed(*t), 8)
    hide(h, (px + .1, 2.3, pz - 1.35), (px + 1.4, 2.3, pz - 1.35), paint.BROWN_HIDE, .9, .08)
    armour(h, 2.35, 1.0, -8, 1.05)
    armour(h, 3.75, .75, 12, 1.05, metal=(.8, .62, .5))
    basket(h, 5.0, .6, .45, .5, paint.BROWN_HIDE)
    jar(h, -4.0, -.5, .8, cover=False)
    lantern(h, -1.05, 1.95, z + 2.5, .55, .55)
    return h


# By the words of the 3D view
HOUSES = {
    "small-temple": temple, "vineyard": vineyard, "winery": winery, "charburner": charburner, "skinner": skinner, "tannery": tannery,
    "leather-works": leather,
}
