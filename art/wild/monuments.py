# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes the monuments that the peoples of Settlers IV can build: blender -b --factory-startup --python monuments.py -- FOLDER [names…]
Each becomes `things/<people>-<number>.glb`, for three distances. A person is 2.5 high. Most look to the lower left of the picture
as the houses do; `TURNED` says how far."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from carve import *  # noqa: E402 F403

BRICK, CLAY, TURQUOISE = rgb(178, 96, 70), rgb(190, 104, 70), rgb(40, 184, 176)
JADE, PURPLE, BLOSSOM = rgb(118, 158, 120), rgb(112, 52, 150), rgb(250, 206, 50)
SLATE, SNOW, ORANGE, HIDE = rgb(132, 130, 148), rgb(246, 244, 240), rgb(240, 134, 40), rgb(150, 92, 56)
COPPER, NIGHT, ROPE = rgb(92, 158, 138), rgb(48, 52, 70), rgb(204, 176, 120)


def tufts(w, places, many=8, high=0.6, colour=LEAF):
    for x, z in places:
        grass(w, (x, 0, z), many, 0.4, high, colour)


# ---- Romans

def roman1(w):
    """A bust, and two small pillars with flowers."""
    y = pedestal(w, (0, 0, 0), 0.75, 0.75, 1.5, MARBLE)
    who = figure(w, (0, y - 1.18, 0), 1.9, MARBLE, 0, None, MARBLE * 0.92, 0.135, 1.05, ll=(0.02, 0.66, 0), rl=(-0.02, 0.66, 0), lk=(0.02, 0.65, 0), rk=(-0.02, 0.65, 0), lf=(0.02, 0.64, 0), rf=(-0.02, 0.64, 0),
                 hip=(0, 0.66, 0), le=(0.13, 0.7, 0), re=(-0.13, 0.7, 0), lh=(0.1, 0.66, 0.03), rh=(-0.1, 0.66, 0.03))
    for i in range(few(w, 9, 4)):   # a wreath
        a = -2.0 + i * 0.5
        leaf(w, who["head"] + V([math.sin(a) * 0.25, 0.1, math.cos(a) * 0.25]), unit(V([math.sin(a + 1), 0.5, math.cos(a + 1)])), 0.17, 0.05, GOLD, 0.2, 2)
    for s in (-1, 1):
        w.block((0.85 * s, 0.1, 0.3), (0.55, 0.2, 0.55), MARBLE, 0.02)
        w.rod((0.85 * s, 0.2, 0.3), (0.85 * s, 0.85, 0.3), 0.17, MARBLE, STONE, 12)
        w.block((0.85 * s, 0.92, 0.3), (0.5, 0.14, 0.5), MARBLE, 0.02)
        blooms(w, (0.85 * s, 0.95, 0.3), 0.26, 11, 0.36, [PURPLE, VIOLET], True, 0.015, 0.13)


def roman2(w):
    """A soldier high on a column."""
    y = steps(w, (0, 0, 0), 2.8, 2.8, 0.9, 3, MARBLE, 0.62)
    base(w, (0, y, 0), 0.52, 0.6, MARBLE)
    top = shaft(w, (0, y + 0.55, 0), UP, 4.2, 0.5, 0.42, MARBLE, 12)
    y = capital(w, top, 0.43, 0.65, MARBLE)[1]
    who = figure(w, (0, y, 0), 2.35, MARBLE, 0, rgb(222, 214, 200), None, 0.115, 1.05, rh=(-0.27, 0.98, 0.1), re=(-0.25, 0.8, 0.04), lh=(0.22, 0.55, 0.16))
    helmet(w, who, BRONZE, RED)
    w.turned(who["hip"] - UP * 0.42, UP, [(0, 0.36), (0.42, 0.27)], rgb(196, 60, 46), CLOTH, 12)
    w.beam(who["rh"] - UP * 0.1, who["rh"] + UP * 1.05, 0.1, 0.04, STEEL, METAL, (0, 0, 1), 0.4)
    w.beam(who["rh"] + V([-0.14, 0.04, 0]), who["rh"] + V([0.14, 0.04, 0]), 0.07, 0.07, GOLD, METAL)
    shield(w, who["lh"] + V([0.08, 0, 0.1]), (0.5, 0, 1), 0.42, RED, GOLD)


def eagle(w, at, size, colour):
    at = V(at, float)
    w.tube(*smooth([at + V([0, -0.45, -0.25]) * size, at, at + V([0, 0.5, 0.1]) * size, at + V([0, 0.75, 0.12]) * size], [0.08 * size, 0.27 * size, 0.2 * size, 0.13 * size]), colour, METAL, 10)
    w.ball(at + V([0, 0.86, 0.16]) * size, 0.16 * size, colour, METAL, 10)
    w.turned(at + V([0, 0.86, 0.28]) * size, (0, -0.35, 1), [(0, 0.08 * size), (0.2 * size, 0.0)], colour * 0.8, METAL, 6)
    for s in (-1, 1):
        for i in range(few(w, 9, 5)):
            t = i / (few(w, 9, 5) - 1)
            root = at + V([s * (0.18 + 0.72 * t), 0.42 + 0.42 * math.sin(t * 2.0), -0.06]) * size
            leaf(w, root, unit(V([s * (0.25 + 1.0 * t * t), -1.0 + 0.9 * t, 0.02])), (0.75 + 0.35 * t) * size, 0.12 * size, colour * (0.9 + 0.12 * (i % 2)), 0.06, 2)
        w.tube([at + V([0.1 * s, 0.4, 0]) * size, at + V([0.55 * s, 0.78, -0.03]) * size, at + V([1.02 * s, 0.8, -0.05]) * size], [0.12 * size, 0.1 * size, 0.04 * size], colour, METAL, 7)
        w.tube([at + V([0.1 * s, -0.2, 0.05]) * size, at + V([0.12 * s, -0.52, 0.12]) * size], [0.08 * size, 0.04 * size], colour * 0.85, METAL, 6)


def roman3(w):
    """The eagle of a legion."""
    y = steps(w, (0, 0, 0), 1.6, 1.6, 0.6, 2, MARBLE, 0.65)
    w.turned((0, y, 0), UP, [(0, 0.3), (0.3, 0.16), (0.5, 0.11)], GOLD, METAL, 12)
    w.rod((0, y, 0), (0, 6.5, 0), 0.085, OAK)
    for h, r in ((2.6, 0.27), (3.15, 0.27), (3.7, 0.27)):
        w.turned((0, h, -0.03), (0, 0, 1), [(0, 0), (0, r), (0.15, r), (0.15, r * 0.75), (0.2, r * 0.4), (0.24, 0)], GOLD, METAL, 14)
    w.ring((0, 4.35, 0.08), (0, 0, 1), 0.34, 0.075, GOLD, METAL, 16, 6)
    w.rod((-0.85, 5.75, 0), (0.85, 5.75, 0), 0.06, GOLD, METAL)
    for s in (-1, 1):
        w.ball((0.88 * s, 5.75, 0), 0.1, GOLD, METAL, 8)
    drape = [[(x, 5.72 - 0.95 * k - 0.16 * (1 - (x / 0.75) ** 2) * k, 0.1 + 0.06 * math.sin(x * 9) * k) for x in np.linspace(-0.75, 0.75, 9)] for k in (0, 0.5, 1)]
    w.sheet(drape, RED, CLOTH, 0.03)
    w.tube([drape[2][i] for i in range(9)], 0.04, GOLD, METAL, 5)
    w.block((0, 6.5, 0), (0.6, 0.16, 0.3), GOLD, 0.01, 0, METAL)
    eagle(w, (0, 7.1, 0), 1.1, GOLD)


def roman4(w):
    """Four sides full of pictures."""
    y = pedestal(w, (0, 0, 0), 1.7, 1.7, 1.5, MARBLE)
    w.beam((0, y, 0), (0, y + 4.7, 0), 1.25, 1.25, SAND, STONE, (0, 0, 1), 0.82, 0.03)
    if w.fine > 0.4:
        for x, z in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            side = V([z, 0, -x])
            for k in range(5):
                h = y + 0.5 + 0.86 * k
                out = V([x, 0, z]) * (0.625 - 0.024 * k)
                w.block(UP * h + out, (0.88 if z else 0.05, 0.62, 0.88 if x else 0.05), SAND * 0.78, 0.01)
                for j in (-0.25, 0.03, 0.27):
                    q = UP * h + out * 1.05 + side * j
                    w.ball(q + UP * 0.17, 0.07, SAND * 1.1, STONE, 5)
                    w.tube([q + UP * 0.1, q - UP * 0.22], [0.08, 0.05], SAND * 1.1, STONE, 5)
    y += 4.7
    w.block((0, y + 0.1, 0), (1.35, 0.22, 1.35), MARBLE, 0.02)
    w.turned((0, y + 0.2, 0), UP, [(0, 1.0), (0.6, 0.12)], BRICK, STONE, 4, PI / 4, 1, False)
    w.ball((0, y + 0.9, 0), 0.17, GOLD, METAL, 9)


def roman5(w):
    """A bench on a square of old tiles."""
    for i in range(5):
        for j in range(5):
            if (i, j) not in ((0, 4), (4, 0)):
                w.block((-1.24 + i * 0.62, 0.05, -1.24 + j * 0.62), (0.6, 0.12 + 0.03 * ((i * j) % 2), 0.6), mix(JADE, GREY, 0.5 * ((i + j) % 2)), 0.04, 0.04 * ((i + 2 * j) % 3))
    for s in (-1, 1):
        w.block((0.82 * s, 0.42, -0.35), (0.28, 0.65, 0.7), MARBLE, 0.02)
        w.turned((0.68 * s, 0.35, 0.02), (s, 0, 0), [(0, 0), (0, 0.17), (0.28, 0.17), (0.28, 0)], MARBLE, STONE, 10)
    w.block((0, 0.83, -0.35), (2.3, 0.2, 0.9), MARBLE, 0.02)
    w.block((0, 1.25, -0.74), (2.1, 0.65, 0.16), MARBLE, 0.02)
    tufts(w, ((-1.5, 1.2), (1.4, -1.3), (-1.2, -1.5), (0.7, 1.4)))
    blooms(w, (1.15, 0.05, 0.95), 0.3, 7, 0.45, [RED, WHITE], True, 0.015, 0.15)


