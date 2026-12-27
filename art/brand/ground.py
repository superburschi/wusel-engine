# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""What lies behind the page where one chooses a game: a wide, calm land, seen from high above.
blender -b --python ground.py -- OUT.png [percent] [samples] [size=WIDTHxHEIGHT] [from=COLUMN: only the page right of it, to try something]
From left to right, each below the sign of its game: a castle on its hill, a harbour with ships, a fir forest with a woodcutter's
clearing, a desert with pyramids, green land with the black earth of the Dark Tribe in it.
Writes the land with a clear sky (OUT.png), how far away everything is (OUT.npy), where the sea is (OUT-sea.npy)
and where one sees the bare ground (OUT-bare.npy);
ground_finish.py paints the air.

Places are told as the page sees them: u and y are pixels of a page of 1920 x 1080, whatever the size of the picture (a wider
one shows more land left and right); d is how far away something is, in units."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from games import *
from ground_finish import F, HIGH, LINE, dark, fractal, green, inside, smooth, track

U0, U1 = -540, 2460                                         # the land that is made
MIST = 40000.0


def far(y):
    """The distance of level ground in row y."""
    return HIGH * F / (y - LINE)


def between(a, b, c, e, x):
    return smooth(a, b, x) * (1 - smooth(c, e, x))


def ridged(X, d, scale, seed, octaves):
    return np.clip(1 - np.abs(2 * fractal(X, d, scale, seed, octaves) - 1) * 2, 0, 1)


def mound(H, u, d, X, at_u, at_d, rx, ry, top, flat=.5):
    """A hill whose top is level: something stands on it."""
    q = np.hypot((X - (at_u - 960) * at_d / F) / rx, (d - at_d) / ry)
    q = q + (fractal(X, d, 420, 51, 4) - .5) * .5 * smooth(flat * .9, flat * 1.5, q)     # no two sides alike
    k = 1 - smooth(flat, 1, q)
    return H * (1 - k) + top * k


CASTLE, CLEARING, PYRAMID, TEMPLE = (318, 3300), (965, 3820), (1306, far(806)), (1620, far(796))


def near_to(u, d, at_, rx, ry=None):
    """1 at a place, 0 beyond so many units around it."""
    return np.exp(-(np.hypot((u * d - at_[0] * at_[1] - 960 * (d - at_[1])) / F / rx, (d - at_[1]) / (ry or rx))) ** 6)


def wander(u, d):
    """No border between two lands is straight."""
    X = (u - 960) * d / F
    return 210 * (fractal(X * .3, d, 760, 17, 4) - .5) + 60 * (fractal(X, d, 260, 19, 4) - .5)


