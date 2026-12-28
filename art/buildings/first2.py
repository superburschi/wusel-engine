# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The castle of `first.py` in the manner of The Settlers II: `python3 first2.py OUT`."""
import json
import math
import os
import sys
import pixels
import roman2
from first import BRIDGE, FRONT, GATE, GROUND, HALL, HILL, INNER, ROCKS, SIDE, SLITS, TOWERS, TURRETS, radius
from model import METRIC, Model
from pixels import Canvas, dice, pick, R, soft
import empire2                                           # and the materials that it adds
from viking2 import at, crag, grass, ivy

SCARLET = [(75, 7, 0), (111, 11, 3), (147, 19, 7), (183, 31, 15), (211, 51, 31), (235, 95, 71)]
PALE = R["grey"] + [(235, 235, 231)]


def keep(p):
    """Pale stones in courses, on flat walls and round ones."""
    y = p.y + (p.x // 2 if p.side == "L" else -(p.x // 3) if p.side == "R" else 0)
    row = y // 3
    i = 3.4 + 7.9 * p.tone + (dice((p.x + (row & 1) * 2) // 4, row, 3) - .5) * 1.1 + (dice(p.x, p.y, 7) - .5) * .7
    if y % 3 == 0 or (p.x + (row & 1) * 2) % 4 == 0:
        i -= .6
    if p.up < 1 and p.over == "scarlet":
        i -= 2
    return pick(PALE, i - (2 if p.shade else 0))


def scarlet(p):
    """Tiles in rows, light and dark by turns."""
    i = .4 + 4.2 * p.tone + ((p.x + p.y * 2) % 4 < 2) * .9 + (soft(p.x, p.y, 3.5, 2.5, 11) - .5) * .8 - (p.right < 1) * .8
    return pick(SCARLET, i - (.8 if p.shade else 0))


def crest(p):
    """The merlons and the rim below them: brighter than the wall, so that they stand out."""
    return pick(PALE, 4.6 + 5.6 * p.tone + (dice(p.x, p.y, 7) - .5) * .8 - (p.right < 1) * 1.2)


pixels.MATS.update(keep=keep, scarlet=scarlet, crest=crest, gloom2=lambda p: R["grey"][2 + (p.tone > .5)])
pixels.ROOFS.add("scarlet")
U = 1.0


def P(x, y, z):
    return U * x / METRIC[0], U * y / METRIC[1], U * z / METRIC[2]


def round_(m, x, y, profile, mat, n=40, **k):
    a, b, _ = P(x, y, 0)
    m.lathe(a, b, [(U * r, U * z / METRIC[2]) for r, z in profile], mat, n, **k)


def merlons(m, x, y, r, z, n):
    """A parapet of single stones on a gallery that stands out."""
    round_(m, x, y, [(r - 1.9, z - 6.5), (r - .2, z - 4.5)], "gloom2")
    round_(m, x, y, [(r, z - 4.5), (r, z)], "crest")
    a, b, c = P(x, y, z)
    m.face(m.ring(a, b, c - 1, U * r, 30), "black")
    for i in range(n):
        q = m.ring(a, b, c, U * r, n * 4)
        k = [q[i * 4], q[i * 4 + 1], q[(i * 4 + 2) % len(q)]]
        for s, t in zip(k, k[1:]):
            m.face([s, t, (*t[:2], t[2] + 2.6), (*s[:2], s[2] + 2.6)], "crest", 1.3, ("merlon", x, i))


def tower(m, x, y, sections, roof):
    low = 0
    for i, (r, top) in enumerate(sections):
        round_(m, x, y, [(r + .8 * (i == 0), low + (GROUND - 5 if i == 0 else GROUND)), (r, GROUND + top)], "keep")
        merlons(m, x, y, r + 2, GROUND + top, 10 if r > 6 else 8)
        low = top
    r, h = roof
    z = GROUND + low + 1.5
    round_(m, x, y, [(r - 3.5, z - 2), (r - 3.5, z + 1)], "keep")
    round_(m, x, y, [(r, z), (r * .52, z + h * .42), (.3, z + h)], "scarlet")


def frame(m):
    """Its beams: every part up to where the walls end."""
    for x0, y0, x1, y1, z, h in (HALL, GATE):
        a, b, c = P(x0, y0, GROUND + z)
        d, e, g = P(x1, y1, h)
        m.frame_gable_y(a, b, d, e, c, g, c * .5)
    for name, (x, y, sections, _) in TOWERS.items():
        r, top = sections[0]
        a, b, c = P(x - r * .75, y - r * .75, GROUND + top)
        d, e, _ = P(x + r * .75, y + r * .75, 0)
        m.frame_box(a, b, d, e, c, c * .5)


def castle():
    m = Model()
    round_(m, 0, 0, HILL, "lawn2", 80), m.face(m.ring(0, 0, U * GROUND / METRIC[2], U * HILL[-1][0], 60), "lawn2")
    box = lambda x0, y0, x1, y1, z: m.box(*P(x0, y0, GROUND - 3), *P(x1, y1, GROUND + z), "keep", "keep", None)
    for x0, y0, x1, y1, z, h in (HALL, GATE):
        box(x0, y0, x1, y1, z)
        a, b, c = P(x0, y0, GROUND + z)
        d, e, g = P(x1, y1, h)
        m.gable_y(a, b, d, e, c, g, "scarlet", "keep", 2.2)
    x0, y0, x1, y1, z, h = HALL
    a, b, _ = P(x0, y0, 0)
    for k in FRONT[0]:
        m.on_wall(False, b, a + (x1 - x0) / METRIC[0] * k, (GROUND + FRONT[1]) / METRIC[2], 3, 6, "black")
    for k in SIDE[0]:
        for q in SIDE[1]:
            m.on_wall(True, a, b + (y1 - y0) / METRIC[1] * k, (GROUND + q) / METRIC[2], 2.6, 6, "black")
    for name, t in TOWERS.items():
        tower(m, *t)
    for name, w, z in SLITS:
        x, y, r = *TOWERS[name][:2], radius(name, z) + .5
        side = [(x + r * math.cos(math.radians(w + e)), y + r * math.sin(math.radians(w + e))) for e in (-9, 9)]
        m.face([P(*side[0], GROUND + z), P(*side[1], GROUND + z), P(*side[1], GROUND + z + 6), P(*side[0], GROUND + z + 6)], "black", 1.6)
    for x, y, r, low, top, (q, h) in TURRETS.values():
        round_(m, x, y, [(.6, GROUND + low - 7), (r, GROUND + low), (r, GROUND + top)], "keep", 24)
        round_(m, x, y, [(q, GROUND + top), (q * .5, GROUND + top + h * .45), (.3, GROUND + top + h)], "scarlet", 24)
    a, b, c = P(GATE[0], GATE[1], GROUND)
    m.arch(False, b, a + 2.4, c, 9, 15, "grate", .4, 1.8)
    x0, x1, way = BRIDGE
    for (u, z), (v, s) in zip(way, way[1:]):
        m.face([P(x0, u, z), P(x1, u, z), P(x1, v, s), P(x0, v, s)], "planks", 1.4)
    for i, (w, q, r, h) in enumerate(((160, 0, 7, 9), (178, 0, 8, 12), (195, 0, 9, 10), (211, 1, 10, 14), (227, 0, 8, 9), (241, 0, 9, 12), (256, 1, 6, 8), (311, 1, 7, 8), (326, 0, 9, 13), (343, 0, 9, 11), (2, 0, 8, 13), (18, 0, 7, 8))):
        q += ROCKS
        a, b, _ = P(q * math.cos(math.radians(w)), q * math.sin(math.radians(w)), 0)
        crag(m, a, b, r, h, i + 3)
    for i, (w, q, s) in enumerate(INNER):
        a, b, c = P(q * math.cos(math.radians(w)), q * math.sin(math.radians(w)), GROUND - 1)
        crag(m, a, b, 6 * s, 8 * s, i + 31, c)
    frame(m)
    return Canvas(m, 132, 176, MIDDLE).paint(), {}


HOUSES = dict(first=(castle, 13, None))
MIDDLE = 66, 142                                  # of the hillock, in the canvas
NODE = MIDDLE[0] + 8, MIDDLE[1] + 10              # what lies on the point of the map: the roads to its right and below stay free


def save(out):
    """The door is far from the way to the flag, so the castle has a yard, as those of the later games."""
    from first import DOOR, GOODS, tips
    old = roman2.save("first", out, HOUSES)
    c, _ = castle()
    dx, dy = roman2.door_open(c, c.rgb)[4:]
    shift = NODE[0] - (dx - old["door_y"]), NODE[1] - (dy - old["door_y"])
    about = {k: [int(a + b) for a, b in zip(v, shift)] for k, v in old.items() if k != "door_y"}
    spot = lambda p: [round(float(a - b)) for a, b in zip(c.project(P(*p)), NODE)]
    flags = [spot(p) for p in tips()]
    about.update(door_y=0, yard=dict(flag=flags[0], door=[int(dx - NODE[0]), int(dy - NODE[1])], goods=spot(GOODS)), tips=flags)
    with open(f"{out}/first.json", "w") as f:
        json.dump(about, f)
    return about

if __name__ == "__main__":
    os.makedirs(sys.argv[1], exist_ok=True)
    if "plain" in sys.argv:
        from PIL import Image
        c, _ = castle()
        Image.fromarray(pixels.rgba(c.rgb, c.solid)).save(f"{sys.argv[1]}/first2.png")
    else:
        print(save(sys.argv[1]))