def roman6(w):
    """Four green pillars, and two arches that cross over them."""
    corner = [(-1.45, -1.45), (1.45, -1.45), (1.45, 1.45), (-1.45, 1.45)]
    for x, z in corner:
        w.block((x, 0.16, z), (0.66, 0.32, 0.66), SNOW, 0.03)
        w.turned((x, 0.3, z), UP, [(0, 0.28), (0.12, 0.3), (0.22, 0.22)], SNOW, STONE, 12)
        shaft(w, (x, 0.5, z), UP, 1.75, 0.2, 0.18, JADE * 0.9, 8)
        w.block((x, 2.32, z), (0.56, 0.2, 0.56), SNOW, 0.03)
    for (ax, az), (bx, bz) in ((corner[0], corner[2]), (corner[1], corner[3])):
        line = [(mix(ax, bx, t), 2.4 + 1.45 * math.sin(t * PI) ** 0.7, mix(az, bz, t)) for t in np.linspace(0, 1, w.many(13, 7))]
        for a, b in zip(line, line[1:]):
            w.beam(a, b, 0.3, 0.26, JADE, STONE)
    w.ball((0, 3.95, 0), 0.26, GOLD, METAL, 10)
    w.turned((0, 0, 0), UP, [(0, 1.1), (0.1, 1.05), (0.1, 0)], SNOW * 0.9, STONE, 16)
    leaves(w, [(-1.45, 1.0, 1.45), (-1.4, 2.0, 1.45), (-1.1, 3.0, 1.1)], 45, 0.36)
    tufts(w, corner)


def roman7(w):
    """A large flower in a pot, on the stump of a tree."""
    w.turned((0, -0.05, 0), UP, [(0, 0.95), (0.2, 0.72), (0.9, 0.62), (0.9, 0.62), (0.9, 0.52, PINE), (0.92, 0, PINE)], OAK * 0.8, WOOD, 13)
    for i in range(6):
        w.tube([round_(i * 1.05, (0, 0, 0), 0.6, 0.35), round_(i * 1.05, (0, 0, 0), 1.0, 0.1), round_(i * 1.05 + 0.2, (0, 0, 0), 1.35, -0.05)], [0.2, 0.15, 0.04], OAK * 0.8, WOOD, 6)
    pot(w, (0, 0.85, 0), 0.8, 0.5, CLAY, [(0.35, 0.6, WHITE)])
    w.tube([(0, 1.6, 0), (0.06, 2.3, 0.02), (0, 3.0, 0.08)], 0.06, LEAF, CLOTH, 6)
    for i in range(8):
        a = i * 0.79
        leaf(w, (0.02, 1.62 + 0.06 * i, 0.02), unit(V([math.sin(a), 0.8, math.cos(a)])), 1.0, 0.17, IVY if i % 2 else LEAF, 0.6, 3)
    for ring, (many, long, lift, colour) in enumerate(((9, 0.62, 0.35, rgb(90, 140, 250)), (7, 0.45, 0.8, rgb(200, 224, 255)))):
        for i in range(many):
            a = i * 2 * PI / many + ring * 0.3
            leaf(w, (0, 3.02, 0.08), unit(V([math.sin(a), lift, math.cos(a)])), long, 0.17, colour, 0.35, 3)
    w.ball((0, 3.1, 0.1), 0.15, BLOSSOM, CLOTH, 9)
    tufts(w, ((0.9, 0.5), (-0.8, 0.7)))


def roman8(w):
    """A slab with a picture, green with age."""
    y = steps(w, (0, 0, 0), 2.8, 1.3, 0.55, 2, JADE * 0.9, 0.85)
    w.block((0, y + 1.9, 0), (2.1, 3.8, 0.42), JADE, 0.01)
    w.block((0, y + 1.8, 0.2), (1.65, 3.1, 0.1), JADE * 0.72, 0.01)
    for s in (-1, 1):
        w.turned((1.05 * s, y + 3.45, -0.24), (0, 0, 1), [(0, 0), (0, 0.42), (0.48, 0.42), (0.48, 0.25), (0.54, 0.0)], JADE, STONE, 14)
    w.turned((0, y + 3.8, -0.2), (0, 0, 1), [(0, 0.0), (0, 0.62), (0.4, 0.62), (0.4, 0.45), (0.46, 0)], JADE, STONE, 16)
    figure(w, (0, y + 0.42, 0.24), 2.6, JADE * 1.15, 0, None, None, 0.12, 0.95, rh=(-0.26, 0.9, 0.03), re=(-0.25, 0.75, 0.02), lh=(0.2, 0.62, 0.08))
    w.rod((-0.68, y + 0.4, 0.33), (-0.68, y + 3.2, 0.33), 0.04, JADE * 1.1, STONE, 6)
    tufts(w, ((-1.3, 0.6), (1.3, 0.5)))


def roman9(w):
    """A golden wreath in a frame."""
    for s in (-1, 1):
        w.block((1.7 * s, 0.22, 0), (0.75, 0.45, 1.1), MARBLE, 0.03)
        w.beam((1.7 * s, 0.4, 0), (1.7 * s, 4.2, 0), 0.32, 0.32, MARBLE, STONE, (0, 0, 1), 0.9)
        w.ball((1.7 * s, 4.42, 0), 0.24, GOLD, METAL, 10)
    for y in (0.95, 3.95):
        w.beam((-1.95, y, 0), (1.95, y, 0), 0.28, 0.28, MARBLE, STONE)
    n = few(w, 34, 14)
    for i in range(n):
        a = i * 2 * PI / n
        at = V([math.sin(a), math.cos(a), 0]) * 1.0 + V([0, 2.45, 0])
        s = 1 if a < PI else -1
        way = V([math.cos(a), -math.sin(a), 0]) * -s
        for k in (-1, 1):
            leaf(w, at, unit(way + V([math.sin(a), math.cos(a), 0]) * 0.55 * k + V([0, 0, 0.25 * k])), 0.42, 0.11, GOLD * (0.9 + 0.14 * (i % 2)), 0.15, 2)
    w.ring((0, 2.45, 0), (0, 0, 1), 1.0, 0.07, GOLD * 0.8, METAL, 20, 5)
    for a, b in (((0, 3.45, 0), (0, 3.85, 0)), ((0, 1.05, 0), (0, 1.45, 0))):
        w.rod(a, b, 0.05, GOLD, METAL, 6)
    leaves(w, [(-1.7, 0.8, 0.1), (-1.65, 1.6, 0.1), (-1.7, 2.5, 0.1), (-1.6, 3.4, 0.1), (-0.9, 4.0, 0.1), (1.7, 0.7, 0.1), (1.7, 1.4, 0.1)], 110, 0.36)
    tufts(w, ((-1.7, 0.7), (1.7, 0.7)))


def roman10(w):
    """Water in a goblet."""
    y = steps(w, (0, 0, 0), 1.5, 1.5, 0.4, 2, MARBLE, 0.75)
    w.turned((0, y, 0), UP, [(0, 0.42), (0.12, 0.42), (0.25, 0.22), (0.7, 0.15), (0.85, 0.24), (0.95, 0.16), (1.2, 0.3), (1.6, 0.68), (2.1, 0.78), (2.3, 0.86), (2.3, 0.86), (2.3, 0.72), (2.3, 0.72), (2.18, 0.7, WATER), (2.18, 0.0, WATER * 1.2)], MARBLE, STONE, 20)
    for i in range(8):
        a = i * PI / 4
        w.ball(round_(a, (0, y, 0), 0.66, 1.62), 0.09, GOLD, METAL, 6)
    for s in (-1, 1):
        w.tube(*smooth([(0.75 * s, y + 2.1, 0), (1.1 * s, y + 2.0, 0), (1.0 * s, y + 1.6, 0), (0.55 * s, y + 1.45, 0)], [0.07] * 4), GOLD, METAL, 6)


def roman11(w):
    """An emperor on a grey horse."""
    boulder(w, (0, 0, 0), (1.05, 1.2, 1.75), rgb(150, 142, 132), MOSS, 0.12, 5, 10)
    on = horse(w, (0, 1.12, 0), 1.65, rgb(150, 156, 168), rgb(84, 88, 104), 0, True)
    seat = on(0, 0.98, -0.02)
    who = figure(w, seat - UP * 0.98, 1.95, rgb(226, 190, 160), 0, rgb(214, 208, 196), rgb(120, 80, 50), 0.12, 1.0,
                 ll=(0.09, 0.5, 0.02), rl=(-0.09, 0.5, 0.02), lk=(0.2, 0.36, 0.1), rk=(-0.2, 0.36, 0.1), lf=(0.2, 0.16, 0.02), rf=(-0.2, 0.16, 0.02), rh=(-0.24, 0.95, 0.25), re=(-0.23, 0.78, 0.12), lh=(0.06, 0.56, 0.2), le=(0.19, 0.62, 0.04))
    helmet(w, who, GOLD, RED)
    w.turned(who["hip"] - UP * 0.1, UP, [(0, 0.3), (0.25, 0.24)], GOLD, METAL, 12)
    cape = [[tuple(who["chest"] + V([x * (0.24 + 0.25 * t), 0.12 - 0.95 * t, -0.2 - 0.75 * t + 0.06 * math.sin(6 * x)])) for x in np.linspace(-1, 1, 6)] for t in (0, 0.5, 1)]
    w.sheet(cape, RED, CLOTH, 0.03)
    w.sheet([[on(x, 0.93 - 0.35 * abs(x) / 0.25 * (abs(x) > 0.1), z) for x in (-0.26, -0.13, 0.13, 0.26)] for z in (-0.2, 0.18)], RED * 0.8, CLOTH, 0.03)
    w.tube([on(0, 1.24, 0.92), who["lh"], on(0.05, 1.1, 0.5)], 0.02, OAK, CLOTH, 4)
    tufts(w, ((0.9, 1.0), (-0.9, -1.0)))