def shape(u, d, X):
    """The land: how high, how many units into the sea, and what covers it."""
    left = track(d, (1500, 520), (2400, 510), (3000, 520), (3600, 500), (4400, 488), (5200, 480), (7000, 560), (12000, 620), (30000, 740), (60000, 800))
    right = track(d, (1500, 600), (2400, 640), (3000, 700), (3600, 735), (4400, 752), (5200, 765), (6500, 830), (8000, 960), (12000, 1160), (30000, 1220), (60000, 1250))
    sea = np.minimum(u - left, right - u) * d / F * .7 + (fractal(X, d, 1100, 7, 6) - .5) * 900 * smooth(5000, 11000, d) + (fractal(X, d, 380, 8, 5) - .5) * 170
    inland = smooth(0, 2600, -sea)
    roll = fractal(X, d * .9, 1500, 3, 6)
    ash, four = dark(u, d, X), green(u, d, X)
    v = u - wander(u, d) - track(d, (2400, 1196), (4000, 1176), (12000, 1230), (30000, 1290))
    desert = smooth(-60, 34, v + 70 * (fractal(X, d, 150, 18, 4) - .5)) * (1 - four)
    wide = smooth(6500, 12000, d)                            # far away the dunes end slowly, before the mountains
    dunes = desert * (1 - wide) + wide * smooth(-60, 60, v) * (1 - smooth(60, 380, v)) * (1 - four)
    H = 30 + (roll - .36) * 420 * smooth(60, 1500, -sea) + (fractal(X, d, 300, 4, 4) - .5) * 40
    H = H - smooth(-10, 60, inside(u, d, X)) * 9              # the black earth lies a little lower than the grass
    H = H + inland * smooth(8000, 19000, d) * (300 + 2200 * ridged(X, d, 5600, 26, 6) ** 2)
    # dunes: one side is steep
    t = (X * .35 + d * .5) / np.interp(d, [2400, 6000, 14000], [330, 620, 1500]) + fractal(X, d, 800, 12, 3) * 2.2
    t = t - np.floor(t)
    dune = np.where(t < .74, t / .74, (1 - t) / .26)
    dune = 20 + dune * dune * (3 - 2 * dune) * np.interp(d, [2400, 4000, 8000, 16000], [22, 40, 130, 420])
    H = H * (1 - dunes) + dune * dunes
    top = HIGH + (LINE - 150 - 95 * fractal(u + 9000, d * .02, 170, 27, 5)) * d / F     # nothing stands behind the words
    H = np.where(d > 5000, top - np.logaddexp(0, (top - H) / 260) * 260, H)
    hill = near_to(u, d, CASTLE, 470)
    for at_, rx, ry, z in ((CASTLE, 460, 480, 172), ((452, 4250), 330, 420, 34), (CLEARING, 420, 700, 36), (PYRAMID, 420, 420, 34), (TEMPLE, 420, 420, 60)):
        H = mound(H, u, d, X, *at_, rx, ry, z)
    H = np.maximum(H, 8) * smooth(0, 200, -sea) + 3 - smooth(-14, 30, sea) * 28
    steep = smooth(.30, .55, fractal(X, d, 700, 31, 5)) * smooth(330, 800, H) + smooth(1000, 1700, H)
    steep = steep + hill * smooth(.42, .56, fractal(X, d, 170, 32, 4)) * between(40, 70, 120, 160, H) * .9
    rock_ = np.clip(steep * (1 - desert) * (1 - ash), 0, 1)
    way = track(d, (2300, 20), (2600, 110), (2900, 215), (3150, 292), (3300, 318), (3500, 372), (3800, 420), (4200, 452))
    road = (1 - smooth(9, 22, np.abs(u - way) * d / F + (fractal(X, d, 40, 5) - .5) * 14)) * (d < 4200)
    road = np.maximum(road, near_to(u, d, CLEARING, 190, 330) * smooth(.42, .58, fractal(X, d, 150, 74, 4)) * .8)
    return dict(H=H, sea=sea, road=road, ash=ash, sand=np.maximum(smooth(-40, -12, sea) * (1 - ash), desert), rock=rock_)


def look(u, d):
    u, d = np.atleast_1d(np.asarray(u, float)), np.atleast_1d(np.asarray(d, float))
    return shape(u[None], d[None], (u[None] - 960) * d[None] / F)


def on(u, d, z=None):
    return P((u - 960) * d / F, d, float(look(u, d)["H"][0, 0]) if z is None else z)


def smooth_far(m):
    """Waves that are smaller than a pixel would only be noise, and so would the sand below deep water."""
    n, l = m.node_tree.nodes, m.node_tree.links
    next(x for x in n if x.type == "MAP_RANGE").inputs["To Max"].default_value = 1
    c, q = n.new("ShaderNodeCameraData"), n.new("ShaderNodeMapRange")
    for k, v in zip(("From Min", "From Max", "To Min", "To Max"), (900, 4500, .38, .015)):
        q.inputs[k].default_value = v
    l.new(c.outputs["View Distance"], q.inputs["Value"])
    l.new(q.outputs[0], next(x for x in n if x.type == "BUMP").inputs["Strength"])
    return m


def ground():
    d, ds = 1500.0, []
    while d < 90000:
        ds.append(d)
        d += min(d * .009, d * d / (HIGH * F) * 2.0)
    U, D = np.meshgrid(np.arange(U0, U1, 3.0), np.array(ds))
    X = (U - 960) * D / F
    q = shape(U, D, X)
    q["road"] = np.maximum(q["road"], q["ash"])              # (its colour comes later, but it is no grass)
    n, m = U.shape
    pts = np.stack([RIGHT.x * X + AWAY.x * D, RIGHT.y * X + AWAY.y * D, q["H"]], -1).reshape(-1, 3)
    f = np.arange(n * m).reshape(n, m)
    f = np.stack([f[:-1, :-1], f[:-1, 1:], f[1:, 1:], f[1:, :-1]], -1).reshape(-1, 4)
    o = Land.surface(None, "ground", pts, f, {k: q[k] for k in ("road", "sand", "rock")})
    o.pass_index = 2
    o.data.materials.append(ground_material(dict(grass=[(34, 52, 24), (58, 80, 34), (86, 102, 46), (120, 122, 64)], rock=[(40, 40, 42), (82, 80, 78), (132, 126, 118)],
                                                 sand=[(128, 108, 78), (170, 146, 106), (202, 178, 134)], earth=[(70, 56, 42), (112, 92, 68), (146, 124, 94)])))
    pts = pts.copy()
    pts[:, 2] = -5
    f = f[(q["sea"].ravel()[f] > -60).any(1)]
    o = Land.surface(None, "sea", pts, f, dict(deep=np.clip(q["sea"] / 150, -1, 1)))
    o.data.materials.append(smooth_far(water_material()))
    o.pass_index = 1
    print("land", n * m, flush=True)


