# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Houses that the Africans of The Settlers II - 10th Anniversary lack, built the way its own ones are: round walls of
mud that lean inwards, roofs of straw in skirts, a porch of mud with a round-headed door.

Their door is at x = 0 and the house stands behind it; whoever comes, comes from the front."""
import math
import numpy as np
from kit import House, unit
import paint

WOOD = paint.OLD_BEAM
CLAY = paint.MUD.dyed(.92, .62, .44)
JUICE = paint.MUD.dyed(.2, .05, .16)


def lies_around(r, high, lean):
    """How far out a round wall is at each height."""
    return lambda y: r * (1 - (1 - lean) * max(y, 0) / high) + .05 * r * math.sin(math.pi * min(max(y / high, 0), 1))


def drum(h, r, high, foot=paint.DROPS, wall=paint.MUD, sides=16, gap=None, lean=.88, low=-.3):
    """A round wall; `gap`: half of an opening to the front in degrees, and how high it is. Returns how far out it is at each height."""
    out = lies_around(r, high, lean)
    top = foot.high if foot else 0
    levels = {low, 0, top, high} | ({gap[1]} if gap else set()) | {top + (high - top) * k / 3 for k in (1, 2)}
    levels = sorted(levels | {top + wall.high * k for k in range(1, 9) if top + wall.high * k < high})
    for a, b in zip(levels, levels[1:]):
        if b - a < 1e-6:
            continue
        area = foot if foot and a < top - 1e-6 and a >= 0 else wall
        base = 0 if area is foot else top
        rows = area.high
        # The part of the area that lies at this height
        v0, v1 = ((a - base) / rows, (b - base) / rows) if a >= 0 else (0, min(1, (b - a) / rows))
        n = math.floor(v0 + 1e-6)
        v0, v1 = v0 - n, min(v1 - n, 1)
        cut = area.of(bottom=area.bottom + v0 * (area.top - area.bottom), top=area.bottom + v1 * (area.top - area.bottom))
        if a < 0:
            cut = cut.dyed(.7, .7, .7)
        wide = gap[0] if gap else 0
        repeat = max(1, round(2 * math.pi * r * (1 - wide / 180) / area.wide))
        repeat = min((q for q in range(1, sides + 1) if sides % q == 0), key=lambda q: abs(q - repeat))
        rings, cut = [(out(a), a), (out(b), b)], cut.of(fine=cut.fine * .01)
        h.round(rings, cut, sides, repeat, half=(wide, 360 - wide) if gap else None)
        if gap and b > gap[1] + 1e-6:
            # Above the opening, with the same corners as below it
            part = min(1, 2 * math.pi * r * wide / 180 / area.wide)
            h.round(rings, cut.of(right=cut.left + part * (cut.right - cut.left)), 2, 1, half=(-wide, wide))
    return out


def skirt(h, r0, y0, r1, y1, cloth, sides, tint=(1, 1, 1), split=2):
    """Straw from `r0`, `y0` up to `r1`, `y1`; each side carries the whole piece."""
    picture, l0, r_0, l1, r_1, low, top = cloth
    m0, m1, w0, w1 = (l0 + r_0) / 2, (l1 + r_1) / 2, r_0 - l0, r_1 - l1
    ratio = r1 / r0
    w0, w1 = (w0, w0 * ratio) if w1 / w0 > ratio else (w1 / max(ratio, 1e-6), w1)
    n = sides * split
    sheet, long = h.sheet(), math.hypot(r0 - r1, y1 - y0)
    for i in range(n):
        a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
        s, t = i % split / split, (i % split + 1) / split
        if i // split % 2:
            s, t = 1 - s, 1 - t
        points = [(math.sin(a) * r0, y0, math.cos(a) * r0), (math.sin(b) * r0, y0, math.cos(b) * r0), (math.sin(b) * r1, y1, math.cos(b) * r1), (math.sin(a) * r1, y1, math.cos(a) * r1)]
        uv = [(m0 + (s - .5) * w0, low), (m0 + (t - .5) * w0, low), (m1 + (t - .5) * w1, top), (m1 + (s - .5) * w1, top)]
        normals = [unit((math.sin(q) * (y1 - y0), r0 - r1, math.cos(q) * (y1 - y0))) for q in (a, b, b, a)]
        arc = (b - a) * (r0 + r1) / 2
        lies = [(i * arc, 0), (i * arc + arc, 0), (i * arc + arc, long), (i * arc, long)]
        some = [0, 1, 2, 3] if r1 > 1e-3 else [0, 1, 2]
        h.face([points[k] for k in some], [uv[k] for k in some], picture, tint, [normals[k] for k in some], sheet=sheet, lies=[lies[k] for k in some])


def thatch(h, r, low, top, wall=None, skirts=3, sides=10, bend=1.25, tip=.12, knob=True, split=2):
    """A roof in skirts from `r` at its edge, `low`, to its top; `wall`: how far out the wall below it is, `bend`: 1 for a cone, more for a dome."""
    y = lambda q: top - (top - low) * q ** bend
    marks = {1: (1, tip), 2: (1, .5, tip), 3: (1, .66, .36, tip)}[skirts]
    for k, (a, b) in enumerate(zip(marks, marks[1:])):
        # Its lower edge hangs over the skirt below it
        out = 0 if k == 0 else .16
        slope = (y(b) - y(a)) / (r * (a - b))
        cloth = paint.SKIRTS[max(skirts - 1 - k, 0) if skirts > 1 else 0]
        shade = (1, 1, 1) if k == 0 else (1.0, .98, .95)
        edge = y(a) + out * .5 - slope * out * .5
        skirt(h, a * r + out, edge, b * r, y(b), cloth, sides, shade, split)
        if k:
            # What one sees below that edge, and through its gaps
            h.round([(a * r, y(a) - .02), (a * r * .84, y(a) + slope * a * r * .16 - .04)], paint.STRAW_WALL.dyed(.6, .55, .5), sides * split, repeat=sides // 2)
            h.round([(a * r - .1, y(a) - .14), (a * r + out * .8, edge + .1)], paint.STRAW_WALL.dyed(.5, .45, .4), sides * split, repeat=sides // 2)
    n = sides * split
    h.round([((wall or r * .8) * .92, low + .16), (r * .985, low + .1)], paint.STRAW_WALL.dyed(.5, .45, .4), n, repeat=sides // 2)
    # The knot above
    h.round([(tip * r * 1.35, y(tip) - .12), (tip * r * 1.1, y(tip) + .1), (tip * r * .5, y(tip) + .3), (0, y(tip) + .36)], paint.STRAW_WALL.dyed(.85, .7, .5), 9, repeat=3)
    if knob:
        h.log((0, y(tip) + .2, 0), (.03, y(tip) + 1.0, 0), .07, WOOD, sides=6)
        h.ball(.03, y(tip) + .95, 0, .17, paint.BONE, 7, 4, high=1.25)
    return y(tip) + .3


def arch(wide, high, rise, n=8):
    """A round-headed outline, from its left lower corner to the right one and over the top back."""
    a = np.linspace(0, math.pi, n + 1)
    return [(-wide / 2, 0), (wide / 2, 0)] + [(math.cos(q) * wide / 2, high - rise + math.sin(q) * rise) for q in a]


def porch(h, z, wide=1.25, high=2.1, deep=1.0, top=None, broad=None, picture=paint.BONE_DOOR, mud=paint.MUD, half=False, trim=True, step=True, low=0.0):
    """Stands out from the wall with its front at `z`: mud with a round top, and in it the door. `half`: only its left half opens."""
    broad, top = broad or wide + .8, top or high + .5
    with h.at(0, low, z):
        outer = arch(broad, top, min(broad / 2, top - .4))
        mud = mud.of(fine=48)
        h.flat(outer, mud, holes=[(-wide / 2, 0, wide / 2, high)])
        for (a, b), (c, e) in zip(outer[1:], outer[2:]):
            d = np.array([c - a, e - b, 0])
            long = float(np.linalg.norm(d))
            if long > 1e-6:
                h.flat([(0, 0), (deep, 0), (deep, long), (0, long)], mud, (a, b, 0), (0, 0, -1), d)
        h.flat([(-deep, 0), (0, 0), (0, outer[-1][1]), (-deep, outer[-1][1])], mud, (-broad / 2, 0, 0), (0, 0, 1))
        name, l, t, r, b, rise = picture
        k = high / (b - t)
        n = 8
        shape = arch(wide, high, rise * k, n)
        uv = [(l + (p[0] / wide + .5) * (r - l), b - p[1] / k) for p in shape]
        h.hollow(-wide / 2, 0, wide / 2, high, .9)
        def leaf(points, uv):
            h.face([(p[0], p[1], -.14) for p in points], uv, name)
            h.face([(p[0], p[1], -.2) for p in points[::-1]], uv[::-1], name)
        if half:
            m = 2 + n // 2
            left, right = [0, *range(m, len(shape))], [*range(1, m + 1)]
            foot, there = (0, 0), (l + r) / 2
            with h.moving("door", "swing", (-wide / 2, 0, -.14), (0, 1, 0), 100, .5):
                leaf([shape[0], foot] + [shape[i] for i in left[1:]], [uv[0], (there, b)] + [uv[i] for i in left[1:]])
            leaf([foot] + [shape[i] for i in right], [(there, b)] + [uv[i] for i in right])
        else:
            with h.moving("door", "swing", (-wide / 2, 0, -.14), (0, 1, 0), 100, .5):
                leaf(shape, uv)
        # What the hole takes too much
        line = shape[2:]
        for s in (-1, 1):
            side = [v for v in line if v[0] * s >= -1e-6]
            for p, q in zip(side, side[1:]):
                t3 = [(s * wide / 2, high, 0), (*p, 0), (*q, 0)]
                area = np.cross(np.subtract(t3[1], t3[0]), np.subtract(t3[2], t3[0]))[2]
                if abs(area) < 1e-6:
                    continue
                t3 = t3 if area > 0 else t3[::-1]
                h.face(t3, [mud.at(.5 + v[0] / mud.wide, v[1] / mud.high) for v in t3], mud.picture, mud.tint)
        # Around the door: its inner side, and a painted line
        whole = [(-wide / 2, 0)] + line[::-1] + [(wide / 2, 0)]
        away = [(-1, 0)] + [(-math.cos(q), math.sin(q)) for q in np.linspace(0, math.pi, n + 1)] + [(1, 0)]
        wide_ = .24
        line2 = [(p[0] + v[0] * wide_, p[1] + v[1] * wide_) for p, v in zip(whole, away)]
        far = 0.0
        for i in range(len(whole) - 1):
            p, q = whole[i], whole[i + 1]
            long = math.dist(p, q)
            if long < 1e-6:
                continue
            h.face([(*q, 0), (*p, 0), (*p, -.14), (*q, -.14)], [mud.at(min(1, long / mud.wide), 0), mud.at(0, 0), mud.at(0, .1), mud.at(min(1, long / mud.wide), .1)], mud.picture, tuple(.75 * v for v in mud.tint))
            if trim:
                c = paint.ZIGZAG
                pieces = max(1, round(long / .75))
                for j in range(pieces):
                    a0, a1 = j / pieces, (j + 1) / pieces
                    mix = lambda u, v, f: (u[0] + (v[0] - u[0]) * f, u[1] + (v[1] - u[1]) * f, .03)
                    u0 = far + long / pieces * j
                    u1, f = u0 + long / pieces, math.floor(u0 / 1.5 + 1e-6) * 1.5
                    u0, u1 = (u0 - f) / 1.5, min(1, (u1 - f) / 1.5)
                    h.face([mix(p, q, a0), mix(p, q, a1), mix(line2[i], line2[i + 1], a1), mix(line2[i], line2[i + 1], a0)],
                           [c.at(u0, 0), c.at(u1, 0), c.at(u1, 1), c.at(u0, 1)], c.picture, c.tint)
            far += long
        if step:
            h.box((-wide / 2 - .3, -.3, 0), (wide / 2 + .3, .06, .55), paint.STONES)
        h.entry = h.world((0, 0, .5)).tolist()


def shutter(h, x, y, size=1.0, z=.05):
    """A round window with its shutter closed, on the wall one works on."""
    picture, corners = paint.ROUND_SHUTTER
    k = size / 160
    p = [((a - 323) * k + x, (260 - b) * k + y) for a, b in corners]
    h.face([(a, b, z + .1) for a, b in p], corners, picture)
    for (a, b), (c, e), u, v in zip(p, p[1:] + p[:1], corners, corners[1:] + corners[:1]):
        h.face([(a, b, z - .3), (c, e, z - .3), (c, e, z + .1), (a, b, z + .1)], [WOOD.at(0, 0), WOOD.at(.1, 0), WOOD.at(.1, 1), WOOD.at(0, 1)], WOOD.picture, WOOD.tint)


def on(h, out, angle, y, lean=6.0):
    """Works on a round wall, `angle` to the left of its front as one looks at it from outside, at the height `y`."""
    a = math.radians(angle)
    return h.at(math.sin(a) * out(y), y, math.cos(a) * out(y), turn=angle, lean=-lean)


def mask(h, x, y, z, size=2.0, lean=0.0, turn=0.0):
    """A face of painted wood, its middle comes forward; `y`: its lower end."""
    picture, line = paint.HALF_MASK
    k = size / 136
    with h.at(x, y, z, turn=turn, lean=lean):
        deep = lambda px: .26 * size * (1 - ((63 - px) / 58) ** 2) * .8
        for s in (-1, 1):
            for (a, b), (c, d) in zip(line, line[1:]):
                p = [(s * (63 - a) * k, (305 - b) * k, deep(a)), (s * (63 - c) * k, (305 - d) * k, deep(c)), (0, (305 - d) * k, deep(63)), (0, (305 - b) * k, deep(63))]
                uv = [(a, b), (c, d), (63, d), (63, b)]
                keep = [i for i in range(4) if not any(np.allclose(p[i], p[j]) for j in range(i))]
                p, uv = [p[i] for i in keep], [uv[i] for i in keep]
                if len(p) < 3:
                    continue
                if s > 0:
                    p, uv = p[::-1], uv[::-1]
                h.face(p, uv, picture)
            # Its edge
            for (a, b), (c, d) in zip(line, line[1:]):
                p = [(s * (63 - a) * k, (305 - b) * k, deep(a)), (s * (63 - a) * k, (305 - b) * k, -.12), (s * (63 - c) * k, (305 - d) * k, -.12), (s * (63 - c) * k, (305 - d) * k, deep(c))]
                h.face(p if s < 0 else p[::-1], [WOOD.at(*e) for e in ((0, 0), (0, 1), (.1, 1), (.1, 0))], WOOD.picture, WOOD.tint)


def skull(h, x, y, z, size=.8, horns=True, turn=0.0, lean=0.0):
    """Of a cow, looks to the front; `y`: its lower end."""
    c = paint.HALF_SKULL
    w = size * .48
    with h.at(x, y, z, turn=turn, lean=lean):
        for s in (-1, 1):
            # Along the outline of the bone: a skull on a stake has no wall behind it
            line = ((.04, .025), (.24, .025), (.42, .25), (.66, .29), (.85, .5), (.85, .78), (.55, .93), (.04, .94))
            p = [(s * w * u, size * v, (1 - u) * (.14 + .08 * v) * size - .02 * u * v) for u, v in line]
            uv = [c.at(u, v) for u, v in line]
            if s < 0:
                p, uv = p[::-1], uv[::-1]
            h.face(p, uv, c.picture, (1, 1, 1))
            if horns:
                line = [(s * w * .5, size * .86), (s * w * 1.35, size * .98), (s * w * 1.75, size * 1.3), (s * w * 1.6, size * 1.65)]
                for i, (a, b) in enumerate(zip(line, line[1:])):
                    h.log((*a, .02), (*b, .02), size * (.1 - .027 * i), paint.BONE, paint.BONE, 6, .72 if i < 2 else .1)


def skin(h, half, x, y, z, high=1.6, turn=0.0, lean=0.0, tint=(1, 1, 1), sag=.05):
    """Both halves of a skin that hangs; `y`: its lower end. Seen from both sides."""
    w = high * abs(half.right - half.left) / abs(half.bottom - half.top)
    with h.at(x, y, z, turn=turn, lean=lean):
        for s in (-1, 1):
            p = [(0, 0, sag), (s * w, 0, -sag), (s * w, high, -sag), (0, high, sag)]
            uv = [half.at(0, 0), half.at(1, 0), half.at(1, 1), half.at(0, 1)]
            if s < 0:
                p, uv = p[::-1], uv[::-1]
            h.face(p, uv, half.picture, tint, solid=False)
            h.face([(a, b, c - .02) for a, b, c in p[::-1]], uv[::-1], half.picture, tuple(.6 * t for t in tint), solid=False)


def sheet(h, corners, c, tint=(1, 1, 1), rows=3, sag=.12):
    """Cloth or leather between four places: left below, right below, right above, left above. Seen from both sides."""
    a, b, d, e = (np.asarray(q, float) for q in corners)
    n = unit(np.cross(b - a, e - a))
    at = lambda u, v: a + (b - a) * u + (e - a) * v + (a - b + d - e) * u * v - np.array([0, sag * math.sin(math.pi * v), 0])
    for j in range(rows):
        v0, v1 = j / rows, (j + 1) / rows
        for u0, u1 in ((0, .5), (.5, 1)):
            p = [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)]
            uv = [c.at(u0, v0), c.at(u1, v0), c.at(u1, v1), c.at(u0, v1)]
            h.face(p, uv, c.picture, tint)
            h.face([q - n * .03 for q in p[::-1]], uv[::-1], c.picture, tuple(.55 * t for t in tint))


def rack(h, x, z, half, turn=0.0, high=1.9, tint=(1, 1, 1)):
    """Three sticks and a skin that is stretched between them."""
    w = (high - .45) * abs(half.right - half.left) / abs(half.bottom - half.top) + .16
    with h.at(x, 0, z, turn=turn, lean=-10):
        for s in (-1, 1):
            h.log((s * w * 1.08, -.1, 0), (s * w * .98, high + .3, 0), .065, WOOD, sides=6)
        for y in (.28, high + .02):
            h.log((-w - .25, y, 0), (w + .25, y + .04, 0), .06, WOOD, sides=6)
        skin(h, half, 0, .38, .07, high - .45, tint=tint)
        for s in (-1, 1):
            for y, u in ((.55, .75), (high - .35, .6)):
                h.string((s * w * u, y, .04), (s * w, y + .12, .02), .045, paint.ROPE)


def jar(h, x, z, size=1.0, y=0.0, tint=(.92, .62, .44), what=None, band=True):
    """Clay, with a painted line around its belly."""
    c = paint.MUD.of(fine=90).dyed(*tint)
    with h.at(x, y, z, turn=h.rnd(0, 360), size=size):
        h.round([(.22, 0), (.42, .28), (.46, .5)], c, 10, repeat=2)
        if band:
            h.round([(.46, .5), (.43, .68)], paint.ZIGZAG, 10, repeat=2)
        h.round([(.43, .68) if band else (.46, .5), (.26, .9), (.2, 1.0), (.27, 1.1)], c, 10, repeat=2)
        h.disc(.24, 1.05, what or paint.HOLLOW.dyed(.4, .3, .3), 9)


def basket(h, x, z, r=.45, high=.55, y=0.0, what=None):
    with h.at(x, y, z, turn=h.rnd(0, 360)):
        h.round([(r * .74, 0), (r, high)], paint.WICKER.of(fine=80), 10, repeat=2)
        h.round([(r, high), (r * .88, high), (r * .84, high * .75)], paint.WICKER.of(fine=80).dyed(.8, .8, .8), 10, repeat=2)
        h.disc(r * .9, high * .8, what or paint.HOLLOW.dyed(.5, .4, .4), 10)


def pole(h, x, z, high=2.2, size=.7, turn=0.0):
    """A stake with a skull on it."""
    h.log((x, -.2, z), (x + h.rnd(-.06, .06), high, z), .1, sides=7)
    with h.at(x, 0, z, turn=turn):
        skull(h, 0, high - size * .75, .1, size)


def shield(h, x, y, size=1.2, z=.06, roll=0.0):
    """Oval, of leather, with crossed bones; `y`: its middle."""
    picture, mx, my, rx, ry = paint.BONE_SHIELD
    k = size / (2 * ry)
    a = np.linspace(0, 2 * math.pi, 13)[:-1]
    with h.at(x, y, z, roll=roll):
        rim = [(math.cos(q) * rx, math.sin(q) * ry) for q in a]
        for p, q in zip(rim, rim[1:] + rim[:1]):
            h.face([(0, 0, .16 * size), (p[0] * k, p[1] * k, 0), (q[0] * k, q[1] * k, 0)], [(mx, my), (mx + p[0], my - p[1]), (mx + q[0], my - q[1])], picture, (1.0, 1.0, 1.0),
                   [(0, 0, 1), unit((p[0], p[1] * .7, 60)), unit((q[0], q[1] * .7, 60))])
            h.face([(p[0] * k, p[1] * k, -.06), (q[0] * k, q[1] * k, -.06), (q[0] * k, q[1] * k, 0), (p[0] * k, p[1] * k, 0)], [WOOD.at(*e) for e in ((0, 0), (.05, 0), (.05, 1), (0, 1))], WOOD.picture, (.6, .5, .45))


def leaves(h, x, y, z, wide, high, turn=0.0, lean=0.0, tint=(1, 1, 1), both=True):
    a = paint.LEAVES
    with h.at(x, y, z, turn=turn, lean=lean):
        p = [(-wide / 2, 0, 0), (wide / 2, 0, 0), (wide / 2, high, 0), (-wide / 2, high, 0)]
        uv = [a.at(0, 0), a.at(1, 0), a.at(1, 1), a.at(0, 1)]
        up = np.tile(unit((0, .5, .8)), (4, 1))
        h.face(p, uv, a.picture, tint, up, solid=False)
        if both:
            h.face(p[::-1], uv[::-1], a.picture, tuple(.8 * t for t in tint), up * (1, 1, -1), solid=False)


def grapes(h, x, y, z, size=.2, tint=(.2, .07, .26)):
    b = paint.MUD.dyed(*tint)
    for dx, dy, r in ((-.45, 0, .62), (.45, -.05, .62), (.05, -.8, .6), (0, -1.5, .42)):
        h.ball(x + dx * size, y + dy * size, z + (.3 if dx < .1 else 0) * size, r * size, b, 5, 3)


def tub(h, x, z, r=1.0, high=.8, what=JUICE, mud=None, sides=14):
    """Round and open: a basin of mud, or staves with rings of rope."""
    with h.at(x, 0, z):
        side = mud or paint.OLD_BOARDS.of(fine=90)
        h.round([(r * 1.06 if mud else r * .95, -.25), (r, high)], side, sides, repeat=sides // 2)
        h.round([(r, high), (r * .84, high), (r * .82, high * .7)], (mud or WOOD).dyed(.9, .9, .9), sides, repeat=sides // 2)
        h.disc(r * .84, high * .8, what, sides)
        if not mud:
            for y in (.2, high - .2):
                h.round([(r * 1.0, y - .06), (r * 1.01, y + .06)], paint.ROPE, sides, repeat=sides // 2)


def temple():
    """A round sanctuary below a high roof, its porch carries the mask; two small shrines beside it."""
    h = House(41)
    z, r = -4.7, 3.1
    with h.at(0, 0, z):
        h.round([(4.75, -.3), (4.6, .28)], paint.MUD_BRICKS, 20, repeat=10)
        h.round([(4.6, .28), (4.1, .3)], paint.FLAGS, 20, repeat=10)
        h.round([(4.1, .3), (4.0, .56)], paint.MUD_BRICKS, 20, repeat=10)
        h.round([(4.0, .56), (2.8, .58)], paint.FLAGS, 20, repeat=10)
    with h.at(0, .56, z):
        out = drum(h, r, 4.0, sides=18, gap=(20, 2.1), low=0)
        with h.at(roll=2.0, lean=-1.0):
            top = thatch(h, 4.35, 3.35, 8.7, out(3.6), sides=12, bend=1.12, tip=.09)
        for a in (62, 118, 180, 242, 298):
            with on(h, out, a, 2.6):
                shutter(h, 0, 0, .95)
        porch(h, 4.35, 1.95, 2.05, 1.7, top=5.1, broad=3.1, picture=paint.SKULL_DOOR, half=True, step=False)
        mask(h, 0, 2.5, 4.38, 2.25, lean=3)
        for s in (-1, 1):
            # Torches beside the door
            h.log((s * 1.28, 1.5, 4.36), (s * 1.42, 2.15, 4.62), .07, WOOD, sides=6)
            h.ball(s * 1.44, 2.25, 4.66, .14, paint.EMBERS, 6, 3)
            h.burst("fire", (s * 1.44, 2.3, 4.66))
    # Steps up to it
    for k in range(3):
        h.box((-1.45, -.3, -.4), (1.45, .56 - .19 * k, .1 + .34 * k), paint.STONES, top=paint.FLAGS)
    for s in (-1, 1):
        with h.at(s * 4.75, 0, -1.7):
            o = drum(h, 1.05, 2.0, foot=paint.GREEN_FOOT.of(fine=92), sides=12, lean=.86)
            with h.at(roll=-s * 3):
                thatch(h, 1.65, 1.75, 3.9, o(1.9), skirts=2, sides=8, bend=1.1, tip=.14, knob=False)
            with on(h, o, 0, .55, 8):
                h.panel(-.36, 0, .36, .95, paint.HOLLOW.dyed(.35, .3, .3), .02, fit=True)
                skull(h, 0, .95, .1, .5)
                jar(h, 0, .3, .5, -.5)
        pole(h, s * 2.15, .75, 2.3, .8, turn=s * 14)
    # The altar
    with h.at(-3.7, 0, 1.5):
        h.round([(.95, -.2), (.85, .22), (.7, .26), (.62, .8), (.85, .98)], paint.MUD.dyed(.95, .85, .75), 12, repeat=3)
        h.round([(.85, .98), (.7, .98), (.6, .84)], paint.MUD.dyed(.7, .6, .55), 12, repeat=3)
        h.disc(.66, .9, paint.EMBERS, 12)
        h.burst("fire", (0, 1.0, 0))
        h.round([(.64, .5), (.655, .72)], paint.ZIGZAG, 12, repeat=4)
    for x, q, s in ((3.3, 1.3, 1.05), (4.15, 1.0, .9), (3.8, 1.9, .8)):
        jar(h, x, q, s)
    h.entry = [0, 0, .9]
    return h


def vineyard():
    """Two round huts that lean on each other, vines on a trellis beside them and the tub in which grapes are trodden."""
    h = House(42)
    with h.at(0, 0, -3.4):
        out = drum(h, 2.45, 3.3, sides=16, gap=(17, 2.12))
        with h.at(roll=3, lean=1):
            thatch(h, 3.55, 2.75, 7.2, out(2.9), sides=10, bend=1.2, tip=.1)
        for a in (-62, 120, 180, -120):
            with on(h, out, a, 2.3):
                shutter(h, 0, 0, .8)
        porch(h, 2.95, 1.25, 2.1, 1.0, top=2.75)
        skull(h, 0, 2.62, 3.0, .6)
    with h.at(3.55, 0, -4.1):
        o = drum(h, 1.6, 2.5, foot=paint.BOARD_FOOT, sides=14)
        with h.at(roll=-4):
            thatch(h, 2.4, 2.1, 4.9, o(2.3), skirts=2, sides=8, bend=1.25, tip=.14)
        with on(h, o, 20, 1.35):
            shutter(h, 0, 0, .8)
        with on(h, o, 100, 1.35):
            shutter(h, 0, 0, .8)
    # The trellis
    for x in (-5.9, -3.7):
        for z in (-4.8, -2.3, .1, 2.4):
            h.log((x, -.3, z), (x + h.rnd(-.1, .1), 2.75, z + h.rnd(-.1, .1)), .12, WOOD, sides=6, thin=.85)
            leaves(h, x + .02, 0, z + .14, .9, 1.8 + h.rnd(0, .7), turn=h.rnd(-40, 40))
        h.log((x, 2.82, -5.2), (x, 2.78, 2.8), .1, WOOD, sides=6)
    for z in np.linspace(-4.9, 2.6, 8):
        h.log((-6.3, 2.98, z), (-3.3, 2.98, z + h.rnd(-.15, .15)), .07, WOOD, sides=5)
    for k, z in enumerate((-4.0, -2.3, -.6, 1.1)):
        for x in (-5.5, -4.2):
            leaves(h, x + h.rnd(-.15, .15), 3.08 + h.rnd(0, .16), z + 1.5 + h.rnd(-.1, .1), 1.9, 2.1, lean=-86 + h.rnd(-6, 4), turn=h.rnd(-14, 14), tint=(1, 1, .9) if k % 2 else (.86, .95, .8))
    for x, z in ((-5.6, 2.75), (-4.8, 2.75), (-4.0, 2.75), (-5.7, .6), (-4.1, -1.2), (-3.3, 1.4), (-3.3, -.4), (-3.3, -2.4)):
        grapes(h, x, 2.6, z, .24)
    for x in (-5.5, -4.2):
        leaves(h, x, 1.75, 2.86, 1.7, 1.35, both=False)
    for z in (1.6, -.4):
        leaves(h, -6.35, 1.75, z, 1.8, 1.35, turn=-90, both=False)
        leaves(h, -3.25, 1.75, z, 1.8, 1.35, turn=90, both=False)
    # The tub
    tub(h, 3.7, .7, 1.2, .85)
    for k in range(9):
        a, r = k * 2.4, .25 + .08 * k
        grapes(h, 3.7 + math.cos(a) * r, .82, .7 + math.sin(a) * r, .24, (.24, .08, .3) if k % 3 else (.36, .45, .12))
    for x, z in ((5.4, .0), (5.35, 1.2)):
        basket(h, x, z, .48, .58, what=JUICE)
        for k in range(4):
            grapes(h, x + math.cos(k * 1.7) * .22, .66, z + math.sin(k * 1.7) * .22, .17)
    jar(h, 1.9, .2, .95)
    jar(h, 2.35, -.7, 1.1)
    h.entry = [0, 0, .1]
    return h


def winery():
    """A house with a terrace and a little tower on it; the press stands below an awning of leather."""
    h = House(43)
    with h.at(0, 0, -2.6, roll=1):
        out = drum(h, 2.5, 3.7, sides=16, gap=(24, 2.0), lean=.9)
        # The terrace, with ends of beams that stand out below it
        e = out(3.7)
        h.round([(e, 3.7), (e + .06, 4.15), (e - .22, 4.18), (e - .3, 3.6)], paint.MUD, 16, repeat=8)
        h.disc(e - .1, 3.62, paint.FLAGS.dyed(.9, .8, .7), 16)
        for k in range(14):
            a = 2 * math.pi * (k + .5) / 14
            h.log((math.sin(a) * (e - .1), 3.42, math.cos(a) * (e - .1)), (math.sin(a) * (e + .5), 3.4, math.cos(a) * (e + .5)), .1, WOOD, paint.RINGS, 6)
        with h.at(-.45, 3.6, -.55):
            o = drum(h, 1.35, 1.9, foot=None, sides=12, lean=.92, low=0)
            with h.at(roll=5):
                thatch(h, 2.05, 1.6, 3.9, o(1.7), skirts=2, sides=8, bend=1.3, tip=.13)
            with on(h, o, 8, .95):
                shutter(h, 0, 0, .75)
        jar(h, 1.3, .85, 1.0, 3.62)
        jar(h, .75, 1.35, .8, 3.62)
        jar(h, 1.55, -.1, .85, 3.62)
        for a in (-68, 115, 180, -120):
            with on(h, out, a, 2.45):
                shutter(h, 0, 0, .85)
    porch(h, -.1, 1.9, 1.95, 1.0, top=2.75, broad=2.65, picture=paint.SKULL_DOOR, half=True)
    # The awning
    for x, z, y in ((2.5, .9, 2.55), (4.75, .9, 2.35), (4.75, -3.6, 2.5)):
        h.log((x, -.3, z), (x + h.rnd(-.08, .08), y, z), .12, sides=7)
    h.log((2.2, 2.52, .9), (5.1, 2.35, .9), .09, WOOD, sides=6)
    sheet(h, ((5.15, 2.28, 1.35), (5.15, 2.42, -4.1), (1.75, 3.75, -3.7), (1.75, 3.65, .8)), paint.SEWN, rows=4, sag=.22)
    # The press: a screw between two posts pushes a board on the grapes
    with h.at(3.5, 0, -.9):
        h.round([(1.15, -.2), (1.1, .3)], paint.MUD_BRICKS, 12, repeat=4)
        h.disc(1.1, .3, paint.FLAGS, 12)
        h.round([(.68, .3), (.72, 1.1)], paint.OLD_BOARDS.of(fine=100), 12, repeat=3)
        for y in (.45, .95):
            h.round([(.73, y - .06), (.74, y + .06)], paint.ROPE, 12, repeat=3)
        h.disc(.7, 1.0, JUICE, 12)
        for s in (-1, 1):
            h.log((s * .95, .1, 0), (s * .95, 2.35, 0), .13, sides=7)
        h.beam((-1.2, 2.1, 0), (1.2, 2.1, 0), .36, .32, WOOD, paint.RINGS)
        with h.moving("work", "spin", (0, 0, 0), (0, 1, 0), 360, 6):
            h.round([(.12, 1.2), (.12, 2.5)], paint.ROPE.of(fine=40), 8, repeat=1)
            h.log((-.75, 1.6, 0), (.75, 1.6, 0), .055, WOOD, sides=6)
            h.round([(.6, 1.08), (.6, 1.2), (0, 1.22)], WOOD, 12, repeat=3)
    tub(h, 3.45, .75, .42, .5)
    # What is ready
    for x, z, s in ((-2.9, .55, 1.15), (-2.15, .95, 1.0), (-3.5, 1.2, .95), (-2.75, 1.6, .85)):
        jar(h, x, z, s)
    h.barrel(2.2, 2.1, .42, 1.0, wood=paint.OLD_BOARDS.of(fine=100))
    h.barrel(3.1, 2.3, .4, .95, wood=paint.OLD_BOARDS.of(fine=100), open=JUICE)
    h.entry = [0, 0, .5]
    return h


def charburner():
    """A hut of stakes between its kiln of mud, the wood it burns and the coal it has made."""
    h = House(44)
    with h.at(0, 0, -3.1):
        out = drum(h, 2.0, 2.6, foot=None, wall=paint.PALISADE.of(fine=52), sides=16, gap=(20, 2.02), lean=.94)
        for y in (.7, 2.1):
            q = out(y) + .05
            h.round([(q, y - .07), (q, y + .07)], paint.ROPE, 16, repeat=8, half=(20, 340) if y < 2 else None)
        with h.at(roll=-3):
            thatch(h, 3.0, 2.2, 5.8, out(2.4), sides=10, bend=1.35, tip=.11)
        with on(h, out, -58, 1.3, 2):
            shutter(h, 0, 0, .75, .08)
    porch(h, -.55, 1.2, 2.0, 1.0, top=2.5, mud=paint.MUD.dyed(.8, .72, .66), trim=False)
    skull(h, 0, 2.38, -.5, .55)
    # The kiln
    with h.at(3.7, 0, -2.5):
        clay = paint.MUD_BRICKS.dyed(.82, .7, .62)
        h.round([(2.15, -.3), (2.12, .8), (1.85, 1.7), (1.3, 2.5), (.68, 2.95), (.52, 3.5)], clay, 16, repeat=4)
        h.round([(.52, 3.5), (.64, 3.56), (.62, 3.75), (.4, 3.75), (.36, 3.3)], clay.dyed(.6, .55, .5), 12, repeat=2)
        h.disc(.4, 3.5, paint.HOLLOW.dyed(.3, .3, .3), 10)
        h.burst("smoke", (0, 3.9, 0))
        h.round([(1.98, 1.28), (1.88, 1.6)], paint.ZIGZAG.dyed(.8, .7, .65), 16, repeat=8)
        with h.at(turn=-10):
            p = arch(1.5, 1.6, .75, 8)
            h.flat(p, clay, (0, 0, 2.45), holes=[(-.42, .1, .42, 1.0)])
            for (a, b), (c, e) in zip(p[1:], p[2:] + p[:1]):
                d = np.array([c - a, e - b, 0])
                long = float(np.linalg.norm(d))
                if long > 1e-6 and (b > 0 or e > 0):
                    h.flat([(0, 0), (1.2, 0), (1.2, long), (0, long)], clay, (a, b, 2.45), (0, 0, -1), d)
            h.panel(-.42, .1, .42, 1.0, paint.EMBERS, 2.3, fit=True)
            h.burst("fire", (0, .45, 2.5))
        for k in range(6):
            h.stone(2.15 * math.sin(k * .8 + 1.1), .08, 2.15 * math.cos(k * .8 + 1.1), .32, paint.STONES)
    # Coal
    coal = paint.CARBON.dyed(1, 1, 1)
    with h.at(3.5, 0, 1.5):
        h.round([(1.15, 0), (.85, .45), (.35, .8), (0, .92)], coal, 9, repeat=3, wild=.12)
        for k in range(14):
            a, r = k * 2.4, .2 + .075 * k
            h.stone(math.cos(a) * r, max(.86 - r * .62, .06), math.sin(a) * r, h.rnd(.14, .24), coal, seed=k)
        h.log((.5, .3, .6), (1.35, 1.7, .5), .045, WOOD, sides=5)
    for a, b in ((1.7, 1.7), (2.1, 2.5)):
        basket(h, a, b, .44, .55, what=coal)
        for k in range(4):
            h.stone(a + math.cos(k * 1.6) * .2, .52, b + math.sin(k * 1.6) * .2, .16, coal, seed=k)
    # The wood that waits
    h.pile(-4.5, -2.7, 2.6, .24, 4, 5, turn=90)
    for s in (-1, 1):
        for z in (-3.6, -1.8):
            h.log((-4.5 + s * 1.32, -.2, z), (-4.5 + s * 1.36, 2.1, z), .09, WOOD, sides=6)
    h.pile(-3.6, 1.0, 1.7, .2, 3, 4, turn=8)
    with h.at(-1.9, 0, 1.5):
        h.log((0, -.1, 0), (0, .62, 0), .42, sides=9)
        h.log((0, .6, 0), (.42, 1.45, .1), .045, WOOD, sides=5)
        h.box((-.12, .55, -.05), (.2, .82, .05), paint.IRON)
    h.entry = [0, 0, .05]
    return h


def skinner():
    """A small hut of straw; skins are stretched all around it."""
    h = House(45)
    with h.at(0, 0, -1.75):
        out = drum(h, 1.65, 2.1, foot=None, wall=paint.STRAW_WALL.of(fine=60), sides=14, gap=(23, 1.92), lean=.95)
        for y in (.45, 1.55):
            q = out(y) + .04
            h.round([(q, y - .06), (q, y + .06)], paint.ROPE, 14, repeat=7, half=(23, 337))
        with h.at(roll=4):
            thatch(h, 2.45, 1.75, 4.7, out(2.0), skirts=2, sides=9, bend=1.35, tip=.12, knob=False)
        with on(h, out, 180, 1.1, 3):
            shutter(h, 0, 0, .7, .08)
    porch(h, .3, 1.15, 1.9, 1.0, top=2.35, broad=1.85, trim=False)
    skull(h, 0, 2.1, .36, .75)
    rack(h, -2.75, 1.3, paint.ZEBRA, 24)
    rack(h, 2.7, .75, paint.TIGER, -26)
    rack(h, 2.75, -1.7, paint.LEOPARD, -58, 1.8)
    # One lies over the roof
    skin(h, paint.LEOPARD, -1.35, 2.3, .15, 1.5, turn=-38, lean=-42)
    with h.at(1.35, 0, 1.75):
        h.log((0, -.1, 0), (0, .58, 0), .4, sides=9)
        h.box((-.28, .56, -.15), (.28, .62, .15), paint.IRON)
    jar(h, -2.55, -.35, .85)
    basket(h, -1.6, 2.15, .4, .45, what=paint.HIDE.dyed(.8, .6, .5))
    h.entry = [0, 0, .8]
    return h


def tannery():
    """Basins with bark and water before a house of bricks; the hides dry on its roof."""
    h = House(46)
    with h.at(0, 0, -2.7):
        out = drum(h, 2.7, 3.1, foot=None, wall=paint.MUD_BRICKS, sides=16, gap=(15.5, 2.12), lean=.94)
        e = out(3.1)
        h.round([(e, 3.1), (e + .1, 3.2), (e + .1, 3.45), (e - .2, 3.48), (e - .25, 3.0)], paint.MUD, 16, repeat=8)
        h.disc(e - .1, 3.12, paint.OLD_BOARDS.dyed(.85, .8, .75), 16)
        for k in range(12):
            a = 2 * math.pi * (k + .5) / 12
            h.log((math.sin(a) * (e - .1), 2.85, math.cos(a) * (e - .1)), (math.sin(a) * (e + .5), 2.83, math.cos(a) * (e + .5)), .1, WOOD, paint.RINGS, 6)
        # The posts, a ring of sticks and the hides between them
        n = 6
        at = [(math.sin(2 * math.pi * (k + .5) / n) * 2.15, math.cos(2 * math.pi * (k + .5) / n) * 2.15) for k in range(n)]
        hides = ((paint.HALF_HIDE, (1, .95, .9)), (paint.ZEBRA, (1, 1, 1)), (paint.HALF_HIDE, (.8, .62, .5)), (paint.TIGER, (1, 1, 1)), (paint.HALF_HIDE, (.95, .8, .65)), (paint.HALF_HIDE, (.75, .6, .5)))
        for k in range(n):
            (x, z), (u, w) = at[k], at[(k + 1) % n]
            h.log((x, 3.1, z), (x, 5.35, z), .11, sides=7)
            h.log((x, 5.0, z), (u, 5.0, w), .07, WOOD, sides=6)
            mx, mz, a = (x + u) / 2, (z + w) / 2, math.degrees(math.atan2(x + u, z + w))
            half, tint = hides[k]
            high = 1.55
            skin(h, half, mx * 1.04, 3.42, mz * 1.04, high, turn=a, tint=tint)
        h.disc(2.6, 5.2, paint.STRAW_WALL.dyed(.4, .36, .32), 12, down=True)
        with h.at(roll=2):
            thatch(h, 3.1, 4.95, 7.6, 2.3, skirts=2, sides=10, bend=1.2, tip=.1)
        for a in (-60, 60, 125, 180, -125):
            with on(h, out, a, 1.7, 3):
                shutter(h, 0, 0, .85)
    porch(h, .35, 1.25, 2.1, 1.0, top=2.75)
    # A shelter with bark, to the right
    with h.at(3.65, 0, -2.9):
        for x, z in ((1.2, 1.4), (1.2, -1.5), (-1.0, 1.4)):
            h.log((x, -.3, z), (x, 2.0 if x > 0 else 2.8, z), .1, sides=7)
        sheet(h, ((1.6, 1.95, 1.8), (1.6, 1.95, -1.9), (-1.3, 3.05, -1.8), (-1.3, 3.05, 1.7)), paint.SEWN.dyed(1.0, .95, .85), rows=3)
        h.pile(.1, 0, 2.3, .2, 4, 5, turn=90)
    mud = paint.MUD.dyed(.95, .85, .75)
    tub(h, -2.7, 1.7, 1.05, .7, paint.LAKE.dyed(.75, .36, .16), mud)
    tub(h, 2.45, 1.55, 1.0, .7, paint.LAKE.dyed(.5, .2, .1), mud)
    tub(h, 4.5, .9, .8, .85, paint.LAKE.dyed(1, .75, .5), mud)
    for x, z in ((-2.7, 1.7), (2.45, 1.55)):
        with h.at(x, 0, z):
            h.round([(1.045, .22), (1.03, .46)], paint.ZIGZAG, 14, repeat=7)
    skin(h, paint.HALF_HIDE, 2.45, .02, 2.62, .78, lean=-14, tint=(.8, .62, .48))
    h.log((1.7, .5, 2.1), (3.2, 1.2, .9), .05, WOOD, sides=5)
    with h.at(4.4, 0, 2.6):
        # A log over which a hide is scraped
        h.log((-.55, .1, .35), (.55, .95, -.35), .2)
        h.log((.45, -.1, -.05), (.42, .85, -.28), .07, WOOD, sides=5)
        skin(h, paint.HALF_HIDE, 0, .42, .22, .95, lean=-62, turn=28, tint=(.95, .8, .66))
    jar(h, -3.9, .5, .95)
    h.entry = [0, 0, .85]
    return h


def cuirass(h, x, y, z, turn=0.0, tint=(1, 1, 1), size=1.0):
    """A breastplate of leather on a stand, a collar of teeth and strips of skin below it."""
    c = paint.HIDE.dyed(*tint)
    with h.at(x, y, z, turn=turn, size=size):
        h.log((0, 0, 0), (0, 1.0, 0), .07, WOOD, sides=6)
        h.beam((-.4, .05, 0), (.4, .05, 0), .14, .1, WOOD)
        h.beam((0, .05, -.4), (0, .05, .4), .14, .1, WOOD)
        h.round([(.36, .85), (.4, 1.1), (.48, 1.55), (.4, 1.85), (.2, 1.95), (.16, 1.92)], c, 10, repeat=2)
        h.disc(.18, 1.92, paint.HOLLOW.dyed(.4, .3, .3), 8)
        for k in range(10):
            with h.at(turn=36 * k + 18):
                h.panel(-.11, .45, .11, .9, paint.ZEBRA.of(top=200, bottom=280, right=40) if k % 2 else c.dyed(.7, .7, .7), .39, fit=True)
        h.round([(.42, .84), (.43, .96)], paint.ZIGZAG, 10, repeat=5)
        for k in range(9):
            a = math.radians(k * 20 - 80)
            h.round_at((math.sin(a) * .47, 1.5 - .1 * math.cos(a), math.cos(a) * .47), [(0, 0), (.035, .14)], paint.BONE, 5)


def leather():
    """The workshop is a tent of leather beside the house; shields hang on the wall."""
    h = House(47)
    with h.at(0, 0, -2.8):
        out = drum(h, 2.35, 3.4, foot=paint.GREEN_FOOT, sides=16, gap=(18, 2.12))
        with h.at(roll=-3, lean=-1):
            thatch(h, 3.4, 2.9, 7.1, out(3.0), sides=10, bend=1.3, tip=.1)
        with on(h, out, -52, 1.75):
            shield(h, 0, 0, 1.5, .08, 8)
        with on(h, out, -100, 1.9):
            shield(h, 0, 0, 1.3, .08, -10)
        for a in (180, -145):
            with on(h, out, a, 2.1):
                shutter(h, 0, 0, .85)
    porch(h, .2, 1.25, 2.1, 1.0, top=2.85, broad=2.2)
    shield(h, 0, 2.95, .95, .22)
    # The tent
    for x, z, y in ((2.6, .25, 2.7), (4.85, .1, 2.3), (4.85, -4.3, 2.4)):
        h.log((x, -.3, z), (x + h.rnd(-.08, .08), y, z), .12, sides=7)
    h.log((2.2, 2.68, .2), (5.2, 2.28, .1), .08, WOOD, sides=6)
    sheet(h, ((5.35, 2.2, .75), (5.35, 2.3, -4.8), (1.65, 3.9, -4.4), (1.65, 3.9, .3)), paint.SEWN.dyed(1.05, .95, .85), rows=4, sag=.25)
    # In it: a table with leather and tools, rolls and a stretched hide
    h.box((2.3, .85, -2.5), (4.4, 1.0, -1.4), paint.OLD_BOARDS)
    for x in (2.45, 4.25):
        for z in (-2.35, -1.55):
            h.log((x, -.1, z), (x, .85, z), .08, WOOD, sides=6)
    skin(h, paint.HALF_HIDE, 3.1, 1.03, -1.5, .95, lean=-89, tint=(1, .8, .62), sag=0)
    h.box((3.9, 1.0, -1.9), (4.15, 1.12, -1.75), paint.IRON)
    for k, t in enumerate(((1, .8, .62), (.75, .5, .36), (1, .9, .75))):
        h.log((2.4 + k * .5, 0, -4.0), (2.4 + k * .5, 1.6, -4.3), .2, paint.HIDE.dyed(*t), paint.RINGS.dyed(*t), 8)
    with h.at(5.3, 0, -2.2, turn=90):
        sheet(h, ((-1.6, .5, 0), (1.6, .5, 0), (1.4, 2.0, 0), (-1.4, 2.0, 0)), paint.SEAM, rows=2, sag=0)
    cuirass(h, 2.4, .02, 1.6, -10)
    cuirass(h, 3.75, .02, 1.25, 12, (.75, .55, .42))
    rack(h, -3.3, .7, paint.HALF_HIDE, 24, 1.9, (.95, .75, .58))
    jar(h, -2.2, 1.6, .8)
    basket(h, 4.9, 1.5, .45, .5, what=paint.HIDE.dyed(.9, .7, .55))
    h.entry = [0, 0, .7]
    return h


# By the words of the 3D view
HOUSES = {
    "small-temple": temple, "vineyard": vineyard, "winery": winery, "charburner": charburner, "skinner": skinner, "tannery": tannery,
    "leather-works": leather,
}