def roman12(w):
    """A small pillar with a bowl out of which something large blooms."""
    base(w, (0, 0, 0), 0.4, 0.5, MARBLE)
    top = shaft(w, (0, 0.48, 0), UP, 1.5, 0.36, 0.32, MARBLE, 9)
    y = capital(w, top, 0.32, 0.45, MARBLE)[1]
    w.turned((0, y, 0), UP, [(0, 0.25), (0.2, 0.62), (0.45, 0.8), (0.45, 0.8), (0.45, 0.66), (0.45, 0.66), (0.38, 0.6, EARTH), (0.38, 0, EARTH)], MARBLE, STONE, 16)
    for i in range(9):
        a = i * 0.7
        leaf(w, (0, y + 0.4, 0), unit(V([math.sin(a), 0.55, math.cos(a)])), 1.1, 0.16, IVY if i % 2 else LEAF, 0.55, 3)
    for j, (foot, top) in enumerate((((0, 0, 0), (0, 1.55, 0.05)), ((0.2, 0, 0.1), (0.55, 1.05, 0.25)), ((-0.2, 0, 0), (-0.55, 0.95, 0.1)))):
        q = V([top[0], y + 0.4 + top[1], top[2]])
        w.tube([V(foot) + UP * (y + 0.35), q], 0.045, LEAF, CLOTH, 5)
        size = 1.0 if j == 0 else 0.65
        for ring in range(3):
            for i in range(7):
                a = i * 0.9 + ring * 0.4
                leaf(w, q, unit(V([math.sin(a), 0.1 + 0.55 * ring, math.cos(a)])), (0.72 - 0.14 * ring) * size, 0.17 * size, (rgb(70, 80, 220), VIOLET, rgb(196, 150, 250))[ring], 0.3, 2)
        w.ball(q + UP * 0.12 * size, 0.12 * size, BLOSSOM, CLOTH, 7)


# ---- Vikings

def tub(w, at, wide, high, colour=OAK, hoops=2):
    """Staves and hoops, with earth in it."""
    at = V(at, float)
    n = w.many(15, 8)
    for i in range(n):
        a = i * 2 * PI / n
        w.beam(round_(a, at, wide * 0.88), round_(a, at, wide, high), 2 * PI * wide / n * 1.03, 0.1, colour * (0.86 + 0.2 * ((i * 5) % 3) / 2), WOOD, round_(a, (0, 0, 0), 1))
    for i in range(hoops):
        t = (i + 0.6) / (hoops + 0.1)
        w.ring(at + UP * high * t, UP, wide * (0.88 + 0.12 * t) + 0.07, 0.045, IRON, METAL, n, 4)
    w.turned(at + UP * high * 0.86, UP, [(0, wide * 0.94), (0.06, 0)], EARTH, STONE, n)


def viking1(w):
    tub(w, (0, 0, 0), 1.2, 1.0)
    boulder(w, (0, 0.85, 0), (0.78, 2.1, 0.7), GREY, MOSS, 0.22, 3, 10)
    leaves(w, [(0.6, 1.2, 0.4), (0.5, 1.8, 0.45), (-0.6, 1.3, 0.4), (-0.4, 2.2, 0.3), (0.2, 2.7, 0.2), (0.9, 0.9, 0.7), (-0.8, 0.9, 0.7), (0, 1.0, 0.9), (0, 1.5, -0.7)], 170, 0.42, (IVY, LEAF), 0.3)
    for i in range(7):
        w.ball(round_(i * 0.9, (0, 0.9, 0), 1.0), (0.2, 0.17), IVY, CLOTH, 6)


def viking2(w):
    """A hide that dries between posts."""
    for s in (-1, 1):
        w.beam((1.05 * s, -0.1, 0), (0.98 * s, 2.2, 0.05), 0.17, 0.17, OAK)
        w.ball((0.98 * s, 2.25, 0.05), 0.13, BONE_, STONE, 7)
    for y in (0.35, 1.95):
        w.beam((-1.25, y, 0.02), (1.25, y + 0.05, 0.02), 0.13, 0.13, PINE)
    line = [(-0.72, 1.75), (-0.3, 1.62), (0.1, 1.78), (0.7, 1.72), (0.55, 1.2), (0.72, 0.55), (0.2, 0.68), (-0.25, 0.52), (-0.7, 0.6), (-0.55, 1.15)]
    w.plate([(x, y, 0.06) for x, y in line], 0.05, HIDE, CLOTH)
    if w.fine > 0.4:
        for x, y in (line[0], line[3], line[5], line[8]):
            w.tube([(x, y, 0.06), (x * 1.25, 1.97 if y > 1 else 0.36, 0.03)], 0.02, ROPE, CLOTH, 4)
        w.ball((0.2, 1.2, 0.08), (0.24, 0.02), WHITE, CLOTH, 8, (0, 0, 1))
    tufts(w, ((-1.0, 0.3), (0.95, 0.3), (0.1, 0.35), (-0.4, -0.3)), 10, 0.7)


BONE_ = rgb(236, 226, 200)


def viking3(w):
    for at, colours in (((-0.75, 0, -0.35), [PURPLE, VIOLET]), ((0.75, 0, 0.4), [PINK, rgb(250, 160, 210)])):
        tub(w, at, 0.68, 0.95)
        blooms(w, V(at) + UP * 0.8, 0.62, 17, 0.95, colours, True, 0.02, 0.22)
        grass(w, V(at) + UP * 0.8, 12, 0.5, 0.7)
    tufts(w, ((0, 0.9), (0.2, -0.8)))


def viking4(w):
    """Half a boat's bow as a garden."""
    tub(w, (0, 0, 0), 1.45, 1.15, OAK, 3)
    for s in (-1, 1):
        line, r = smooth([(1.3 * s, 0.5, 0), (1.9 * s, 1.5, 0), (1.85 * s, 2.7, 0), (1.35 * s, 3.4, 0), (1.05 * s, 3.1, 0)], [0.22, 0.2, 0.17, 0.13, 0.08])
        w.tube(line, r, PINE * 0.85, WOOD, 8)
        w.ball((1.05 * s, 3.1, 0), 0.17, GOLD, METAL, 8)
        w.rod((0.55 * s, 0.9, -0.5), (0.9 * s, 4.0, -0.75), 0.06, OAK)
        w.turned((0.9 * s, 3.95, -0.75), (0.1 * s, 1, -0.08), [(0, 0.05), (0.08, 0.13), (0.5, 0.0)], STEEL, METAL, 5)
        shield(w, (0.75 * s, 0.75, 1.42), (0.45 * s, 0.1, 1), 0.48, RED if s > 0 else rgb(60, 96, 160), GOLD)
    blooms(w, (0, 1.0, 0), 1.25, 26, 1.2, [RED, BLOSSOM, WHITE, VIOLET], True, 0.025, 0.25)
    spikes(w, (0, 1.0, -0.4), 5, 2.0, VIOLET, 0.6)


def viking5(w):
    """A garden behind a fence, with an old stone in it."""
    w.turned((0, -0.05, 0), UP, [(0, 3.0), (0.12, 2.95), (0.16, 0)], EARTH, STONE, 20)
    n = 18
    for i in range(n):
        if i in (0, n - 1):
            continue
        a = (i + 0.5) * 2 * PI / n
        w.beam(round_(a, (0, 0, 0), 2.9), round_(a, (0, 0, 0), 2.95, 1.15 + 0.12 * (i % 2)), 0.24, 0.13, ORANGE * 0.9, WOOD, round_(a, (0, 0, 0), 1), 0.75)
        if i < n - 2:
            for h in (0.42, 0.85):
                w.beam(round_(a, (0, h, 0), 2.86), round_(a + 2 * PI / n, (0, h, 0), 2.86), 0.12, 0.09, PINE)
    boulder(w, (0, 0, -0.5), (1.15, 3.9, 0.95), GREY, MOSS, 0.2, 8, 12)
    leaves(w, [(0.7, 0.8, 0.3), (0.8, 1.8, 0), (-0.7, 1.4, 0.2), (0.4, 2.8, 0), (-0.4, 3.4, -0.2), (0, 4.2, -0.4), (0.1, 2.0, 0.5)], 150, 0.5)
    for i, colours in enumerate(([RED, ORANGE], [VIOLET, WHITE], [BLOSSOM], [PINK, WHITE], [rgb(80, 120, 240)])):
        blooms(w, round_(0.75 + i * 1.25, (0, 0.1, -0.1), 1.95), 0.62, 11, 0.85, colours, True, 0.022, 0.26)
    for i in range(3):
        w.block((0.1 * (i % 2), 0.12, 1.5 + 0.6 * i), (0.7, 0.12, 0.5), GREY, 0.08, 0.2 * i)


def viking6(w):
    """A snail's shell that has turned to stone."""
    for i in range(8):
        a = i * 0.8
        boulder(w, (1.35 * math.cos(a) * 1.15, 0, 0.75 * math.sin(a)), (0.42, 0.32, 0.36), WHITE * 0.88, None, 0.25, i, 5)
    line, r = [], []
    n = w.many(44, 18)
    for i in range(n):
        t = i / (n - 1)
        a = 4.4 * PI * t
        out = 0.98 * (1 - t) ** 0.9 + 0.03
        line.append((-0.35 + out * math.cos(a + 0.3), 1.05 + out * math.sin(a + 0.3) * 0.92, 0.35 * t))
        r.append(0.42 * (1 - t) ** 0.75 + 0.06 + (0.035 if i % 2 else 0) * (w.fine > 0.6))
    w.tube(line, r, rgb(96, 84, 92), STONE, 9)
    leaves(w, [(1.2, 0.5, 0.2), (1.35, 0.9, 0.1)], 45, 0.45)
    grass(w, (1.3, 0, 0.2), 14, 0.5, 1.1)
    tufts(w, ((-1.5, 0.5),))