def wood(cols, count, seed, near, end, where, sizes, sand=.4):
    """Thousands of trees: every one stands on a face of its own, whose size and turn it takes."""
    rng = np.random.RandomState(seed)
    n = max(count * 10, 40000)
    d = np.sqrt(near ** 2 + rng.rand(n) * (end ** 2 - near ** 2))
    u = rng.uniform(U0, U1, n)
    q = look(u, d)
    ok = (q["road"][0] < .3) & (q["sand"][0] < sand) & (q["sea"][0] < -40) & (rng.rand(n) < where(u, d))
    k = np.nonzero(ok)[0][:count]
    X, D, H = (u[k] - 960) * d[k] / F, d[k], q["H"][0, k] - 3
    kind, w, s = rng.randint(len(cols), size=len(k)), rng.rand(len(k)) * 6.28, rng.uniform(*sizes, len(k)) * .5
    for j, col in enumerate(cols):
        i = kind == j
        c = np.stack([RIGHT.x * X[i] + AWAY.x * D[i], RIGHT.y * X[i] + AWAY.y * D[i], H[i]], -1)
        a, b, z = np.cos(w[i]) * s[i], np.sin(w[i]) * s[i], np.zeros(i.sum())
        pts = np.stack([c + np.stack(v, -1) for v in ((a - b, b + a, z), (-a - b, -b + a, z), (-a + b, -b - a, z), (a + b, b - a, z))], 1).reshape(-1, 3)
        o = Land.surface(None, f"wood{seed}-{j}", pts, np.arange(len(pts)).reshape(-1, 4), {})
        o.instance_type, o.use_instance_faces_scale, o.show_instancer_for_render = "FACES", True, False
        for t in col.objects:
            e = bpy.data.objects.new(t.name + "w", t.data)
            e.matrix_local = t.matrix_world
            bpy.context.scene.collection.objects.link(e)
            e.parent = o
    print("wood", len(k), "of", count, flush=True)


# ---- what stands on it -----------------------------------------------------------------------------------------------

def castle():
    """A keep, four round towers and the walls between them."""
    for a, b in around(-46, -46, 46, 46):
        ashlar("stone", a, b, 0, 34, 7, 12, 5, None, WARM, bevel=1)
        d, o = face(a, b)
        for i in range(7):
            box("stone", V((*a, 33)) + d * (8 + i * 12) - o * 5, d * 7, o * 6, UP * 8, .8, .3, tint=rnd.choice(WARM))
    core("dark", -40, -40, 40, 40, 0, 30)
    for x, y, q, h in ((-46, -46, 15, 54), (46, -46, 14, 48), (-46, 46, 14, 50), (46, 46, 15, 62)):
        round_tower(x, y, q, h, "tile", 30, rows=5)
    round_tower(8, 8, 23, 100, "tile", 42, rows=7)
    round_tower(-16, 14, 12, 82, "tile", 30, rows=5)


def columns():
    """A house of the gods: steps, columns around it, a low roof."""
    for i in range(4):
        q = 66 - 5 * i
        core("slab", -q, -q * .62, q, q * .62, i * 5 - 4, i * 5 + 5)
    core("lime", -38, -20, 38, 20, 20, 66)
    where = [(-45.5 + i * 13, y) for i in range(8) for y in (-29, 29)] + [(x, y) for x in (-45.5, 45.5) for y in (-14.5, 0, 14.5)]
    for x, y in where:
        tube("slab", [V((x, y, 20)), V((x, y, 64))], [3.6, 3.0], 9, tint=(1.05, 1.0, .92))
    core("slab", -51, -34, 51, 34, 64, 72)
    for s in (-1, 1):
        for k in range(26):
            x = -54 + 108 * k / 26
            piece("tile", [V((x, s * 38, 71)), V((x + 4.4, s * 38, 71)), V((x + 4.4, 0, 94)), V((x, 0, 94))][::s], [(0, 1, 2, 3)], vary=.25, tint=(.95, .62, .48))
        piece("slab", [V((s * 51, -34, 72)), V((s * 51, 34, 72)), V((s * 51, 0, 92))][::s], [(0, 1, 2)], vary=0)


