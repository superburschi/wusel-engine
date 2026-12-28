# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The first stone of a new building, for the games in which a site begins with one: a hewn block in dug-up earth.
blender -b --python sitestone.py -- OUT sitestone3|sitestone4 [times] [samples]"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from garden3 import *

# how many pixels one length of the model has: a settler of The Settlers IV is a little larger
UNIT = dict(sitestone3=1.0, sitestone4=1.12)


def patch(at, half, high, mat, seed):
    """Earth thrown up around a hole: a low heap with a ragged edge."""
    n, rings, v, f = 40, 7, [], []
    for k in range(rings + 1):
        t = k / rings
        for i in range(n):
            a = 2 * math.pi * i / n
            p = Vector((math.cos(a), math.sin(a), 0))
            edge = 1 + .3 * noise.noise(p * 1.9 + Vector((seed, 0, 0))) + .14 * noise.noise(p * 6 + Vector((seed, 4, 0)))
            x, y = at[0] + half[0] * t * edge * p.x, at[1] + half[1] * t * edge * p.y
            lump = noise.noise(Vector((x, y, seed)) * .35) * .9 + noise.noise(Vector((x, y, seed + 7)) * .9) * .5
            v.append((x, y, max(-.3, (1 - t ** 2.2) * high + lump * (1 - t) - .3 * t)))
    for k in range(rings):
        for i in range(n):
            j = (i + 1) % n
            f.append((k * n + i, (k + 1) * n + i, (k + 1) * n + j, k * n + j))
    return mesh("earth", v, f, mat, True)


def site():
    hewn = material("hewn", [(150, 144, 128), (204, 198, 180), (246, 242, 226)], (.16, .16, .16), detail=6, bump=.5, contrast=(.22, .78))
    earth = material("earth", [(44, 28, 14), (92, 62, 34), (140, 102, 62)], (.5, .5, .5), detail=6, bump=.8)
    clod = flat("clod", (56, 36, 18), (104, 72, 42), (150, 112, 70), .6)
    chip = flat("chip", (112, 108, 98), (172, 168, 154), (226, 222, 206), .5)
    along = math.radians(-80)                     # one side in the light, one in the shade
    d, s = Vector((math.cos(along), math.sin(along), 0)), Vector((-math.sin(along), math.cos(along), 0))
    patch((0, 0), (14.5, 14.5), 1.2, earth, 3.0)
    o = box((0, 0, .3), (16.5, 14.5, 8.8), hewn, along, .03, .9)
    o.modifiers["b"].width = .7
    for i in range(34):
        a, r = rnd.random() * 2 * math.pi, 11.5 + 6 * rnd.random()
        p = Vector((math.cos(a), math.sin(a), 0)) * r
        big = .7 + 1.1 * rnd.random() ** 2
        stone((p.x, p.y, .4 + big * .3), big, clod if i % 3 else chip, .7)
    for p, big in ((d * 11 - s * 6, 2.0), (d * 12.5 + s * 3, 1.5), (-d * 12 - s * 5, 1.8), (-d * 5 - s * 11.4, 1.5), (d * 4 - s * 12, 1.3)):
        stone((p.x, p.y, .7), big, chip, .75)


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1:]
    out, name = args[:2]
    times, samples = int(args[2]) if len(args) > 2 else 8, int(args[3]) if len(args) > 3 else 40
    reset()
    stage.BALL.clear()
    paints()
    rnd.seed(5)
    site()
    finish(out, f"{name}-house", times, samples, UNIT[name], (90, 80), (45, 46))