def viking7(w):
    """An axe left in a post."""
    w.turned((0, -0.1, 0), (0.05, 1, 0), [(0, 0.62), (0.4, 0.47), (3.1, 0.42), (3.1, 0.42), (3.3, 0.3, PINE), (3.35, 0, PINE)], DARK * 1.2, WOOD, 11)
    w.turned((0.24, 2.0, 0.3), (0.6, 0.55, 0.6), [(0, 0.22), (0.5, 0.17), (0.5, 0.17), (0.5, 0.0, PINE)], DARK * 1.2, WOOD, 8)
    w.beam((0.62, 3.05, 0.35), (-0.75, 4.05, 0.5), 0.12, 0.09, PINE)
    w.plate([(0.55, 3.35, 0.36), (0.25, 3.35, 0.36), (0.0, 2.95, 0.3), (0.35, 2.7, 0.28), (0.78, 2.85, 0.3)], 0.09, STEEL, METAL)
    leaves(w, [(0.4, 0.4, 0.4), (-0.4, 0.8, 0.35), (0.35, 1.3, 0.4), (-0.35, 1.8, 0.3), (0.3, 2.3, 0.35), (-0.3, 2.8, 0.2), (0, 0.3, -0.5)], 130, 0.36, (IVY, LEAF), 0.28, RED)
    tufts(w, ((0.6, 0.4), (-0.6, 0.3)))


SIT = dict(hip=(0, 0.42, -0.04), chest=(0, 0.65, -0.03), head=(0, 0.86, 0.0), ll=(0.07, 0.42, 0), rl=(-0.07, 0.42, 0), lk=(0.1, 0.43, 0.24), rk=(-0.1, 0.43, 0.24), lf=(0.1, 0.18, 0.24), rf=(-0.1, 0.18, 0.24))


def viking8(w):
    c = rgb(206, 208, 210)
    y = pedestal(w, (0, 0, 0), 1.5, 1.7, 1.35, GREY)
    w.block((0, y + 0.55, -0.3), (1.1, 1.0, 0.8), c * 0.85, 0.04)
    w.block((0, y + 1.3, -0.72), (1.1, 1.3, 0.2), c * 0.85, 0.04)
    who = figure(w, (0, y - 0.42, -0.1), 3.1, c, 0, None, None, 0.115, 1.2, le=(0.2, 0.5, 0.06), lh=(0.12, 0.46, 0.22), re=(-0.21, 0.52, 0.05), rh=(-0.19, 0.55, 0.26), **SIT)
    helmet(w, who, c * 0.92, None, c)
    beard(w, who, c * 0.95, 1.3)
    q = who["rh"]
    w.rod((q[0], y, q[2] + 0.05), (q[0], y + 2.6, q[2] + 0.02), 0.06, c * 0.8, STONE)
    for s in (-1, 1):
        w.plate([(q[0] + 0.05 * s, y + 2.45, q[2] + 0.02), (q[0] + 0.48 * s, y + 2.68, q[2] + 0.02), (q[0] + 0.52 * s, y + 2.0, q[2] + 0.02), (q[0] + 0.05 * s, y + 2.15, q[2] + 0.02)], 0.09, c * 0.9, STONE)
    tufts(w, ((0.95, 0.9), (-0.95, 0.8)))


def viking9(w):
    """A smith at the block, a horn beside them."""
    c = rgb(178, 176, 172)
    w.turned((0, 0, 0), UP, [(0, 1.45), (0.25, 1.4), (0.25, 0)], GREY * 0.85, STONE, 14)
    who = figure(w, (-0.35, 0.25, -0.25), 2.75, c, 0.35, None, None, 0.12, 1.2, rh=(-0.2, 0.86, 0.22), re=(-0.24, 0.72, 0.03), lh=(0.12, 0.52, 0.26), le=(0.19, 0.6, 0.06))
    w.turned(who["head"] + UP * 0.12, UP, [(0, 0.55), (0.05, 0.53), (0.09, 0.33), (0.42, 0.25), (0.5, 0.0)], c * 0.75, STONE, 13)
    beard(w, who, c, 1.0)
    w.rod(who["rh"] - UP * 0.12, who["rh"] + UP * 0.7, 0.05, OAK)
    w.block(who["rh"] + UP * 0.75, (0.5, 0.26, 0.26), IRON, 0.02, 0.4, METAL)
    w.turned((0.35, 0.25, 0.62), UP, [(0, 0.42), (0.75, 0.38), (0.75, 0.38), (0.76, 0, PINE)], OAK, WOOD, 11)
    w.beam((0.05, 1.12, 0.62), (0.75, 1.12, 0.62), 0.2, 0.22, IRON, METAL)
    line, r = smooth([(1.0, 0.35, -0.2), (1.35, 0.6, -0.1), (1.4, 1.2, 0), (1.1, 1.65, 0.05)], [0.27, 0.22, 0.13, 0.02])
    w.tube(line, r, BONE_, STONE, 9)
    w.ring(line[1], line[1] - line[0], 0.26, 0.04, GOLD, METAL, 12, 5)


def viking10(w):
    pool(w, (0, 0.18, 0.3), 2.7, rgb(56, 136, 170), 22, 1.3)
    for (ax, az), (bx, bz) in (((-3.6, 0.8), (-3.4, -2.6)), ((-3.4, -2.6), (2.6, -2.7))):
        a, b = V([ax, 0, az]), V([bx, 0, bz])
        n = int(np.linalg.norm(b - a) / 0.8)
        turn_ = math.atan2(-(b - a)[2], (b - a)[0])
        for row in range(3):
            for i in range(n - row % 2):
                w.block(mix(a, b, (i + 0.5 + 0.5 * (row % 2)) / n) + UP * (0.2 + 0.4 * row), (0.86, 0.42, 0.62), GREY * w.dice.uniform(0.85, 1.12), 0.08, turn_)
    for i in range(13):
        a = -0.5 + i * 0.27
        boulder(w, (3.45 * math.cos(a), 0, 0.3 + 2.75 * math.sin(a)), (0.42, 0.36, 0.36), GREY, None, 0.25, i, 5)
    boulder(w, (2.7, 0, -1.9), (1.2, 2.9, 0.95), [rgb(150, 140, 128), GREY], MOSS, 0.22, 6, 10)
    leaves(w, [(2.6, 0.6, -1.1), (3.2, 1.4, -1.3), (2.2, 2.2, -1.3), (2.7, 3.2, -1.7), (-3.0, 1.4, -2.4), (-1.5, 1.35, -2.5)], 130, 0.55)
    lilies(w, (-0.2, 0.18, 0.4), 1.9, 13)
    for i, c in enumerate(([RED, WHITE], [VIOLET], [BLOSSOM, ORANGE], [PINK])):
        blooms(w, ((-3.3, 0, 1.4), (-1.5, 0, 3.0), (1.6, 0, 3.0), (3.6, 0, 0.8))[i], 0.55, 9, 0.8, c, True, 0.022, 0.25)
    grass(w, (-2.6, 0.1, -1.6), 18, 0.5, 1.9, IVY)
    grass(w, (1.1, 0.1, -1.9), 14, 0.5, 1.7, IVY)
    tufts(w, ((-2.6, 2.4), (0.2, 3.1), (2.9, 2.2)), 9, 0.7)


def viking11(w):
    """The hide of a cow over a rock."""
    boulder(w, (0, 0, -0.1), (1.9, 2.7, 1.1), rgb(150, 142, 134), MOSS, 0.2, 9, 11)
    for s in (-1, 1):
        w.beam((2.2 * s, -0.1, 0.8), (1.6 * s, 4.4, 0.3), 0.17, 0.17, OAK)
    w.beam((-2.1, 4.1, 0.35), (2.1, 4.1, 0.35), 0.16, 0.16, OAK)
    n, k = w.many(16, 6), w.many(13, 5)
    x, y = np.meshgrid(np.linspace(-1, 1, n + 1), np.linspace(0, 1, k + 1))
    wide = 1.45 + 0.32 * np.cos(y * 2 * PI) + 0.1 * np.sin(y * 17)
    places = np.stack([x * wide, 4.1 - 3.2 * y - 0.25 * (np.abs(x) < 0.4) * y, 0.45 + 0.95 * y + 0.13 * np.sin(x * 5 + y * 4)], 2)
    normals = np.cross(np.gradient(places, axis=1), np.gradient(places, axis=0)).reshape(-1, 3)
    normals = unit(normals * np.where(normals[:, 2] < 0, -1, 1)[:, None])
    flat = places.reshape(-1, 3)
    tint = np.where((noise(flat * V([1.25, 1.1, 0.3]) + 5, 4) > 0.5)[:, None], WHITE * 0.97, rgb(124, 68, 38))
    i = (np.arange(k)[:, None] * (n + 1) + np.arange(n)).reshape(-1)
    triangles = np.concatenate([np.stack([i, i + n + 1, i + 1], 1), np.stack([i + 1, i + n + 1, i + n + 2], 1)])
    uv = flat[:, :2]
    w.add(flat, normals, uv, tint, CLOTH, triangles)
    w.add(flat - normals * 0.05, -normals, uv, np.repeat([rgb(214, 180, 144)], len(flat), 0), CLOTH, triangles[:, ::-1])
    leaves(w, [(-1.9, 0.6, 0.7), (-1.9, 1.6, 0.6), (-1.8, 2.8, 0.5), (-1.6, 3.9, 0.4), (1.5, 0.7, 0.6), (1.6, 1.5, 0.3)], 120, 0.42)
    tufts(w, ((-1.6, 1.2), (1.7, 1.1), (0.2, 1.7)), 9, 0.7)