def black():
    material("black", [(20, 18, 18), (48, 42, 38), (86, 76, 66)], (.12, .12, .12), 6, (.3, .7), .9, .7, crevice=.9)
    material("hide", [(22, 17, 15), (54, 42, 33), (98, 78, 58)], (.2, .2, .2), 5, (.3, .7), .8, .7, crevice=.9)
    material("tusk", [(156, 146, 122), (206, 198, 176), (236, 230, 214)], (.2, .2, .2), 4, (.3, .7), .4, .5)
    material("stake", [(84, 52, 28), (140, 90, 48), (188, 132, 76)], (.4, .4, .08), 5, (.3, .7), .6)
    material("paint", [(110, 22, 14), (168, 40, 24)], (.2, .2, .2), 4, (.3, .7), .4)
    material("ember", [(255, 62, 8), (255, 128, 28)], (.2, .2, .2), 2, (.3, .7), 0, glow=5)


def horn(points, q, mat):
    tube(mat, points, [q * (1 - .93 * i / (len(points) - 1)) for i in range(len(points))], 9)


def ring(mat, q, z, thick):
    tube(mat, [polar(i * 7.5, q, z) for i in range(49)], thick, 6, wobble=.05)


def scales(q0, z0, q1, z1, rows):
    """A roof of round shingles."""
    for i in range(rows):
        t = i / rows
        q, z = q0 + (q1 - q0) * t, z0 + (z1 - z0) * t
        n = max(6, round(q * 6.28 / 9))
        for k in range(n):
            o = polar(360 * (k + i % 2 * .5) / n)
            down = (o * (q0 - q1) - UP * (z1 - z0)).normalized()
            out_ = (o * (z1 - z0) + UP * (q0 - q1)).normalized()
            rock("hide", o * q + UP * z, (5.2, 7.4, 1.8), 1, .15, axes=(o.cross(UP), down, out_), vary=.6)
    lathe("black", [(q0 - 2, z0 - 3), (q1, z1)], 24, vary=0)


def bowl(o, z):
    """Fire on a post."""
    tube("stake", [o, o + UP * z], [2.4, 2], 7)
    rock("black", o + UP * (z + 2), (6, 6, 4), 1, .1)
    rock("ember", o + UP * (z + 6), (4, 4, 6), 1, .4)


def dark_temple():
    """A round yard within a fence of stakes; in its middle a tower with a roof like a pine cone, out of which tusks grow."""
    black()
    lathe("black", [(82, -8), (78, 22), (70, 24), (67, 6), (0, 6)], 40, lambda w, i: 1.5 * math.sin(11 * w), vary=.2)
    for i in range(20):
        o = polar(i * 18)
        box("black", o * 76 - o.cross(UP) * 3 - UP * 6, o.cross(UP) * 6, o * 7, UP * r(30, 34), .8, .5, vary=.4)
    for i in range(72):
        o = polar(i * 5 + r(-1, 1))
        tube("stake", [o * 74 + UP * 20, o * r(88, 95) + UP * r(37, 44)], [1.9, .5], 6, vary=.4)
    ring("tusk", 80, 28, 1.7)
    ring("tusk", 73, 25, 1.4)
    lathe("black", [(33, 4), (25, 30), (27, 50), (38, 60)], 24, lambda w, i: 1.6 * math.sin(8 * w), vary=.25)
    scales(42, 58, 13, 100, 7)
    lathe("paint", [(14, 97), (12, 112), (15, 114)], 20)
    scales(17, 112, 3, 134, 4)
    for i in range(8):
        horn([polar(i * 45 + 9, 12 + 7 * k - .7 * k * k, 112 + 6 * k) for k in range(5)], 2.4, "tusk")
    for i in range(6):
        o = polar(i * 60 + 24)
        horn([o * (30 + 8.5 * k) + UP * (58 - 5.5 * k + 1.15 * k * k) for k in range(7)], 7.5, "tusk")
    # the way in, under ribs, towards us
    o = -AWAY * .94 - RIGHT * .34
    s = o.cross(UP).normalized()
    for k in range(4):
        c = o * (72 + 13 * k)
        for e in (-1, 1):
            tube("tusk", [c + s * e * 15 * math.cos(a) ** .7 + UP * (38 - 2 * k) * math.sin(a) for a in (0, .4, .8, 1.15, 1.45)], [3, 2.8, 2.4, 1.9, 1.2], 7)
    piece("stake", [c_ + UP * z for c_, z in ((o * 66 - s * 10, 7), (o * 122 - s * 13, 1), (o * 122 + s * 13, 1), (o * 66 + s * 10, 7))], [(0, 1, 2, 3)], vary=0)
    for w in (14, 122, 196, 300):
        with at(*polar(w, 52)[:2]):
            bowl(V((0, 0, 4)), 13)


def mushroom_farm():
    """A crooked horn of hides on posts, wound round with a pale band; a lantern hangs at its door."""
    black()
    bend = lambda t: RIGHT * (30 * t ** 2.2 - 11 * math.sin(3.1 * t)) + UP * (12 + 92 * t)
    wide = lambda t: 31 * (1 - t) ** .72 + 2 + 3 * math.sin(3.1 * t)
    for i in range(9):
        w = polar(i * 40 + 5)
        tube("stake", [w * 25 - UP * 3, w * 28 + UP * 17], [2.6, 2.3], 7, vary=.35)
    lathe("black", [(24, -3), (24, 16)], 18, vary=0)
    for i in range(9):                                       # each hide hangs over the one below it
        a, b = i / 9, (i + 1.25) / 9
        tube("hide", [bend(a) - UP * 2, bend((a + b) / 2), bend(min(b, 1))], [wide(a) + 3, wide((a + b) / 2), max(1, wide(min(b, 1)) - 1.5)], 16, wobble=.05, vary=.5, tint=(.95, 1.05, .8))
    band = []
    for i in range(110):
        t = i / 109 * .97
        band.append(bend(t) + polar(250 + 1330 * t, wide(t) + 2.6))
    tube("tusk", band, [2.2 - 1.2 * i / 109 for i in range(110)], 6)
    for i in range(4):
        horn([bend(.70 + .08 * i) + (UP * .8 - RIGHT) * k * (4.6 - .5 * i) + UP * .35 * k * k for k in range(5)], 2.6, "tusk")
    p = -AWAY * 26 + RIGHT * 22
    tube("stake", [p - RIGHT * 14 + UP * 34, p + RIGHT * 4 + UP * 40, p + RIGHT * 15 + UP * 37], [2.2, 1.9, 1.2], 7)
    rock("ember", p + RIGHT * 15 + UP * 29, (5, 5, 6.5), 1, .1)


def cap(name, high, q, lean=0.0):
    material("cap", [(66, 58, 22), (128, 112, 46), (188, 172, 92)], (.2, .2, .2), 5, (.3, .7), .3, .45, crevice=.7)
    material("cap2", [(140, 146, 136), (196, 202, 190), (232, 234, 222)], (.2, .2, .2), 5, (.3, .7), .3, .45, crevice=.7)
    material("stem", [(118, 104, 82), (178, 164, 134), (216, 206, 178)], (.5, .5, .08), 5, (.3, .7), .7)
    tube("stem", [V((0, 0, -3)), V((lean * .4, 0, high * .5)), V((lean, 0, high))], [q * .30, q * .22, q * .2], 8)
    with at(lean, 0):
        lathe(name, [(q * .2, high - q * .1), (q, high - q * .28), (q * .97, high), (q * .74, high + q * .36), (q * .38, high + q * .56), (0, high + q * .62)], 16, lambda w, i: q * .04 * math.sin(3 * w), vary=.3)


def dead_tree(seed_=1):
    """A crooked tree without leaves; long lichen hangs from its boughs."""
    material("dead", [(48, 28, 20), (104, 62, 42), (150, 98, 68)], (.6, .6, .1), 5, (.3, .7), .8)
    material("lichen", [(70, 72, 24), (122, 122, 46), (166, 164, 78)], (.4, .4, .1), 4, (.3, .7), .3)
    rng = random.Random(seed_)

    def limb(at_, way, long, q, deep):
        pts = [at_]
        for i in range(5):
            way = (way + V((rng.uniform(-.38, .38), rng.uniform(-.38, .38), rng.uniform(-.16, .16)))).normalized()
            pts.append(pts[-1] + way * long / 5)
        tube("dead", pts, [q * (1 - .13 * i) for i in range(6)], 6)
        for k in range(3 if deep else 0):
            a = rng.uniform(0, 6.28)
            limb(pts[2 + k], (way * .35 + V((math.cos(a), math.sin(a), .4))).normalized(), long * .66, q * .55, deep - 1)
        for p in pts[2:] if deep < 2 else ():
            if rng.random() < .62:
                h = min(rng.uniform(9, 27), p.z - 3)
                if h > 4:
                    e = V((rng.uniform(-1, 1), rng.uniform(-1, 1), 0))
                    tube("lichen", [p, p + e * .6 - UP * h * .5, p + e - UP * h], [1.0, 1.25, .35], 4, vary=.4)
    limb(V((0, 0, -2)), UP, 40, 5.6, 2)