def viking12(w):
    boulder(w, (0, 0, 0), (2.3, 6.4, 1.9), [rgb(158, 118, 88), rgb(222, 212, 196)], MOSS, 0.24, 11, 16, 1.0, 0.03)
    boulder(w, (1.7, 0, 1.0), (1.1, 1.7, 0.95), [rgb(158, 118, 88), rgb(222, 212, 196)], MOSS, 0.25, 4, 8)
    leaves(w, [(-1.6, 0.9, 1.0), (-1.7, 2.2, 0.8), (-1.3, 3.6, 0.8), (-0.8, 5.0, 0.7), (0, 6.6, 0.4), (0.7, 7.4, 0), (1.4, 4.2, 0.6), (1.7, 2.7, 0.4), (0.3, 5.8, 0.9), (0, 1.2, 1.8)], 230, 0.75, (IVY, LEAF), 0.42)
    for i, c in enumerate(([RED, WHITE], [VIOLET, PINK], [BLOSSOM])):
        blooms(w, ((-1.6, 0, 1.6), (0.4, 0, 2.2), (2.6, 0, 0.5))[i], 0.6, 11, 0.85, c, True, 0.025, 0.27)
    blooms(w, (0.2, 7.2, 0.1), 0.5, 7, 0.6, [WHITE, PINK], True, 0.02, 0.24)
    tufts(w, ((-2.3, 0.4), (2.5, -0.6), (-0.6, 2.2)), 10, 0.8)


# ---- Mayans

def maya1(w):
    pot(w, (0, 0, 0), 1.6, 0.95, CLAY, [(0.2, 0.3, TURQUOISE), (0.4, 0.55, BLOSSOM), (0.62, 0.7, RED)])
    for i in range(3):
        a = i * 2.1
        w.rod(round_(a, (0, 1.4, 0), 0.4), round_(a, (0, 1.4, 0), 0.12, 2.7), 0.04, PINE)
    leaves(w, [(0, 1.9, 0), (0.4, 2.3, 0.2), (-0.4, 2.5, 0.1), (0.1, 3.0, 0.2), (0, 3.6, 0), (-0.8, 1.8, 0.4), (0.9, 1.9, 0.2), (0.9, 1.3, 0.5)], 170, 0.6, (LEAF, IVY), 0.42)
    for i in range(few(w, 12, 5)):
        a = i * 2.4
        q = round_(a, (0, 1.7 + 0.2 * (i % 12), 0), 0.72 - 0.02 * i)
        flower(w, q, unit(round_(a, (0, 0.4, 0), 1)), 0.24, 6, ORANGE, BLOSSOM)


def face(w, at, wide, colour, dark, deep=0.1):
    """A broad face on something flat that looks to +z."""
    at = V(at, float)
    for s in (-1, 1):
        w.block(at + V([0.42 * s, 0.22, 0]) * wide, (0.44 * wide, 0.3 * wide, deep), colour, 0.02)
        w.block(at + V([0.42 * s, 0.2, 0.04]) * wide, (0.28 * wide, 0.17 * wide, deep), dark, 0.02)
        w.ball(at + V([0.42 * s, 0.2, 0.1]) * wide, 0.06 * wide, WHITE, STONE, 6)
    w.beam(at + V([0, 0.4, 0.02]) * wide, at + V([0, -0.12, 0.12]) * wide, 0.24 * wide, 0.2 * wide, colour, STONE, (0, 0, 1), 1.5)
    w.block(at + V([0, -0.42, 0.02]) * wide, (0.9 * wide, 0.32 * wide, deep), colour, 0.02)
    w.block(at + V([0, -0.42, 0.05]) * wide, (0.7 * wide, 0.17 * wide, deep), dark, 0.02)
    for x in (-0.24, -0.08, 0.08, 0.24):
        w.block(at + V([x, -0.4, 0.1]) * wide, (0.11 * wide, 0.12 * wide, deep), WHITE, 0.02)


def maya2(w):
    """A giant's head."""
    c = rgb(170, 152, 134)
    boulder(w, (0, -0.15, 0), (1.45, 3.1, 1.3), c, None, 0.05, 2, 12)
    w.turned((0, 2.35, 0), UP, [(0, 1.42), (0.12, 1.5), (0.5, 1.45), (0.62, 1.3), (1.1, 1.0), (1.5, 0.5), (1.6, 0)], c * 0.85, STONE, 18)
    for i in range(9):
        a = -1.6 + i * 0.4
        w.block(round_(a, (0, 2.66, 0), 1.47), (0.36, 0.34, 0.14), c, 0.03, a)
    for s in (-1, 1):
        w.ball((0.55 * s, 1.95, 1.06), (0.3, 0.2), c * 1.05, STONE, 10, (0.3 * s, 0, 1))
        w.ball((0.56 * s, 1.95, 1.2), (0.17, 0.12), c * 0.5, STONE, 8, (0.3 * s, 0, 1))
        w.beam((0.2 * s, 2.24, 1.2), (0.95 * s, 2.2, 0.95), 0.2, 0.2, c, STONE)
        w.block((1.45 * s, 1.6, 0.1), (0.24, 0.95, 0.5), c, 0.04)
        w.ball((1.55 * s, 1.1, 0.1), 0.2, TURQUOISE, METAL, 9)
    w.beam((0, 2.1, 1.12), (0, 1.35, 1.42), 0.34, 0.3, c * 1.05, STONE, (0, 0, 1), 1.75)
    w.tube([(-0.62, 0.88, 1.05), (-0.25, 0.97, 1.24), (0.25, 0.97, 1.24), (0.62, 0.88, 1.05)], 0.14, c * 1.08, STONE, 7)
    w.tube([(-0.6, 0.76, 1.05), (0, 0.65, 1.26), (0.6, 0.76, 1.05)], 0.15, c, STONE, 7)
    rubble(w, (0, 0, 0), 1.8, 8, 0.35, c, 1.4)
    tufts(w, ((1.3, 0.9), (-1.3, 0.8)))


CROSS = dict(hip=(0, 0.13, 0), chest=(0, 0.42, 0.02), head=(0, 0.68, 0.05), ll=(0.09, 0.11, 0), rl=(-0.09, 0.11, 0), lk=(0.33, 0.1, 0.14), rk=(-0.33, 0.1, 0.14), lf=(-0.02, 0.05, 0.33), rf=(0.02, 0.07, 0.27))
CROSSED = {"l": (-1, 0, 0.2), "r": (1, 0, 0.2)}


def idol(w, y, size, colour, **pose):
    who = figure(w, (0, y, 0), size, colour, 0, None, colour * 0.85, 0.16, 1.3, CROSSED, STONE, 0, **CROSS, **pose)
    w.ring(who["chest"] + UP * size * 0.05, UP, size * 0.14, size * 0.035, TURQUOISE, STONE, 14, 6)
    w.ring(who["hip"] + UP * size * 0.02, UP, size * 0.155, size * 0.03, TURQUOISE, STONE, 14, 6)
    r = who["r"]
    w.ring(who["head"] + UP * r * 0.45, UP, r * 0.98, r * 0.16, TURQUOISE, STONE, 14, 6)
    for s in (-1, 1):
        w.turned(who["head"] + V([r * 0.9 * s, -r * 0.1, 0]), (s, 0, 0), [(0, r * 0.3), (r * 0.18, r * 0.3), (r * 0.18, 0)], TURQUOISE, STONE, 10)
    return who


def feathers(w, who, colours, long=1.6, many=13):
    r = who["r"]
    for i in range(few(w, many, 7)):
        a = 1.45 * (2 * i / max(few(w, many, 7) - 1, 1) - 1)
        leaf(w, who["head"] + UP * r * 0.6 - V([0, 0, r * 0.15]), unit(V([math.sin(a), math.cos(a) + 0.12, -0.18])), r * long, r * 0.2, colours[i % len(colours)], 0.18, 3)


def maya3(w):
    c = rgb(168, 84, 58)
    y = steps(w, (0, 0, 0), 2.7, 2.4, 0.95, 2, SAND, 0.8)
    w.block((0, 0.5, 1.02), (1.6, 0.25, 0.3), TURQUOISE, 0.02)
    who = idol(w, y, 3.7, c, rh=(-0.36, 0.42, 0.2), re=(-0.24, 0.33, 0.02), lh=(0.32, 0.34, 0.22), le=(0.23, 0.32, 0.02))
    feathers(w, who, [TURQUOISE, RED, BLOSSOM], 2.0)
    w.rod((who["rh"][0], 0.6, who["rh"][2]), (who["rh"][0], 5.0, who["rh"][2] - 0.1), 0.055, PINE)
    w.turned((who["rh"][0], 4.95, who["rh"][2] - 0.1), UP, [(0, 0.06), (0.1, 0.16), (0.6, 0.0)], NIGHT, STONE, 5)
    w.rod(who["lh"] - UP * 0.2, who["lh"] + UP * 0.45, 0.05, PINE)
    w.ball(who["lh"] + UP * 0.65, (0.22, 0.28), ORANGE, STONE, 10)


def maya4(w):
    c = rgb(178, 90, 60)
    y = steps(w, (0, 0, 0), 2.6, 2.3, 0.8, 2, SAND * 0.95, 0.82)
    who = idol(w, y, 3.7, c, rh=(-0.38, 0.5, 0.18), re=(-0.27, 0.32, 0.03), lh=(0.38, 0.5, 0.18), le=(0.27, 0.32, 0.03))
    for h in ("lh", "rh"):
        bowl(w, who[h] + UP * 0.08, 0.36, 0.26, GOLD, ORANGE)
        w.fires.append(tuple(who[h] + UP * 0.28))
    w.turned(who["head"] + UP * who["r"] * 0.75, UP, [(0, who["r"] * 0.9), (0.18, who["r"] * 1.05), (0.4, who["r"] * 1.1), (0.4, 0)], c * 0.8, STONE, 12)


def maya5(w):
    pot(w, (0, 0, 0), 1.75, 0.8, rgb(214, 150, 92), [(0.14, 0.2, NIGHT), (0.3, 0.42, RED), (0.42, 0.52, WHITE), (0.52, 0.6, TURQUOISE), (0.72, 0.78, NIGHT)])
    blooms(w, (0, 1.55, 0), 0.75, 19, 1.35, [ORANGE, rgb(250, 90, 30), BLOSSOM], True, 0.022, 0.28)
    grass(w, (0, 1.55, 0), 14, 0.5, 0.95)