def heath(seed_=1):
    """The only trees that thrive there: round and purple."""
    material("heath", [(58, 18, 46), (112, 40, 92), (158, 84, 138)], (.3, .3, .3), 4, (.3, .7), .5)
    tube("dead", ((0, 0, -2), (1, 1, 14), (0, 0, 30)), [3.6, 2.6, 1.8], 7)
    for i in range(6):
        c = polar(i * 137.5, 9 * math.sqrt(i / 3), 36 + r(-4, 7))
        rock("heath", c, (9, 9, 8), 1, .3, tint=(.5, .5, .5), vary=0)
        leaves("heath", [c + V((r(-1, 1), r(-1, 1), r(-.5, 1))).normalized() * 10 * r(.86, 1.15) for _ in range(120)], 4, [(1, 1, 1), (1.25, 1.1, 1.2), (.7, .7, .75)])


def pale_rock(seed_=1):
    """Grey stone, split upright."""
    material("pale", [(92, 94, 96), (150, 152, 150), (204, 204, 198)], (.16, .16, .05), 7, (.3, .7), 1.0, .9)
    for i in range(7):
        k = 1 - i / 8
        p = polar(i * 137.5 + seed_ * 31, 5.4 * math.sqrt(i) * 1.7)
        rock("pale", p + UP * 14 * k * k, (8 * k + 3, 7 * k + 3, 34 * k * k + 4), .55, .55, vary=.25, smooth=False)


def stump_():
    tube("bark", ((0, 0, -3), (0, 0, 5), (0, 0, 15)), [12, 9, 8], 12, caps="cut", wobble=.05)