def maya6(w):
    y, c = 0.0, rgb(196, 176, 142)
    for wide, high in ((2.1, 0.5), (1.7, 0.55), (1.25, 2.2), (1.5, 0.35), (1.05, 1.0), (1.3, 0.3), (0.75, 0.5)):
        w.block((0, y + high / 2, 0), (wide, high * 1.01, wide * 0.72), c * (0.94 + 0.08 * (high < 0.4)), 0.02)
        y += high
    face(w, (0, 2.35, 0.46), 1.05, c * 1.08, c * 0.5)
    face(w, (0, 4.1, 0.38), 0.75, c * 1.08, c * 0.5)
    for k in range(3):
        w.block((0, 0.72 + 0.16 * k, 0.62), (0.9 - 0.2 * k, 0.1, 0.06), TURQUOISE, 0.01)
    leaves(w, [(-0.8, 0.8, 0.4), (-0.6, 1.5, 0.4), (0.7, 3.4, 0.4)], 45, 0.36)
    tufts(w, ((-1.0, 0.7), (1.0, 0.6)))


def maya7(w):
    c = rgb(174, 158, 134)
    w.block((0, 0.2, 0), (2.0, 0.4, 1.7), c * 0.85, 0.03)
    w.block((0, 1.9, 0), (1.45, 3.1, 1.2), c, 0.03)
    w.block((0, 3.5, 0), (1.75, 0.3, 1.45), c * 0.9, 0.03)
    face(w, (0, 2.6, 0.6), 1.1, c * 1.1, c * 0.45)
    face(w, (0, 1.15, 0.6), 1.0, c * 1.1, c * 0.45)
    for s in (-1, 1):
        for y in (1.1, 2.5):
            w.turned((0.72 * s, y, 0), (s, 0, 0), [(0, 0.4), (0.1, 0.36), (0.1, 0.2), (0.06, 0.18), (0.06, 0)], c * 1.05, STONE, 12)
    leaves(w, [(0.7, 0.6, 0.6), (0.75, 1.4, 0.5)], 35, 0.4)
    tufts(w, ((0.9, 0.9), (-1.0, 0.8)))


def maya8(w):
    c = rgb(198, 180, 148)
    y = steps(w, (0, 0, 0), 1.5, 1.5, 0.5, 2, c, 0.7)
    w.turned((0, y, 0), UP, [(0, 0.4), (3.3, 0.33)], c, STONE, 14)
    for h, r, colour in ((0.5, 0.42, TURQUOISE), (1.5, 0.41, c * 0.7), (2.5, 0.4, TURQUOISE), (2.75, 0.4, RED)):
        w.turned((0, y + h, 0), UP, [(0, r * 0.8), (0, r), (0.2, r), (0.2, r * 0.8)], colour, STONE, 14)
    w.block((0, y + 3.45, 0), (1.05, 0.32, 1.05), c, 0.02)
    w.block((0, y + 3.95, 0), (0.75, 0.75, 0.75), c, 0.02)
    face(w, (0, y + 3.95, 0.36), 0.62, c * 1.1, c * 0.5, 0.06)
    w.block((0, y + 4.42, 0), (0.95, 0.2, 0.95), TURQUOISE, 0.02)
    w.turned((0, y + 4.5, 0), UP, [(0, 0.35), (0.4, 0.05)], c, STONE, 4, PI / 4, 1, False)


def maya9(w):
    """A fire that is seen from far."""
    c = rgb(190, 170, 140)
    w.block((0, 0.2, 0), (2.3, 0.4, 2.3), c * 0.85, 0.03)
    w.block((0, 0.95, 0), (1.7, 1.15, 1.7), GOLD * 0.95, 0.02, 0, METAL)
    w.block((0, 1.62, 0), (1.95, 0.24, 1.95), c, 0.02)
    for k in range(4):
        w.put((0, 0, 0), (0, k * PI / 2, 0))
        w.turned((0, 0.95, 0.85), (0, 0, 1), [(0, 0.46), (0.08, 0.42), (0.14, 0.2), (0.16, 0)], rgb(255, 224, 110), METAL, 14)
        for i in range(8):
            a = i * PI / 4
            q = V([math.sin(a), math.cos(a), 0])
            w.beam(V([0, 0.95, 0.88]) + q * 0.45, V([0, 0.95, 0.88]) + q * 0.72, 0.15, 0.06, rgb(255, 224, 110), METAL, (0, 0, 1), 0.2)
        w.put()
    w.turned((0, 1.7, 0), UP, [(0, 0.62), (0.2, 0.5), (3.4, 0.42), (3.5, 0.62), (3.7, 0.66), (3.7, 0)], c, STONE, 14)
    for h in (1.1, 2.3):
        w.turned((0, 1.7 + h, 0), UP, [(0, 0.44), (0, 0.55), (0.25, 0.54), (0.25, 0.42)], TURQUOISE, STONE, 14)
    bowl(w, (0, 5.4, 0), 0.95, 0.75, GOLD, ORANGE)
    w.fires.append((0, 5.95, 0))


def maya10(w):
    c = rgb(182, 166, 140)
    w.block((0, 0.15, 0), (1.6, 0.3, 1.0), c * 0.85, 0.04)
    w.block((0, 1.1, 0), (1.15, 1.7, 0.5), c, 0.03)
    w.turned((0, 1.95, -0.25), (0, 0, 1), [(0, 0), (0, 0.57), (0.5, 0.57), (0.5, 0)], c, STONE, 14)
    face(w, (0, 1.35, 0.25), 0.95, c * 1.1, c * 0.45)
    tufts(w, ((0.7, 0.5), (-0.7, 0.4)))


def maya11(w):
    """The calendar."""
    c = rgb(200, 182, 150)
    w.turned((0, 0, 0), UP, [(0, 2.35), (0.35, 2.3), (0.35, 2.3), (0.35, 2.02), (0.35, 2.02), (0.27, 2.0, c * 0.7), (0.27, 1.62, c * 0.7), (0.38, 1.6), (0.38, 1.12), (0.38, 1.12), (0.3, 1.1, TURQUOISE), (0.3, 0.76, TURQUOISE), (0.42, 0.74), (0.42, 0)], c, STONE, 28)
    n = 20 if w.fine > 0.4 else 8
    for i in range(n):
        a = i * 2 * PI / n
        w.block(round_(a, (0, 0, 0), 1.82, 0.31), (0.3, 0.14, 0.24), (c, RED * 0.9, c, BLOSSOM * 0.9)[i % 4], 0.03, a)
    for i in range(8):
        a = i * PI / 4
        w.beam(round_(a, (0, 0.38, 0), 1.1), round_(a, (0, 0.38, 0), 1.58), 0.36, 0.12, c * 1.1, STONE, UP, 0.12)
        if w.fine > 0.4:
            w.ball(round_(a + 0.39, (0, 0.33, 0), 0.93), 0.09, GOLD, METAL, 7)
    # the sun's face in its middle
    w.put((0, 0.42, 0), (-PI / 2, 0, 0))
    face(w, (0, 0, 0), 0.72, c * 1.12, c * 0.45)
    w.put()
    tufts(w, ((2.1, 1.0), (-1.9, 1.3), (-2.0, -1.2)), 7, 0.5)


def maya12(w):
    c = rgb(190, 172, 142)
    for s in (-1, 1):
        w.block((1.0 * s, 0.4, 0), (0.5, 0.8, 1.0), c * 0.9, 0.03)
        w.block((1.95 * s, 0.35, 0), (0.85, 0.7, 0.85), c, 0.03)
        pot(w, (1.95 * s, 0.7, 0), 0.8, 0.45, CLAY, [(0.35, 0.55, TURQUOISE)])
        for i in range(few(w, 11, 6)):
            a = i * 2.4
            leaf(w, (1.95 * s, 1.4, 0), unit(V([math.sin(a), 1.2 + 0.3 * (i % 3), math.cos(a)])), 1.7, 0.16, (LEAF, IVY)[i % 2], 0.65, 4)
        flower(w, (1.95 * s, 2.6, 0.1), (0, 1, 0.6), 0.32, 6, BLOSSOM, RED)
    w.block((0, 0.92, 0), (2.9, 0.26, 1.15), c, 0.03)
    w.block((0, 1.5, -0.45), (2.5, 0.95, 0.25), c, 0.03)
    w.block((0, 1.55, -0.3), (1.8, 0.5, 0.08), TURQUOISE, 0.02)
    face(w, (0, 1.55, -0.24), 0.5, c, c * 0.5, 0.05)


# ---- Trojans

def trojan1(w):
    """A harp."""
    y = steps(w, (0, 0, 0), 1.7, 1.2, 0.3, 2, SLATE, 0.85)
    for x in (-0.48, 0.48):
        for z in (-0.26, 0.26):
            w.rod((x, y, z), (x, y + 0.75, z), 0.12, SLATE * 1.2, STONE, 10)
    w.block((0, y + 0.45, 0), (0.7, 0.9, 0.35), SLATE * 0.8, 0.02)
    w.block((0, y + 0.85, 0), (1.45, 0.2, 0.95), SLATE * 1.1, 0.02)
    y += 0.95
    left, right = smooth([(-0.15, y, 0), (-0.72, y + 0.5, 0), (-0.75, y + 1.4, 0), (-0.4, y + 2.1, 0), (-0.62, y + 2.55, 0)], [0.15, 0.13, 0.1, 0.09, 0.05]), smooth([(0.15, y, 0), (0.72, y + 0.5, 0), (0.75, y + 1.4, 0), (0.4, y + 2.1, 0), (0.62, y + 2.55, 0)], [0.15, 0.13, 0.1, 0.09, 0.05])
    for line, r in (left, right):
        w.tube(line, r, GOLD, METAL, 9)
    for s in (-1, 1):
        w.ball((0.66 * s, y + 2.6, 0), 0.12, GOLD, METAL, 8)
    w.block((0, y + 0.1, 0), (0.62, 0.3, 0.3), GOLD, 0.02, 0, METAL)
    w.rod((-0.62, y + 1.95, 0), (0.62, y + 1.95, 0), 0.07, GOLD * 0.9, METAL)
    for i in range(7):
        x = -0.3 + 0.1 * i
        w.rod((x * 0.7, y + 0.2, 0), (x, y + 1.95, 0), 0.014 / max(w.fine, 0.5), WHITE, METAL, 4)


def trojan2(w):
    """A picture out of small stones."""
    w.turned((0, 0, 0), UP, [(0, 2.2), (0.18, 2.18), (0.18, 1.9), (0.18, 1.9), (0.16, 1.89, rgb(60, 120, 80)), (0.16, 0, rgb(222, 214, 196))], SNOW, STONE, 28)
    for k, (out, colour, other) in enumerate(((1.75, rgb(60, 130, 84), rgb(90, 160, 104)), (1.47, RED * 0.85, rgb(226, 120, 80)), (1.19, SNOW, SAND), (0.91, rgb(60, 130, 84), GOLD), (0.63, RED * 0.85, rgb(226, 120, 80)), (0.35, rgb(60, 90, 170), SNOW))):
        n = max(int(2 * PI * out / 0.28), 5) if w.fine > 0.4 else 10
        if w.fine < 0.2:
            w.turned((0, 0.17, 0), UP, [(0, out + 0.14), (0.02 + 0.004 * k, out + 0.12), (0.02 + 0.004 * k, 0)], colour, STONE, 14)
            continue
        for i in range(n):
            a = i * 2 * PI / n
            w.block(round_(a, (0, 0.17, 0), out), (2 * PI * out / n * 0.92, 0.07, 0.25), (colour, other)[(i // 2 + k) % 2], 0.03, a)
    w.turned((0, 0.16, 0), UP, [(0, 0.2), (0.05, 0.18), (0.05, 0)], GOLD, METAL, 10)
    tufts(w, ((2.2, 0.6), (-2.1, 0.9), (-1.5, -1.8)), 7, 0.4)


def trojan3(w):
    """The sky as rings, with what goes round in it."""
    w.turned((0, 0, 0), UP, [(0, 1.75), (0.3, 1.7), (0.3, 1.7), (0.3, 1.45), (0.3, 1.45), (0.3, 1.4, NIGHT), (0.3, 1.0, NIGHT), (0.45, 1.0), (0.45, 0.4), (0.9, 0.35), (1.1, 0.5), (1.1, 0)], SLATE * 1.15, STONE, 24)
    for i in range(10):
        w.ball(round_(i * PI / 5, (0, 0.3, 0), 1.21), (0.11, 0.05), GOLD, METAL, 5, UP, True)
    middle = V([0, 3.35, 0])
    w.turned((0, 1.05, 0), UP, [(0, 0.32), (0.2, 0.14), (0.75, 0.1)], GOLD, METAL, 10)
    for i, (way, r) in enumerate((((0, 0, 1), 1.65), ((1, 0, 0), 1.6), ((0.35, 1, 0.1), 1.55), ((-0.5, 0.75, 0.4), 1.3))):
        w.ring(middle, unit(way), r, 0.065, GOLD * (1.0 - 0.06 * i), METAL, 30, 6)
    w.rod(middle - UP * 1.7, middle + UP * 1.95, 0.05, GOLD, METAL, 7)
    w.ball(middle, 0.45, rgb(255, 226, 90), METAL, 14)
    for a, r, size, c in ((0.6, 0.85, 0.16, rgb(90, 140, 230)), (2.4, 1.15, 0.2, RED), (4.1, 1.0, 0.14, COPPER), (5.3, 1.5, 0.2, rgb(220, 160, 90))):
        w.ball(round_(a, middle, r, 0.3 * math.sin(a)), size, c, METAL, 9)


def trojan4(w):
    c = rgb(86, 124, 190)
    w.block((0, 0.12, 0), (3.8, 0.24, 2.2), SNOW * 0.9, 0.03)
    for x, z, high, broken in ((-1.2, -0.3, 3.3, 0.7), (0.15, -0.4, 2.2, 0.9), (1.35, -0.1, 1.2, 0.6)):
        base(w, (x, 0.22, z), 0.36, 0.42, SNOW)
        shaft(w, (x, 0.62, z), UP, high, 0.35, 0.31, c, 9, broken)
    shaft(w, (-0.6, 0.55, 0.9), (1, 0.02, 0.15), 1.5, 0.32, 0.3, c, 9, 0.35)
    leaves(w, [(-1.2, 0.8, 0.1), (-1.0, 1.6, 0), (-1.3, 2.4, 0), (-1.1, 3.4, -0.1), (0.2, 0.9, 0), (0.1, 1.8, 0), (1.3, 0.8, 0.2)], 130, 0.45)
    blooms(w, (1.3, 0.1, 0.9), 0.55, 11, 0.75, [RED, PINK, WHITE], True, 0.02, 0.23)
    blooms(w, (-1.6, 0, 1.0), 0.4, 7, 0.65, [BLOSSOM, WHITE], True, 0.02, 0.2)
    rubble(w, (0.4, 0.1, 0.3), 1.7, 8, 0.3, c, 0.9)


def trojan5(w):
    black, clay = rgb(40, 32, 32), rgb(206, 84, 48)
    w.block((0, 0.12, 0), (1.35, 0.24, 1.35), clay * 0.8, 0.02)
    w.turned((0, 0.22, 0), UP, [(0, 0.55), (0.15, 0.4), (0.7, 0.36), (0.82, 0.55), (0.95, 0.55), (0.95, 0)], clay, STONE, 14)
    rows = [(0, 0.0, black), (0, 0.33, black), (0.12, 0.3, black), (0.18, 0.14, black), (0.3, 0.2, black)]
    for h, r, c in ((0.6, 0.5, black), (0.6, 0.5, clay), (0.95, 0.76, clay), (0.95, 0.76, WHITE), (1.08, 0.8, WHITE), (1.08, 0.8, black), (1.55, 0.78, black), (1.55, 0.78, clay), (1.8, 0.62, clay), (1.8, 0.62, black), (2.05, 0.28, black), (2.4, 0.22, black), (2.4, 0.22, WHITE), (2.5, 0.23, WHITE), (2.5, 0.23, black), (2.72, 0.4, black), (2.78, 0.4, black), (2.78, 0.3, black), (2.7, 0.0, black)):
        rows.append((h, r, c))
    w.turned((0, 1.15, 0), UP, rows, black, METAL, 20)
    for s in (-1, 1):
        w.tube(*smooth([(0.2 * s, 3.7, 0), (0.62 * s, 3.78, 0), (0.82 * s, 3.3, 0), (0.68 * s, 2.85, 0)], [0.06] * 4), black, METAL, 7)
    if w.fine > 0.4:   # people that dance round it
        for i in range(8):
            a = i * PI / 4
            at = round_(a, (0, 2.45, 0), 0.79)
            side = V([math.cos(a), 0, -math.sin(a)])
            w.ball(at + UP * 0.16, 0.055, clay, STONE, 5)
            w.tube([at + UP * 0.1, at - UP * 0.05, at - UP * 0.17 + side * 0.08], 0.032, clay, STONE, 4)
            w.tube([at + side * 0.12 + UP * 0.12, at + UP * 0.05, at - side * 0.12 + UP * 0.02], 0.022, clay, STONE, 4)
    tufts(w, ((0.8, 0.6), (-0.8, 0.5), (0.2, 0.95)))


def trojan6(w):
    y = steps(w, (0, 0, 0), 1.9, 1.9, 0.6, 3, SNOW, 0.6)
    w.turned((0, y, 0), UP, [(0, 0.0), (0, 0.42), (0.14, 0.4), (0.3, 0.17), (0.45, 0.2), (0.9, 0.55), (1.5, 0.78), (1.9, 0.72), (2.2, 0.45), (2.5, 0.3), (2.85, 0.32), (2.85, 0.32), (2.85, 0.33, SNOW), (3.15, 0.55, SNOW), (3.25, 0.58, SNOW), (3.25, 0.44, SNOW), (3.0, 0.2, NIGHT), (3.0, 0.0, NIGHT)], NIGHT, METAL, 20)
    for h, r in ((0.95, 0.6), (1.72, 0.79), (2.42, 0.36)):
        w.ring((0, y + h, 0), UP, r, 0.04, GOLD, METAL, 22, 5)
    if w.fine > 0.4:
        for i in range(9):
            a = i * 2 * PI / 9
            w.tube(*smooth([round_(a, (0, y, 0), 0.68, 1.08), round_(a + 0.25, (0, y, 0), 0.78, 1.35), round_(a + 0.05, (0, y, 0), 0.79, 1.6), round_(a - 0.12, (0, y, 0), 0.78, 1.45)], [0.035] * 4), GOLD, METAL, 5)
    for s in (-1, 1):
        w.tube(*smooth([(0.32 * s, y + 2.75, 0), (0.75 * s, y + 2.8, 0), (0.95 * s, y + 2.3, 0), (0.68 * s, y + 1.95, 0)], [0.06, 0.07, 0.06, 0.05]), GOLD, METAL, 7)


def trojan7(w):
    """Somebody who does their hair, high up."""
    c = SNOW
    y = steps(w, (0, 0, 0), 3.0, 3.0, 0.45, 2, SLATE, 0.88)
    y = pedestal(w, (0, y, 0), 2.0, 2.0, 2.6, SLATE * 1.12, GOLD)
    w.block((0, y + 0.2, 0), (1.9, 0.4, 1.5), c * 0.93, 0.04)
    who = figure(w, (0, y + 0.02, -0.1), 3.6, c, 0, None, c * 0.88, 0.1, 0.92, {"l": (1, -0.2, 0.2), "r": (1, -0.2, 0.3)}, hip=(-0.05, 0.19, 0), chest=(0, 0.42, 0.01), head=(0.01, 0.62, 0.02), ls=(0.11, 0.46, 0), rs=(-0.11, 0.46, 0),
                 le=(0.27, 0.6, 0.02), re=(-0.27, 0.6, 0.02), lh=(0.1, 0.7, -0.03), rh=(-0.1, 0.7, -0.03), ll=(0.0, 0.18, 0.03), rl=(-0.08, 0.17, 0.02), lk=(0.18, 0.17, 0.2), rk=(0.1, 0.14, 0.24), lf=(0.33, 0.12, 0.06), rf=(0.28, 0.11, 0.12))
    w.tube(*smooth([who["head"] - who["face"] * 0.3, who["head"] - V([0, 0.5, 0.42]), who["head"] - V([0.05, 1.1, 0.35])], [0.3, 0.22, 0.05]), c * 0.88, STONE, 8)
    w.tube(*smooth([who["hip"] + V([-0.45, 0.1, 0.1]), who["hip"] + V([0.1, 0.15, 0.5]), who["hip"] + V([0.75, 0.0, 0.7])], [0.2, 0.32, 0.25]), c * 0.95, STONE, 9)


def trojan8(w):
    """Somebody who thinks, with hair like a lion."""
    c, red = SNOW, rgb(170, 62, 46)
    y = steps(w, (0, 0, 0), 2.4, 2.4, 1.6, 4, red, 0.62)
    w.block((0, y + 0.45, -0.2), (1.1, 0.9, 1.0), c * 0.9, 0.05)
    who = figure(w, (0, y - 0.38, -0.1), 3.4, c, 0, None, c * 0.92, 0.125, 1.1, hip=(0, 0.42, -0.06), chest=(0, 0.63, 0.05), head=(-0.02, 0.8, 0.14), ll=(0.07, 0.42, 0), rl=(-0.07, 0.42, 0), lk=(0.1, 0.45, 0.22), rk=(-0.1, 0.47, 0.22), lf=(0.1, 0.15, 0.22), rf=(-0.1, 0.15, 0.16),
                 rh=(-0.03, 0.66, 0.22), re=(-0.1, 0.52, 0.2), lh=(0.06, 0.5, 0.26), le=(0.18, 0.52, 0.1))
    for i in range(few(w, 26, 10)):
        a, t = i * 2.4, i / 26
        d = unit(V([math.sin(a), 0.9 - 1.7 * t, min(math.cos(a), 0.25)]))
        w.tube([who["head"] + d * who["r"] * 0.8, who["head"] + d * who["r"] * 1.35, who["head"] + d * who["r"] * 1.5 - UP * 0.16], [0.13, 0.12, 0.02], c * 0.93, STONE, 5)
    beard(w, who, c * 0.95, 0.6)


def trojan9(w):
    y = steps(w, (0, 0, 0), 1.9, 2.9, 0.3, 1, SLATE)
    y = pedestal(w, (0, y, 0), 1.25, 2.3, 1.6, SLATE * 1.15, GOLD)
    horse(w, (0, y, 0), 1.95, rgb(142, 84, 46), rgb(84, 48, 28), 0, True)


def trojan10(w):
    """An arch for those who come home."""
    c, dark = rgb(186, 148, 108), rgb(88, 66, 64)
    for s in (-1, 1):
        w.block((1.55 * s, 0.3, 0), (1.7, 0.6, 2.0), c * 0.85, 0.02)
        w.block((1.6 * s, 2.2, 0), (1.25, 3.3, 1.35), c, 0.015)
        for z in (-1, 1):
            for x in (1.15, 2.05):
                base(w, (x * s, 0.58, 0.78 * z), 0.16, 0.3, SNOW)
                w.rod((x * s, 0.85, 0.78 * z), (x * s, 3.4, 0.78 * z), 0.15, dark, STONE, 10)
                capital(w, (x * s, 3.4, 0.78 * z), 0.15, 0.32, SNOW)
    n = 9
    for i in range(n):
        a = PI * (i + 0.5) / n
        w.put((math.cos(a) * 1.18, 2.75 + math.sin(a) * 1.0, 0), (0, 0, a))
        w.block((0, 0, 0), (0.5, 0.44, 1.45), c * (1.05 if i % 2 else 0.9), 0.02)
        w.put()
    for s in (-1, 1):
        w.block((1.05 * s, 3.65, 0), (0.9, 0.55, 1.3), c, 0.01)
    w.block((0, 4.05, 0), (4.6, 0.4, 1.9), c * 1.05, 0.015)
    w.block((0, 4.6, 0), (4.0, 0.8, 1.45), c, 0.015)
    w.block((0, 4.6, 0.74), (2.4, 0.5, 0.06), GOLD, 0.01, 0, METAL)
    w.block((0, 5.12, 0), (4.6, 0.28, 1.85), rgb(182, 72, 50), 0.02)
    leaves(w, [(-1.7, 5.4, 0.3), (-0.8, 5.4, 0), (0.4, 5.4, 0.2), (1.6, 5.4, 0.2), (2.2, 4.8, 0.7), (2.25, 4.1, 0.8)], 110, 0.45)
    tufts(w, ((2.4, 0.9), (-2.4, 0.8)))


def trojan11(w):
    """Water that jumps out of a flower."""
    n = 8
    for i in range(n):
        a = i * 2 * PI / n
        q = round_(a, (0, 0, 0), 1.95)
        w.turned(q, UP, [(0, 1.05), (0.55, 1.0), (0.62, 1.08), (0.72, 1.05), (0.72, 0.8), (0.72, 0.8), (0.3, 0.75), (0.3, 0.0)], SNOW, STONE, 16)
        w.ball(round_(a, (0, 0, 0), 2.98, 0.36), 0.17, RED, METAL, 8)
        w.ball(round_(a + PI / n, (0, 0, 0), 2.62, 0.68), 0.15, GOLD, METAL, 8)
    pool(w, (0, 0.6, 0), 2.45, rgb(80, 170, 230), 24)
    w.turned((0, 0.3, 0), UP, [(0, 0.5), (0.9, 0.3), (1.2, 0.45), (1.6, 1.15), (1.75, 1.2), (1.75, 1.05), (1.65, 1.0, WATER), (1.65, 0.2, WATER), (2.2, 0.16), (2.4, 0.3), (2.6, 0.55), (2.68, 0.55), (2.68, 0.45), (2.6, 0.4, WATER), (2.6, 0, WATER)], SNOW, STONE, 18)
    water = rgb(214, 238, 255)
    w.tube([(0, 2.8, 0), (0, 5.2, 0), (0, 6.6, 0)], [0.12, 0.09, 0.03], water, METAL, 7)
    for i in range(few(w, 11, 6)):
        a = i * 2 * PI / few(w, 11, 6)
        w.tube(*smooth([(0, 6.1 - 0.25 * (i % 2), 0), round_(a, (0, 0, 0), 0.45, 6.7 - 0.3 * (i % 2)), round_(a, (0, 0, 0), 0.95, 5.0), round_(a, (0, 0, 0), 1.15, 2.1)], [0.03, 0.05, 0.05, 0.03]), water, METAL, 5)
        w.tube(*smooth([round_(a + 0.3, (0, 0, 0), 1.17, 2.02), round_(a + 0.3, (0, 0, 0), 1.6, 1.8), round_(a + 0.3, (0, 0, 0), 1.85, 0.62)], [0.05, 0.05, 0.04]), water, METAL, 5)
    for i, colours in enumerate(([RED, WHITE], [VIOLET], [BLOSSOM], [PINK])):
        blooms(w, round_(PI / 8 + i * PI / 2, (0, 0, 0), 2.95), 0.4, 6, 0.65, colours, True, 0.02, 0.22)


def trojan12(w):
    """Somebody who carries the fire."""
    c = SNOW
    y = steps(w, (0, 0, 0), 2.1, 2.1, 0.35, 2, SLATE, 0.88)
    for x in (-0.55, 0.55):
        for z in (-0.55, 0.55):
            base(w, (x, y, z), 0.13, 0.2, SNOW)
            w.rod((x, y + 0.18, z), (x, y + 1.35, z), 0.13, SNOW, STONE, 10)
    w.block((0, y + 0.7, 0), (0.85, 1.4, 0.85), SLATE * 0.85, 0.02)
    w.block((0, y + 1.48, 0), (1.75, 0.26, 1.75), SLATE * 1.15, 0.02)
    y += 1.6
    who = figure(w, (0, y, 0), 3.0, c, 0, None, c * 0.88, 0.11, 0.9, le=(0.2, 0.95, 0.02), re=(-0.2, 0.95, 0.02), lh=(0.12, 1.13, 0.02), rh=(-0.12, 1.13, 0.02))
    w.turned((0, y, 0), UP, [(0, 0.55), (0.1, 0.52), (1.0, 0.36), (1.75, 0.3), (2.0, 0.24)], c * 0.96, STONE, 13)
    bowl(w, who["head"] + UP * 0.55, 0.8, 0.5, GOLD, ORANGE)
    w.fires.append(tuple(who["head"] + UP * 0.9))


SIGHTS = {
    "roman-1": roman1, "roman-2": roman2, "roman-3": roman3, "roman-4": roman4, "roman-5": roman5, "roman-6": roman6,
    "roman-7": roman7, "roman-8": roman8, "roman-9": roman9, "roman-10": roman10, "roman-11": roman11, "roman-12": roman12,
    "viking-1": viking1, "viking-2": viking2, "viking-3": viking3, "viking-4": viking4, "viking-5": viking5, "viking-6": viking6,
    "viking-7": viking7, "viking-8": viking8, "viking-9": viking9, "viking-10": viking10, "viking-11": viking11, "viking-12": viking12,
    "maya-1": maya1, "maya-2": maya2, "maya-3": maya3, "maya-4": maya4, "maya-5": maya5, "maya-6": maya6,
    "maya-7": maya7, "maya-8": maya8, "maya-9": maya9, "maya-10": maya10, "maya-11": maya11, "maya-12": maya12,
    "trojan-1": trojan1, "trojan-2": trojan2, "trojan-3": trojan3, "trojan-4": trojan4, "trojan-5": trojan5, "trojan-6": trojan6,
    "trojan-7": trojan7, "trojan-8": trojan8, "trojan-9": trojan9, "trojan-10": trojan10, "trojan-11": trojan11, "trojan-12": trojan12,
}
TURNED = {name: -PI / 4 for name in SIGHTS}

if __name__ == "__main__":
    write(SIGHTS, TURNED)