def lands():
    ground()
    p = plants()
    rng = random.Random(5)
    turn = math.degrees(math.atan2(RIGHT.y, RIGHT.x))        # what looks along x looks to the right then
    # I
    put(thing("castle", castle), on(*CASTLE) - UP * 5, 8, 1.55)
    for u, d, a in ((150, 3650, 30), (118, 3900, 95), (196, 3950, 60), (90, 3600, 10)):
        put(thing("cottage", cottage), on(u, d) - UP * 3, a, .62)
    # II
    put(thing("columns", columns), on(434, 4560) - UP * 3, 25, 1.15)
    for u, d, a in ((470, 4180, 20), (432, 4120, 100), (452, 3900, 60), (398, 4330, 40), (476, 3780, 10)):
        put(thing("cottage", cottage), on(u, d) - UP * 3, a, .66)
    put(thing("jetty", houses.jetty, 190, 30), on(498, 4060, 2), turn + 180, 1.0)
    put(thing("jetty", houses.jetty, 190, 30), on(494, 3800, 2), turn + 180, .8)
    ship_at(P((620 - 960) * far(764) / F, far(764), -5), 206, 1.3)
    ship_at(P((690 - 960) * far(676) / F, far(676), -5), 160, 1.0)
    # Widelands
    put(thing("cottage", cottage), on(1000, far(748)) - UP * 3, 30, .95)
    put(thing("logs", houses.stacks, "logs", 0, 0), on(932, far(762)), 10, 1.5)
    put(thing("logs", houses.stacks, "logs", 0, 0), on(1052, far(778)), 70, 1.3)
    for i in range(26):
        u, d = CLEARING[0] + rng.uniform(-105, 105), CLEARING[1] + rng.uniform(-420, 420)
        if math.hypot(u - 1000, (d - far(748)) / 3) > 45:
            put(thing("stump", stump_), on(u, d), rng.uniform(0, 360), rng.uniform(.8, 1.3))
    # III
    put(thing("pyramid", pyramid), on(*PYRAMID) - UP * 8, 12, 2.2)
    put(thing("pyramid", pyramid), on(1402, far(712)) - UP * 8, 12, 1.5)
    for u, y, k in ((1206, 800, 1.2), (1222, 812, .95), (1196, 822, 1.05), (1238, 700, 1.0), (1226, 694, 1.2), (1250, 690, .8), (1392, 832, 1.1), (1410, 822, 1.25), (1424, 838, .9),
                    (1190, 960, 1.1), (1212, 975, 1.3), (1360, 1010, 1.2), (1384, 1000, .95)):
        put(thing("palm", palm), on(u, far(y)) - UP * 2, u * 7, k)
    # IV
    put(thing("dark-temple", dark_temple), on(*TEMPLE) - UP * 4, 0, 1.68)
    lamp(on(TEMPLE[0], TEMPLE[1], 60), 900000, (1, .48, .16), 12)
    farms = [(u, far(y)) for u, y in ((1738, 706), (1768, 846), (1868, 762), (1672, 968), (1826, 992), (1580, 690), (1960, 860))]
    for i, (u, d) in enumerate(farms):
        put(thing("mushroom-farm", mushroom_farm), on(u, d) - UP * 2, (-14, 9, 24, -6, 15, 3, -20)[i], 1.35)
    within = lambda u, d: inside(u, d, (u - 960) * d / F)
    round_ = lambda u, d, q: np.min([np.hypot((u - a) * b / F, d - b) for a, b in farms] + [np.hypot((u - TEMPLE[0]) * d / F, d - TEMPLE[1]) - 170], 0) < q
    noise = lambda u, d, s, k=41: fractal((u - 960) * d / F, d, s, k, 4)
    wood([thing("cap1", cap, "cap", 15, 11, 2), thing("cap2", cap, "cap", 11, 9, -2), thing("cap3", cap, "cap2", 11, 9, 1), thing("cap4", cap, "cap", 18, 13, -3)], 520, 13, 2000, 6000,
         lambda u, d: (within(u, d) > 25) * (round_(u, d, 270) * ~round_(u, d, 58) * .24 + .008), (.7, 1.3), 2)
    wild = lambda u, d: (within(u, d) > 20) * ~round_(u, d, 120)
    wood([thing(f"dead{i}", dead_tree, i) for i in range(5)], 270, 11, 1900, 9000, lambda u, d: wild(u, d) * (.03 + .42 * smooth(.50, .58, noise(u, d, 260, 45))), (1.0, 1.7), 2)
    wood([thing(f"pale{i}", pale_rock, i) for i in range(4)], 95, 12, 1900, 9000, lambda u, d: wild(u, d) * (.008 + .28 * smooth(.60, .66, noise(u, d, 300, 48))), (.6, 1.3), 2)
    wood([thing(f"heath{i}", heath, i) for i in range(2)], 16, 14, 2400, 7000, lambda u, d: wild(u, d) * .02, (1.0, 1.4), 2)
    wood(p["bushes"] + p["tufts"], 260, 15, 1900, 7000, lambda u, d: wild(u, d) * .16, (.7, 1.3), 2)
    ash = lambda u, d: dark(u, d, (u - 960) * d / F)
    four = lambda u, d: green(u, d, (u - 960) * d / F) * (within(u, d) < -14)
    wood(p["oaks"], 1500, 16, 1900, 9500, lambda u, d: four(u, d) * (.12 + .7 * smooth(.44, .54, noise(u, d, 210, 49))), (.75, 1.25), .3)
    wood(p["bushes"], 700, 17, 1900, 7000, lambda u, d: four(u, d) * .4, (.8, 1.7), .3)
    # the forest is dense in the middle, and only some of it stands elsewhere
    free_ = lambda u, d: (1 - near_to(u, d, CASTLE, 215)) * (1 - near_to(u, d, (300, 2850), 170, 380)) * (1 - near_to(u, d, CLEARING, 215, 520)) * (1 - near_to(u, d, (440, 4180), 160, 520)) \
        * (1 - near_to(u, d, (140, 3780), 190, 330)) * (ash(u, d) < .15)
    deep = lambda u, d: smooth(700, 770, u) * (1 - smooth(1040, 1190, u - wander(u, d) * .9 + 90 * (noise(u, d, 330, 46) - .5)))
    wood(p["firs"], 9000, 3, 1900, 9000, lambda u, d: free_(u, d) * np.maximum(deep(u, d), .8 * smooth(.50, .58, noise(u, d, 760)) * (u < 720)), (.55, 1.0))
    wood(p["oaks"], 1500, 4, 1900, 9000, lambda u, d: free_(u, d) * (.22 * (u < 700) + .10 * smooth(1060, 1150, u)), (.7, 1.3))
    wood(p["firs"], 8000, 5, 9000, 24000, lambda u, d: (ash(u, d) < .2) * smooth(.40, .50, noise(u, d, 1900, 42)), (1.2, 2.2))
    wood(p["bushes"], 1900, 6, 1800, 6000, lambda u, d: 1.0 * (ash(u, d) < .3), (.7, 1.6))


# ---- the picture -----------------------------------------------------------------------------------------------------

def camera(w, h):
    wide = w * 1080 / h                                      # of the page's pixels
    cam = bpy.data.cameras.new("cam")
    cam.sensor_fit, cam.sensor_width, cam.lens = "HORIZONTAL", 36, 36 * F / wide
    cam.clip_start, cam.clip_end, cam.shift_y = 50, 200000, -(540 - LINE) / wide
    o = bpy.data.objects.new("cam", cam)
    bpy.context.scene.collection.objects.link(o)
    m = Matrix((RIGHT, UP, FRONT)).transposed().to_4x4()
    m.translation = UP * HIGH
    o.matrix_world = m
    bpy.context.scene.camera = o


def beside(path):
    """How far away everything is, what is sea and what is bare ground go into files of their own, soft at the edges like the picture."""
    s = bpy.context.scene
    s.render.engine = "CYCLES"                              # (only it has the passes)
    s.world.mist_settings.start, s.world.mist_settings.depth, s.world.mist_settings.falloff = 0, MIST, "LINEAR"
    view = bpy.context.view_layer
    view.use_pass_mist = view.use_pass_object_index = True
    view.update()
    s.use_nodes = True
    t = s.node_tree
    t.nodes.clear()
    a, c, f = (t.nodes.new("CompositorNode" + q) for q in ("RLayers", "Composite", "OutputFile"))
    t.links.new(a.outputs["Image"], c.inputs[0])
    f.base_path = os.path.dirname(path)
    f.format.file_format, f.format.color_mode, f.format.color_depth = "OPEN_EXR", "BW", "32"
    f.file_slots[0].path = os.path.basename(path) + "-tmp-far"
    t.links.new(a.outputs["Mist"], f.inputs[0])
    for i, what in ((1, "sea"), (2, "bare")):
        k = t.nodes.new("CompositorNodeIDMask")
        k.index, k.use_antialiasing = i, True
        t.links.new(a.outputs["IndexOB"], k.inputs[0])
        f.file_slots.new(os.path.basename(path) + "-tmp-" + what)
        t.links.new(k.outputs[0], f.inputs[i])


def keep(path):
    for what, end, much in (("far", "", MIST), ("sea", "-sea", 1), ("bare", "-bare", 1)):
        name_ = next(q for q in os.listdir(os.path.dirname(path)) if q.startswith(f"{os.path.basename(path)}-tmp-{what}"))
        name_ = os.path.join(os.path.dirname(path), name_)
        i = bpy.data.images.load(name_)
        a = np.empty(len(i.pixels), np.float32)
        i.pixels.foreach_get(a)
        np.save(path + end + ".npy", (a.reshape(i.size[1], i.size[0], -1)[::-1, :, 0] * much).astype(np.float32))
        os.remove(name_)


if __name__ == "__main__":
    import time
    a = sys.argv[sys.argv.index("--") + 1:]
    out = os.path.abspath(a[0])
    n = [int(q) for q in a[1:] if q.isdigit()] + [40, 12][len([q for q in a[1:] if q.isdigit()]):]
    w, h = next((tuple(int(v) for v in q[5:].split("x")) for q in a if q.startswith("size=")), (2561, 1080))
    t = time.time()
    fresh()
    dress.FRIENDLY[0] = True
    base.LAMP[0] = 6                                         # windows are lit
    kit.seed(5)
    four.common()
    base.extra()
    lands()
    camera(w, h)
    base.light(travel=RIGHT * .78 + AWAY * .18 - UP * .36, sun=4.6, sun_color=(1, .74, .50), sky=.52, sky_color=(.50, .60, .92), soft=2)
    print("built", round(time.time() - t), flush=True)
    beside(out[:-4])
    part = next((int(q[5:]) for q in a if q.startswith("from=")), None)
    if part:
        s = bpy.context.scene.render
        s.use_border, s.border_min_x, s.border_max_x, s.border_min_y, s.border_max_y = True, .5 + (part - 960) * h / 1080 / w, 1, 0, 1
    render(out, w, h, n[1], n[0], True)
    keep(out[:-4])
    print("rendered", round(time.time() - t), flush=True)
