# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes what stands about on the maps of Settlers IV: blender -b --factory-startup --python sights.py -- FOLDER [names…]
Each becomes `things/<name>.glb`, for three distances. A person is 2.5 high, and the front looks to +z."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from carve import *  # noqa: E402 F403

BRICK, ROOF, PLASTER = rgb(188, 122, 88), rgb(206, 58, 36), rgb(226, 212, 184)
BONE, STRAW, GRASS = rgb(236, 226, 200), rgb(236, 196, 86), rgb(104, 156, 56)
SLIME, SICK, MAROON = rgb(82, 122, 36), rgb(120, 70, 128), rgb(96, 34, 44)


def well(w):
    """Round, out of dark stones, with a roof that has lost some of its shingles."""
    n = 11
    for row in range(3):
        for i in range(n):
            a = (i + row * 0.5) * 2 * PI / n
            w.block(round_(a, (0, 0, 0), 1.35, 0.2 + row * 0.36), (0.8, 0.37, 0.5), DUSK * (1.15 - 0.1 * (i % 3)), 0.07, a)
    w.turned((0, 0, 0), UP, [(0.7, 1.15), (0.7, 0.0)], rgb(22, 40, 60), METAL, 14)
    for s in (-1, 1):
        w.beam((1.35 * s, 0, 0), (1.35 * s, 2.7, 0), 0.2, 0.2, OAK)
        w.beam((1.35 * s, 2.0, 0), (1.05 * s, 2.55, 0), 0.12, 0.12, DARK)
    w.rod((-1.45, 1.75, 0), (1.45, 1.75, 0), 0.1, PINE)
    w.rod((-0.3, 1.75, 0), (0.3, 1.75, 0), 0.17, rgb(208, 180, 122), CLOTH)
    w.beam((-1.7, 2.75, 0), (1.7, 2.75, 0), 0.16, 0.16, DARK)
    for s in (-1, 1):
        for i in range(8):
            if (i, s) in ((2, 1), (5, 1), (6, -1)):
                continue
            x, long = -1.56 + i * 0.445, 1.0 - 0.25 * (i % 3 == 1)
            w.beam((x, 2.85, 0.03 * s), (x, 2.85 - 0.72 * long, s * 1.3 * long), 0.4, 0.06, mix(OAK, DARK, 0.25 + 0.35 * (i % 2)), WOOD, (0, 1, s * 0.5))
    w.rod((1.45, 1.75, 0), (1.62, 1.75, 0), 0.05, IRON, METAL)
    w.rod((1.62, 1.75, 0), (1.62, 1.35, 0.1), 0.05, IRON, METAL)
    w.turned((1.2, 0, 1.55), UP, [(0, 0), (0, 0.2), (0, 0.2), (0.42, 0.27), (0.42, 0.27), (0.42, 0.23), (0.42, 0.23), (0.3, 0.0, WATER)], OAK, WOOD, 11)
    w.ring((1.2, 0.3, 1.55), UP, 0.265, 0.02, IRON, METAL, 11, 4)
    rubble(w, (0, 0, 0), 2.2, 7, 0.34, DUSK, 1.8)
    for i in range(6):
        grass(w, round_(i * 1.05 + 0.4, (0, 0, 0), 1.75), 7, 0.3, 0.7, GRASS)


def pond(w):
    pool(w, (0, 0.05, 0), 2.7, rgb(60, 150, 216), 22, 1.1)
    for i in range(17):
        a = i * 2 * PI / 17
        s = 0.55 + 0.25 * ((i * 5) % 4) / 3
        boulder(w, round_(a, (0, 0, 0), 2.75 * (1 + 0.1 * abs(math.sin(a)))), (s * 0.75, s * 0.6, s * 0.65), WHITE * 0.86, None, 0.2, i, 5)
    boulder(w, (-1.7, 0, -1.5), (1.2, 1.35, 1.0), GREY * 1.15, MOSS, 0.25, 40, 9)
    lilies(w, (0.5, 0.05, 0.3), 1.5, 6)
    for a in (0.8, 2.2, 5.2):
        grass(w, round_(a, (0, 0, 0), 2.7), 11, 0.3, 1.2, GRASS)


def darkpond(w):
    """Slime, a red stone in it and things that sprout."""
    pool(w, (0, 0.05, 0), 2.7, SLIME, 22, 1.1)
    for i in range(18):
        s = 0.5 + 0.3 * ((i * 5) % 4) / 3
        boulder(w, round_(i * 2 * PI / 18, (0, 0, 0), 2.8), (s * 0.8, s * 0.6, s * 0.7), rgb(70, 58, 66), None, 0.25, i, 5)
    boulder(w, (-1.2, 0, -1.1), (1.25, 1.5, 1.0), [MAROON, rgb(130, 40, 48)], None, 0.3, 40, 9)
    for i in range(few(w, 9, 3)):
        w.ball(round_(i * 2.4, (0.3, 0.05, 0.3), 0.5 + 0.17 * i), (0.14 + 0.05 * (i % 3), 0.1), rgb(150, 190, 60), METAL, 8, UP, True)
    for i in range(7):
        a = i * 0.9 + 0.3
        foot = round_(a, (0, 0, 0), 2.6)
        w.tube(smooth([foot, round_(a, (0, 0, 0), 2.7, 0.6), round_(a + 0.1, (0, 0, 0), 2.4, 1.1), round_(a + 0.2, (0, 0, 0), 2.1, 0.95)], [0.1, 0.08, 0.05, 0.02])[0], 0.06, SICK, CLOTH, 5)
        w.ball(round_(a + 0.2, (0, 0, 0), 2.08, 0.9), 0.12, rgb(196, 220, 60), METAL, 6)


def scarecrow(w):
    w.beam((0, -0.1, 0), (0, 2.3, 0), 0.14, 0.14, OAK)
    w.beam((-1.15, 1.85, 0), (1.15, 1.95, 0), 0.12, 0.12, OAK)
    coat, patch = rgb(122, 72, 44), rgb(64, 96, 150)
    for s in (-1, 1):
        line = [(0.12 * s, 1.98, 0), (0.5 * s, 1.92, 0.02), (1.0 * s, 1.88 + 0.03 * s, 0.0)]
        w.tube(line, [0.21, 0.19, 0.2], coat, CLOTH, 8)
        for i in range(few(w, 8, 3)):
            a = i * 0.8
            w.tube([(1.0 * s, 1.9, 0), (1.3 * s, 1.9 + 0.13 * math.cos(a), 0.13 * math.sin(a))], [0.03, 0.012], STRAW, CLOTH, 4)
    w.turned((0, 0.85, 0), UP, [(0, 0.46), (0.1, 0.42), (0.5, 0.3), (0.7, 0.27), (1.1, 0.27), (1.25, 0.1)], coat, CLOTH, 12)
    w.turned((0, 1.42, 0), UP, [(0, 0.3), (0.09, 0.3)], rgb(208, 180, 122), CLOTH, 12)
    w.sheet([[(x, y, 0.33 + 0.02 * (y < 1.1)) for x in (-0.16, 0.08)] for y in (1.3, 1.02)], patch, CLOTH, 0.02)
    for i in range(few(w, 14, 5)):
        a = i * 2.4
        w.tube([round_(a, (0, 0.9, 0), 0.36), round_(a, (0, 0.62, 0), 0.44)], [0.03, 0.012], STRAW, CLOTH, 4)
    # its head
    orange = rgb(244, 134, 30)
    for i in range(8):
        a = i * PI / 4
        w.ball(round_(a, (0, 2.5, 0), 0.15), (0.24, 0.3), orange * (0.92 + 0.08 * (i % 2)), METAL, 9)
    for s in (-1, 1):
        w.plate([(0.05 * s, 2.52, 0.4), (0.2 * s, 2.56, 0.37), (0.12 * s, 2.67, 0.38)], 0.03, rgb(40, 22, 16), CLOTH)
    w.tube([(-0.2, 2.42, 0.36), (-0.1, 2.35, 0.41), (0, 2.38, 0.42), (0.1, 2.34, 0.41), (0.2, 2.42, 0.36)], 0.028, rgb(40, 22, 16), CLOTH, 5)
    black = rgb(48, 46, 54)
    w.turned((0, 2.76, 0), (0.08, 1, -0.05), [(0, 0.62), (0.05, 0.6), (0.06, 0.34), (0.3, 0.27), (0.62, 0.17), (0.85, 0.03)], black, CLOTH, 13)
    w.turned((0, 2.8, 0), (0.08, 1, -0.05), [(0, 0.36), (0.09, 0.32)], RED, CLOTH, 13)


def peg(w):
    w.rod((0, -0.1, 0), (0.05, 0.75, 0.03), 0.09, PINE, WOOD, 8, 0.9)
    w.ring((0.04, 0.6, 0.02), UP, 0.1, 0.03, RED, CLOTH, 10, 5)
    w.tube([(0.1, 0.6, 0.05), (0.25, 0.45, 0.12), (0.3, 0.3, 0.1)], [0.03, 0.03, 0.01], RED, CLOTH, 4)


def hive(w):
    """Out of straw, on a small table."""
    for x in (-0.38, 0.38):
        for z in (-0.32, 0.32):
            w.beam((x * 1.15, 0, z * 1.15), (x, 0.62, z), 0.12, 0.12, OAK)
    w.block((0, 0.67, 0), (1.15, 0.12, 1.0), PINE, 0.02, 0, WOOD)
    for i in range(7):
        t = i / 7
        r = 0.46 * math.sqrt(max(1 - (t * 0.96) ** 2.3, 0.02))
        w.ring((0, 0.8 + 0.135 * i, 0), UP, r, 0.085, STRAW * (0.9 + 0.1 * (i % 2)), CLOTH, 16, 6)
    w.ball((0, 0.75, 0), (0.42, 0.95), STRAW * 0.8, CLOTH, 12, UP, True)
    w.ball((0, 0.9, 0.47), (0.12, 0.1), rgb(40, 26, 14), CLOTH, 8)
    for i in range(few(w, 7)):
        w.ball(round_(i * 0.9, (0, 0, 0), 0.7, 0.9 + 0.13 * (i * 3 % 7)), (0.03, 0.04), rgb(250, 190, 20) if i % 2 else rgb(60, 40, 20), METAL, 5)


def wheel_(w, at, radius, lean, colour=OAK):
    w.put(at, lean)
    w.wheel((0, 0, 0), radius, 0.16, colour, 8, None, DARK, 0.13)
    w.put()


def wagonwreck(w):
    """A cart that has lost a wheel and most of its boards."""
    for x in (-0.65, 0.65):
        w.beam((x, 0.95, -1.7), (x, 0.4, 1.8), 0.15, 0.2, OAK)
    w.beam((-0.95, 0.85, -0.9), (0.95, 0.85, -0.9), 0.16, 0.16, DARK)
    for i in range(6):
        if i not in (2, 4):
            z = -1.5 + i * 0.55
            y = 1.03 - (z + 1.7) * 0.157
            w.beam((-0.85, y, z), (0.85 - 0.5 * (i == 3), y + 0.05 * (i == 3), z + 0.06 * (i % 2)), 0.44, 0.07, mix(PINE, DARK, 0.3 + 0.1 * (i % 3)))
    for i, (z, high) in enumerate(((-1.5, 0.75), (-0.5, 0.75), (0.5, 0.5))):
        w.beam((-0.8, 0.9 - i * 0.12, z), (-0.92, 0.95 - i * 0.12 + high, z), 0.09, 0.09, DARK)
    w.beam((-0.88, 1.45, -1.6), (-0.86, 1.3, 0.6), 0.28, 0.06, PINE * 0.8, WOOD, (1, 0, 0))
    w.beam((-0.92, 1.75, -1.6), (-0.9, 1.6, -0.3), 0.2, 0.06, OAK, WOOD, (1, 0, 0))
    wheel_(w, (1.05, 0.95, -0.9), 0.95, (0, 0, -0.08))
    wheel_(w, (-1.5, 0.3, 1.2), 0.95, (0.0, 0.3, 1.25), PINE)
    w.beam((0.3, 0.5, 1.7), (0.8, 0.08, 3.1), 0.1, 0.1, OAK)
    w.beam((1.6, 0.06, 0.8), (2.4, 0.07, 1.6), 0.3, 0.06, PINE * 0.8)
    for s in ((-0.9, 2.2), (1.3, -1.9), (-1.7, -0.5)):
        grass(w, (s[0], 0, s[1]), 9, 0.4, 0.7, GRASS)


def mineset(dark):
    def build(w):
        c = DUSK * 0.85 if dark else SAND * 1.12
        for x, y, z, s in ((-0.55, 0.32, 0.1, 0.8), (0.4, 0.3, 0.25, 0.75), (-0.05, 0.86, 0.1, 0.7), (0.15, 0.28, -0.6, 0.7)):
            w.block((x, y, z), (s * 1.15, s * 0.8, s), c, 0.05, 0.3 * x + 0.1)
        rubble(w, (0, 0, 0), 1.7, 14, 0.34, c * 0.95, 0.9)
    return build


def spitter(w):
    """A root that looks up, with a mouth."""
    stem, head = rgb(150, 142, 134), rgb(236, 120, 36)
    line, r = smooth([(0, 0, 0), (0.12, 0.35, -0.08), (-0.02, 0.8, 0.0), (0, 1.15, 0.2)], [0.22, 0.13, 0.12, 0.16])
    w.tube(line, r, stem, WOOD, 8)
    for i in range(6):
        a = i * 1.05
        w.tube(smooth([(0, 0.18, 0), round_(a, (0, 0.14, 0), 0.4), round_(a + 0.2, (0, 0, 0), 0.85)], [0.12, 0.08, 0.02])[0], 0.07, stem * 0.85, WOOD, 5)
    way = unit(V([0, 0.75, 0.65]))
    w.turned((0, 1.05, 0.12), way, [(0, 0.1), (0.05, 0.42), (0.2, 0.52), (0.42, 0.4), (0.52, 0.24), (0.52, 0.24), (0.52, 0.17), (0.3, 0.12, MAROON), (0.25, 0.0, MAROON)], head, METAL, 14)
    a = unit(np.cross(way, UP))
    b = np.cross(way, a)
    for i in range(few(w, 9, 4)):
        t = i * 2 * PI / 9
        out = a * math.cos(t) + b * math.sin(t)
        w.ball(V([0, 1.05, 0.12]) + way * 0.3 + out * 0.46, 0.075, rgb(255, 214, 120), METAL, 6)


def darksnowman(w):
    ice = rgb(96, 104, 128)
    for y, r in ((0.55, 0.78), (1.55, 0.58), (2.35, 0.42)):
        w.ball((0, y, 0), (r, r * 0.95), ice * (1 + 0.1 * y), STONE, 15)
    for s in (-1, 1):
        w.ball((0.15 * s, 2.45, 0.36), 0.075, rgb(255, 90, 30), METAL, 7)
        line = smooth([(0.45 * s, 1.75, 0), (0.95 * s, 1.95, 0.1), (1.3 * s, 2.4, 0.15)], [0.06, 0.045, 0.02])
        w.tube(*line, DARK, WOOD, 5)
        for k in (-1, 0, 1):
            w.tube([(1.15 * s, 2.2, 0.13), (1.35 * s + 0.12 * k, 2.6 - 0.05 * abs(k), 0.2 + 0.1 * k)], [0.03, 0.01], DARK, WOOD, 4)
        w.tube([(0.12 * s, 2.7, 0), (0.25 * s, 3.05, -0.05), (0.2 * s, 3.3, 0.02)], [0.05, 0.035, 0.01], DARK, WOOD, 5)
    w.turned((0, 2.33, 0.38), (0.1, -0.1, 1), [(0, 0.09), (0.45, 0.0)], MAROON, METAL, 7)
    w.tube([(-0.2, 2.16, 0.36), (0, 2.12, 0.4), (0.2, 2.2, 0.36)], 0.03, rgb(24, 20, 26), CLOTH, 5)
    for y in (1.35, 1.65, 1.9):
        w.ball((0, y, 0.55 if y < 1.8 else 0.46), 0.065, rgb(24, 20, 26), METAL, 6)
    w.rod((1.25, 0, 0.35), (1.35, 3.1, 0.25), 0.055, DARK)


def morbus(w):
    """A dark cube with signs that glow."""
    dark = rgb(60, 50, 70)
    w.block((0, 0.1, 0), (2.0, 0.24, 2.0), dark * 0.8, 0.03)
    w.block((0, 0.85, 0), (1.4, 1.35, 1.4), dark, 0.02)
    w.block((0, 1.6, 0), (1.6, 0.2, 1.6), dark * 1.3, 0.02)
    for x, z in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        side = V([z, 0, x])
        at = V([x, 0, z]) * 0.72 + UP * 0.85
        w.tube([at + side * a + UP * b for a, b in ((-0.35, 0.35), (0.3, 0.25), (-0.1, 0), (0.3, -0.3), (-0.3, -0.4))], 0.04, rgb(196, 70, 240), METAL, 5)
    for x in (-0.6, 0.6):
        for z in (-0.6, 0.6):
            w.turned((x, 1.68, z), UP, [(0, 0.14), (0.4, 0.0)], MAROON, METAL, 5)


def celticcross(w):
    for i in range(15):
        a = i / 15 * 2 * PI
        boulder(w, (2.0 * math.cos(a), 0, 1.75 * math.sin(a)), (w.dice.uniform(0.36, 0.5), w.dice.uniform(0.28, 0.42), w.dice.uniform(0.3, 0.42)), mix(SAND, GREY, w.dice.uniform(0.1, 0.8)), None, 0.2, i, 5)
    for i in range(few(w, 16, 6)):
        a, far = i * 2.4, 1.55 * math.sqrt((i + 0.5) / 16)
        grass(w, (far * math.cos(a), 0, 0.85 * far * math.sin(a)), 12, 0.32, 0.5, GRASS)
    w.block((0, 0.25, 0), (1.7, 0.5, 1.1), GREY, 0.05)
    w.block((0, 0.62, 0), (1.2, 0.34, 0.8), GREY, 0.05)
    c = GREY * 1.08
    w.beam((0, 0.7, 0), (0, 4.6, 0), 0.62, 0.36, c, STONE, (0, 0, 1), 0.85)
    w.beam((-1.15, 3.4, 0), (1.15, 3.4, 0), 0.36, 0.5, c, STONE)
    w.ring((0, 3.4, 0), (0, 0, 1), 0.84, 0.15, c * 0.95, STONE, 22, 7)
    for z in (-1, 1):
        w.ball((0, 3.4, 0.19 * z), (0.24, 0.12), c * 1.1, STONE, 9, (0, 0, z), True)
        for i in range(5):
            w.ring((0, 1.2 + 0.36 * i, 0.19 * z), (0, 0, 1), 0.15, 0.035, c * 0.75, STONE, 9, 4)
    leaves(w, [(0.4, 0.8, 0.3), (0.35, 1.4, 0.2), (-0.4, 0.5, 0.4), (0.25, 2.1, 0.2), (0.5, 2.9, 0.1), (0.85, 3.7, 0.0)], 75, 0.42, (IVY, LEAF), 0.3)
    grass(w, (0.9, 0, 0.6), 10, 0.5, 0.7, GRASS)
    grass(w, (-0.9, 0, 0.5), 10, 0.5, 0.7, GRASS)


def gravemound(w):
    boulder(w, (0, 0, 0), (0.95, 0.5, 1.5), EARTH, GRASS, 0.12, 3, 8)
    w.beam((0.05, 0.1, -1.25), (0.0, 2.3, -1.4), 0.2, 0.16, OAK)
    w.beam((-0.62, 1.6, -1.35), (0.64, 1.7, -1.35), 0.18, 0.15, OAK)
    blooms(w, (0, 0.35, 0.3), 0.75, 15, 0.42, [RED, WHITE, rgb(250, 206, 50), PINK])
    for i in range(9):
        a = i * 0.7
        w.block((1.05 * math.sin(a), 0.1, 1.6 * math.cos(a)), (0.4, 0.26, 0.34), GREY, 0.1, a)


def bone(w, a, b, thick):
    a, b = V(a, float), V(b, float)
    way = unit(b - a)
    w.rod(a, b, thick, BONE, STONE, 6)
    side = unit(np.cross(way, [0.2, 0.3, 1.0]))
    for end in (a, b):
        for s in (-1, 1):
            w.ball(end + side * s * thick, thick * 1.25, BONE, STONE, 6)


def skull(w, at, size, look=(0, 0, 1)):
    at, look = V(at, float), unit(look)
    side = unit(np.cross(UP, look))
    w.ball(at, (size, size * 1.02), BONE, STONE, 12)
    w.ball(at + look * size * 0.42 - UP * size * 0.7, (size * 0.6, size * 0.5), BONE * 0.95, STONE, 9)
    for s in (-1, 1):
        w.ball(at + look * size * 0.78 + side * s * size * 0.4 - UP * size * 0.05, size * 0.27, rgb(40, 28, 24), STONE, 7)
    w.ball(at + look * size * 0.97 - UP * size * 0.42, size * 0.12, rgb(40, 28, 24), STONE, 5)


def gravebones(w):
    """Somebody who has leaned at their cross for long."""
    w.beam((0, 0, -0.5), (0.1, 2.7, -0.6), 0.24, 0.2, DARK)
    w.beam((-0.75, 1.95, -0.55), (0.85, 2.1, -0.55), 0.2, 0.18, DARK)
    skull(w, (0.05, 1.62, -0.12), 0.27, (0.25, -0.35, 1))
    w.tube(smooth([(0, 0.25, 0.05), (0, 0.7, -0.15), (0.03, 1.35, -0.25)], [0.07] * 3)[0], 0.07, BONE, STONE, 6)
    for i in range(4):
        y, r = 0.72 + 0.16 * i, 0.3 + 0.04 * i - 0.03 * i * i / 3
        w.tube([(r * math.sin(a), y - 0.04 * math.cos(a), -0.15 + r * 0.75 * math.cos(a)) for a in np.linspace(-2.7, 2.7, 9)], 0.035, BONE, STONE, 5)
    w.ball((0, 0.24, 0.05), (0.3, 0.14), BONE, STONE, 9)
    for s in (-1, 1):
        bone(w, (0.3 * s, 1.3, -0.2), (0.55 * s, 0.75, 0.1), 0.045)
        bone(w, (0.55 * s, 0.75, 0.1), (0.4 * s, 0.25, 0.55), 0.038)
        bone(w, (0.17 * s, 0.25, 0.1), (0.35 * s, 0.75 - 0.4 * (s > 0), 0.75), 0.055)
        bone(w, (0.35 * s, 0.75 - 0.4 * (s > 0), 0.75), (0.3 * s, 0.06, 1.15 + 0.35 * (s > 0)), 0.045)
    leaves(w, [(0.6, 0.3, -0.5), (-0.6, 0.3, -0.4), (0.1, 1.9, -0.6)], 36, 0.45)
    grass(w, (-0.7, 0, 0.3), 12, 0.6, 0.8, GRASS)
    grass(w, (0.8, 0, -0.2), 12, 0.6, 0.8, GRASS)


def runestone(w):
    """A red slab that ends in a point, with a sign cut into it."""
    red, sign = rgb(150, 44, 34), rgb(238, 200, 168)
    rows = [(0, 1.0), (0.25, 0.98), (0.35, 0.86), (2.3, 0.62), (3.3, 0.36), (3.95, 0.02)]
    corner = [(-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1)]
    for (a, wide), (b, less) in zip(rows, rows[1:]):
        w.sheet([[V([0.68 * out * x, y, 0.4 * out * z]) for x, z in corner] for y, out in ((a, wide), (b, less))], red * (0.75 if a < 0.3 else 1.0), STONE, 0.0)
    face = lambda x, y: (x, y, 0.4 * np.interp(y, [0.35, 2.3, 3.3], [0.86, 0.62, 0.36]) + 0.02)  # noqa: E731
    w.tube([face(-0.14, 0.75), face(-0.14, 1.6), face(-0.14, 2.45)], 0.05, sign, STONE, 5)
    w.tube([face(-0.14, 2.45), face(0.2, 2.25), face(0.22, 1.85), face(-0.14, 1.6)], 0.05, sign, STONE, 5)
    w.tube([face(-0.14, 1.6), face(0.12, 1.2), face(0.3, 0.85)], 0.05, sign, STONE, 5)
    rubble(w, (0, 0, 0), 0.9, 5, 0.16, red, 0.7)


def evilmushroom(low, high, spots):
    """As tall as a small tree: a broad head from which slime hangs, on a crooked stem with roots."""
    def build(w):
        bark = mix(low, rgb(70, 34, 34), 0.5)
        w.tube(*smooth([(0, -0.1, 0), (0.12, 0.8, 0), (-0.1, 1.7, 0.05), (0, 2.7, 0)], [0.55, 0.36, 0.33, 0.5]), bark, STONE, w.many(12, 6))
        for i in range(7):
            a = i * 0.9 + 0.2
            c, s = math.cos(a), math.sin(a)
            far = w.dice.uniform(1.1, 1.75)
            w.tube(*smooth([(0.1 * c, 0.75, 0.1 * s), (0.5 * c, 0.32, 0.5 * s), (far * 0.75 * c, 0.22, far * 0.75 * s), (far * c, -0.06, far * s)], [0.2, 0.21, 0.13, 0.05]), bark * w.dice.uniform(0.85, 1.15), STONE, 7)
        boulder(w, (0, 2.35, 0), (1.95, 2.35, 1.95), V([low, high]), None, 0.13, 3, 30)
        # (from below it is closed)
        w.turned((0, 2.3, 0), UP, [(0.0, 0.0), (0.02, 1.3), (0.55, 1.9)], low * 0.7, STONE, w.many(20, 8))
        for i in range(few(w, 26, 7)):
            a, long = i * 2.4, w.dice.uniform(0.25, 0.85)
            out = w.dice.uniform(1.45, 1.85)
            top = V([out * math.cos(a), 2.85, out * math.sin(a)])
            w.rod(top, top - UP * (long + 0.25), 0.075, low * 0.8, STONE, 5, 0.15)
        # Scales all over it, none in the colour of the next one
        for i in range(few(w, 190, 60)):
            up = 1.0 - (i + 0.5) / few(w, 190, 60) * 1.25
            out = math.sqrt(1 - up * up)
            way = V([math.cos(i * 2.4) * out, up, math.sin(i * 2.4) * out])
            tint = mix(low, high, (i * 0.7549 + w.dice.uniform(0, 0.3)) % 1) * w.dice.uniform(0.6, 1.3)
            lean = way * 0.9 + V([w.dice.uniform(-0.35, 0.35), 0.35, w.dice.uniform(-0.35, 0.35)])
            w.ball(V([0, 3.0, 0]) + way * V([1.93, 2.46, 1.93]), (w.dice.uniform(0.3, 0.42), 0.16), tint, STONE, 6, lean, True)
        for i in range(few(w, 12, 5)):
            a, up = i * 2.4, 0.15 + 0.8 * ((i * 0.7549) % 1)
            way = V([math.cos(a) * math.sqrt(1 - up * up), up, math.sin(a) * math.sqrt(1 - up * up)])
            size = w.dice.uniform(0.17, 0.34)
            w.ball(V([0, 3.05, 0]) + way * V([1.93, 2.32, 1.93]), (size, size * 0.6), spots * w.dice.uniform(0.85, 1.1), STONE, 9, way, True)
    return build


def carcass(w):
    """What is left of a large animal with a horn."""
    ridge = smooth([(-1.15, 0.75, 0.55), (-0.6, 1.0, 0.25), (0.2, 1.35, 0), (1.2, 1.3, -0.1), (2.0, 0.9, 0.1), (2.5, 0.3, 0.45)], [0.1] * 6, 4)[0]
    w.tube(ridge, 0.075, BONE, STONE, 7)
    for i in range(2, len(ridge) - 1, 2):
        w.ball(ridge[i], (0.13, 0.12), BONE, STONE, 7)
        if 5 < i < len(ridge) - 3:
            size = 1.0 - 0.35 * abs(i - 11) / 9
            for s in (-1, 1):
                w.tube([ridge[i] + V([0.1 * abs(a), -0.62 * size * (1 - math.cos(a)), s * 0.75 * size * math.sin(a)]) for a in np.linspace(0, 2.3, 8)], 0.05, BONE, STONE, 5)
    head = V([-1.6, 0.42, 0.85])
    w.turned(head + V([0.35, 0.28, -0.25]), unit((-0.8, -0.75, 0.55)), [(0, 0.0), (0.05, 0.27), (0.4, 0.31), (0.8, 0.19), (1.15, 0.13), (1.22, 0.0)], BONE, STONE, 12)
    for s in (-1, 1):
        w.ball(head + V([0.12, 0.2, -0.1]) + s * V([0.17, 0.03, 0.22]), 0.09, rgb(40, 28, 24), STONE, 7)
    foot, way = head + V([0.25, 0.5, -0.2]), unit((-0.75, 0.6, -0.2))
    for i in range(6):
        w.rod(foot + way * 0.2 * i, foot + way * 0.2 * (i + 1), 0.095 - 0.014 * i, [BONE, rgb(52, 44, 40)][i % 2], STONE, 7, (0.081 - 0.014 * i) / (0.095 - 0.014 * i))
    for a, b, c in (((-0.5, 0.75, 0.5), (-0.7, 0.55, 1.3), (-0.3, 0.05, 1.7)), ((-0.3, 0.75, -0.3), (0.0, 0.55, -1.0), (0.5, 0.05, -1.1))):
        bone(w, a, b, 0.06)
        bone(w, b, c, 0.05)


def moai(leaning):
    def build(w):
        c = rgb(146, 136, 124)
        if leaning:
            w.put((0, -0.35, 0.3), (-0.32, 0, 0.2))
        # a long face on a body that sits in the ground
        n = w.many(18, 8)
        rows = [(0.0, 1.35, 1.0, 0), (1.5, 1.3, 1.0, 0), (2.0, 0.95, 0.85, 0), (2.2, 0.9, 0.85, 0.05), (2.5, 1.05, 1.0, 0.18), (3.4, 1.12, 1.0, 0.12), (4.3, 1.05, 0.95, 0.05), (4.7, 1.05, 1.02, 0.12), (5.6, 0.98, 0.95, -0.05), (6.1, 0.82, 0.8, -0.1), (6.3, 0.4, 0.4, -0.1)]
        a = np.linspace(0, 2 * PI, n + 1)
        round__ = lambda x: np.sign(x) * np.abs(x) ** 0.7  # noqa: E731
        places = V([[round__(np.sin(x)) * wide, y, round__(np.cos(x)) * deep + z] for y, wide, deep, z in rows for x in a])
        k = len(rows)
        grid = places.reshape(k, n + 1, 3)
        normals = np.cross(np.gradient(grid, axis=1), np.gradient(grid, axis=0)).reshape(-1, 3)
        middle = places * V([1, 0, 1])
        normals *= np.where(np.einsum("ij,ij->i", normals, middle) < 0, -1, 1)[:, None]
        i = (np.arange(k - 1)[:, None] * (n + 1) + np.arange(n)).reshape(-1)
        triangles = np.concatenate([np.stack([i, i + n + 1, i + 1], 1), np.stack([i + 1, i + n + 1, i + n + 2], 1)])
        tint = mix(c * (0.85 + 0.3 * noise(places * 1.3, 2))[:, None], MOSS, np.clip((noise(places * 0.9 + 4, 5) - 0.6) * 4, 0, 0.7)[:, None])
        w.add(places, normals, np.stack([np.tile(a, k), places[:, 1]], 1), tint, STONE, triangles)
        w.ball((0, 6.25, -0.1), (0.62, 0.14), c, STONE, 10)
        w.beam((0, 5.0, 1.05), (0, 3.62, 1.28), 0.36, 0.42, c * 1.08, STONE, (0, 0, 1), 1.35)
        w.beam((-0.98, 4.98, 0.98), (0.98, 4.98, 0.98), 0.45, 0.3, c, STONE)
        w.beam((-0.52, 3.18, 1.2), (0.52, 3.18, 1.2), 0.24, 0.16, c * 1.05, STONE)
        w.beam((-0.5, 2.98, 1.18), (0.5, 2.98, 1.18), 0.24, 0.14, c * 0.95, STONE)
        for s in (-1, 1):
            w.ball((0.5 * s, 4.58, 0.95), (0.24, 0.16), c * 0.4, STONE, 8)
            w.beam((1.1 * s, 5.0, 0.0), (1.18 * s, 3.2, 0.05), 0.22, 0.42, c, STONE, (0, 0, 1))
            w.tube(smooth([(1.25 * s, 1.8, 0.2), (1.38 * s, 1.0, 0.5), (0.9 * s, 0.45, 1.0), (0.3 * s, 0.4, 1.12)], [0.24, 0.22, 0.19, 0.13])[0], 0.2, c, STONE, 7)
        w.put()
        rubble(w, (0, 0, 0), 2.3, 9, 0.5, c, 1.5)
        for a_ in (0.6, 2.4, 4.0, 5.4):
            grass(w, round_(a_, (0, 0, 0), 1.6), 9, 0.5, 0.8, GRASS)
    return build


def planks(w, a, b, out, colour):
    """A thick beam with boards on it, as the horse is made of."""
    w.beam(a, b, out, out, colour * w.dice.uniform(0.9, 1.1))


def wooden(w, whole, frame=False):
    """The large horse on its cart. `whole`: how much of it is there."""
    pine, oak = (PINE * 0.95, OAK) if whole > 0.9 else (rgb(120, 96, 76), rgb(84, 64, 50))
    wide = 1.5
    for x in (-wide, wide):
        w.beam((x, 0.95, -3.6), (x, 0.95, 3.6), 0.34, 0.36, oak)
    for i in range(12):
        if whole > 0.9 or i % 4 != 1:
            z = -3.35 + i * 0.61
            w.beam((-1.75, 1.18, z), (1.75, 1.18, z), 0.58, 0.12, pine * w.dice.uniform(0.85, 1.05))
    wheels = [(-1, -2.4), (1, -2.4), (-1, 2.4), (1, 2.4)]
    for i, (s, z) in enumerate(wheels):
        if whole < 0.9 and i == 3:
            wheel_(w, (2.6, 0.25, 2.9), 0.85, (0.1, 0.2, 1.35), oak)
            continue
        wheel_(w, (s * 1.95, 0.85, z), 0.85, (0, 0, 0), oak)
    for z in (-2.4, 2.4):
        w.rod((-2.1, 0.85, z), (2.1, 0.85, z), 0.13, DARK)
    # legs
    for i, (x, z) in enumerate(((-0.8, 1.7), (0.8, 1.7), (-0.8, -1.9), (0.8, -1.9))):
        if whole < 0.9 and i == 1:
            w.beam((0.9, 1.2, 1.7), (0.95, 2.2, 1.6), 0.5, 0.5, pine, thin=0.7)
            continue
        w.beam((x, 1.2, z), (x, 2.9, z + 0.12), 0.46, 0.5, pine)
        w.beam((x, 2.7, z + 0.1), (x * 0.95, 4.3, z), 0.66, 0.8, pine)
        w.block((x, 1.4, z + 0.06), (0.68, 0.42, 0.8), oak, 0.02, 0, WOOD)
    # its body: boards round about
    n = 14
    for i in range(n):
        if (whole < 0.9 and i in (1, 2, 3, 6, 9)) or (frame and i in (0, 1, 2, 12, 13, 7)):
            continue
        a = (i + 0.5) * 2 * PI / n
        ends = 1.0 if whole > 0.9 else w.dice.uniform(0.55, 1.0)
        mid = V([1.32 * math.sin(a), 4.7 + 1.3 * math.cos(a), 0])
        out = V([math.sin(a), math.cos(a), 0])
        for z0, z1, r0, r1 in ((-2.75, -1.6, 0.72, 1.0), (-1.6, 1.4, 1.0, 1.0), (1.4, 2.5, 1.0, 0.74)):
            if z1 > 2.4 and ends < 0.8:
                continue
            c = V([0, 4.7, 0])
            w.beam(c + (mid - c) * r0 + V([0, 0, z0]), c + (mid - c) * r1 + V([0, 0, z1]), 0.62, 0.12, pine * w.dice.uniform(0.84, 1.08), WOOD, out)
    for z in (-1.6, 0, 1.4):
        w.ring((0, 4.7, z), (0, 0, 1), 1.36 if not frame else 1.28, 0.09, oak, WOOD, 18, 5)
    for z, s in ((-2.76, 0.94), (2.5, 0.96)):
        w.turned((0, 4.7, z), (0, 0, 1 if z > 0 else -1), [(-0.05, s), (0.05, s * 0.9), (0.1, 0)], pine * 0.9, WOOD, 12)
    # neck and head
    if whole > 0.9:
        for x in (-0.42, 0, 0.42):
            w.beam((x, 4.9, 1.8), (x * 0.72, 7.3, 3.35), 0.44, 1.45 - 0.25 * abs(x), pine * w.dice.uniform(0.88, 1.06), WOOD, (0, 1, -0.6), 0.72)
        w.beam((0, 7.35, 2.95), (0, 6.65, 4.75), 0.85, 0.95, pine, WOOD, UP, 0.7)
        w.beam((0, 6.75, 4.6), (0, 6.55, 4.95), 0.66, 0.68, oak)
        for s in (-1, 1):
            w.beam((0.28 * s, 7.6, 2.9), (0.34 * s, 8.35, 2.85), 0.24, 0.3, oak, thin=0.2)
            w.ball((0.42 * s, 7.4, 3.5), (0.13, 0.13), rgb(30, 22, 16), METAL, 7)
        for i in range(8):
            t = i / 7
            at = mix(V([0, 5.9, 1.45]), V([0, 7.95, 2.65]), t)
            w.beam(at, at + V([0, 0.42, -0.32]), 0.3, 0.3, oak, thin=0.5)
    else:
        w.beam((0, 5.0, 1.9), (0.1, 6.1, 2.6), 0.9, 1.2, pine, WOOD, (0, 1, -0.6), 0.7)
        w.beam((-1.7, 0.6, 4.4), (-1.0, 0.35, 5.6), 0.8, 0.85, pine, WOOD, UP, 0.7)
    w.tube(smooth([(0, 5.3, -2.7), (0, 5.2, -3.5), (0, 3.9, -3.8), (0.1, 2.9, -3.6)], [0.2, 0.26, 0.24, 0.05])[0], 0.2, oak, CLOTH, 7)
    if whole > 0.9:   # a ladder up to the hatch
        for x in (-0.3, 0.3):
            w.beam((1.6 + 0.9, 1.0, x + 0.2), (1.35, 4.8, x + 0.2), 0.1, 0.1, OAK)
        for i in range(7):
            t = (i + 0.5) / 7
            at = mix(V([2.5, 1.0, 0.2]), V([1.35, 4.8, 0.2]), t)
            w.rod(at - V([0, 0, 0.32]), at + V([0, 0, 0.32]), 0.04, PINE)


def trojanhorse(w):
    wooden(w, 1.0)


def horsewreck(w):
    wooden(w, 0.5)
    leaves(w, [(-1.3, 1.4, 1.0), (1.2, 1.3, -1.5), (0.9, 3.0, -1.8), (-1.0, 4.0, -1.0), (0.4, 5.6, 0.5), (-0.8, 3.0, 1.8)], 120, 0.8, (IVY, LEAF), 0.45)
    for a in (0.5, 1.8, 3.2, 4.4, 5.6):
        grass(w, round_(a, (0, 0, 0), 2.6), 12, 0.7, 1.1, GRASS)


def horseframe(w):
    """While it is built: scaffolds around it and a crane."""
    wooden(w, 1.0, True)
    for x in (-3.0, 3.0):
        for z in (-3.2, 0, 3.2):
            w.beam((x, 0, z), (x, 6.6, z), 0.18, 0.18, OAK)
        for y in (2.3, 4.6):
            w.beam((x, y, -3.5), (x, y, 3.5), 0.14, 0.14, OAK)
            for i in range(2):
                w.beam((x + 0.3 * (1 if x < 0 else -1) * (i + 0.4), y + 0.14, -3.5), (x + 0.3 * (1 if x < 0 else -1) * (i + 0.4), y + 0.14, 3.4), 0.32, 0.07, PINE * w.dice.uniform(0.85, 1.05))
        w.beam((x, 0.3, -3.2), (x, 4.5, 0), 0.12, 0.12, OAK)
        w.beam((x, 0.3, 3.2), (x, 4.5, 0), 0.12, 0.12, OAK)
    for z in (-3.2, 3.2):
        w.beam((-3.0, 6.4, z), (3.0, 6.4, z), 0.14, 0.14, OAK)
    w.beam((3.0, 6.2, -3.2), (3.0, 9.2, -3.2), 0.24, 0.24, OAK)
    w.beam((3.4, 8.4, -3.6), (0.2, 9.9, -0.6), 0.2, 0.2, OAK)
    w.rod((0.2, 9.85, -0.6), (0.2, 7.0, -0.6), 0.035, rgb(208, 180, 122), CLOTH, 5)
    w.beam((-0.6, 6.9, -0.6), (1.0, 6.9, -0.6), 0.3, 0.2, PINE)
    for i in range(4):
        w.beam((-3.9 + 0.25 * i, 0.15 + 0.2 * (i % 2), -1.5), (-3.9 + 0.25 * i, 0.15 + 0.2 * (i % 2), 1.6), 0.26, 0.2, PINE * w.dice.uniform(0.85, 1.05))


def tangle(w):
    """Roots with thorns, low over the ground."""
    c = rgb(92, 62, 70)
    for i in range(11):
        a = i * 2.4
        p = [round_(a, (0, 0, 0), 0.3 * (i % 3), -0.1)]
        for k in range(1, 6):
            p.append(round_(a + 0.45 * math.sin(k * 1.3 + i), (0, 0, 0), 0.15 + k * 0.47, max(0.55 * abs(math.sin(k * 1.25 + i * 0.7)), 0.05) * (1 - k / 7)))
        line, r = smooth(p, [0.17, 0.16, 0.14, 0.11, 0.08, 0.02], 2)
        w.tube(line, r, c * w.dice.uniform(0.8, 1.25), WOOD, 6)
        for k in range(0, len(line) - 1, 1 if w.fine > 0.6 else 3):
            way = unit(V([w.dice.uniform(-1, 1), 0.9, w.dice.uniform(-1, 1)]))
            w.turned(line[k], way, [(0, 0.05), (0.27, 0.0)], rgb(170, 120, 110), WOOD, 4)


def stonegate(w):
    """A ring of stones, and light turns in it."""
    n = 15
    for i in range(n):
        a = (i + 0.5) * 2 * PI / n - PI / 2
        at = V([2.9 * math.cos(a), 3.4 + 3.2 * math.sin(a), 0])
        w.put(at, (0, 0, a))
        w.block((0, 0, 0), (1.0, 1.42, 1.1), GREY * (0.95 + 0.1 * (i % 2)), 0.05)
        w.put()
        if i % 3 == 1:
            w.ball(at + V([0, 0, 0.56]), (0.17, 0.12), rgb(190, 255, 80), METAL, 8, (0, 0, 1))
    w.block((-1.9, 0.35, 0), (1.9, 0.7, 1.9), DUSK, 0.05)
    w.block((1.9, 0.35, 0), (1.9, 0.7, 1.9), DUSK, 0.05)
    w.block((0, 0.12, 0.9), (3.2, 0.24, 1.8), DUSK, 0.03)
    k, m = w.many(9, 4), w.many(26, 10)
    places, tint = [], []
    for i in range(k + 1):
        r = i / k
        for j in range(m + 1):
            a = j * 2 * PI / m
            places.append([2.5 * r * math.cos(a), 3.4 + 2.8 * r * math.sin(a), -0.35 * (1 - r) ** 1.5])
            swirl = 0.5 + 0.5 * math.sin(3 * a + 7.5 * r)
            tint.append(mix(rgb(50, 130, 30), rgb(238, 255, 90), swirl ** 1.4) * (1.35 - 0.5 * r))
    i = (np.arange(k)[:, None] * (m + 1) + np.arange(m)).reshape(-1)
    triangles = np.concatenate([np.stack([i, i + m + 1, i + 1], 1), np.stack([i + 1, i + m + 1, i + m + 2], 1)])
    for z in (-1, 1):
        w.add(V(places) + V([0, 0, 0.03 * z]), [(0, 0, z)] * len(places), V(places)[:, :2], V(tint), METAL, triangles)
    rubble(w, (0, 0, 0.4), 3.6, 10, 0.45, DUSK, 2.4)


# (stone that has stood in the sun for long)
OLD = rgb(206, 180, 140)


def pillar(w, at, high, colour=OLD, broken=0.0, moss=None, wide=0.5):
    base(w, at, wide, 0.7, colour)
    top = shaft(w, V(at, float) + UP * 0.68, UP, high - (0.7 if broken else 1.45), wide * 0.96, wide * 0.8, colour, 11, broken, moss)
    if not broken:
        capital(w, top, wide * 0.82, 0.78, colour)


def column(w):
    pillar(w, (0, 0, 0), 5.8)
    grass(w, (0.6, 0, 0.5), 9, 0.4, 0.6, GRASS)


def brokencolumn(w):
    pillar(w, (0, 0, 0), 2.6, broken=0.9)
    rubble(w, (0.2, 0, 0.3), 1.4, 7, 0.4, OLD, 0.8)
    grass(w, (-0.6, 0, 0.5), 9, 0.4, 0.6, GRASS)


def fallencolumn(w):
    """In a row of pieces, as it fell."""
    z = -2.7
    for i, long in enumerate((1.5, 1.3, 1.35, 1.0)):
        shaft(w, (0.12 * math.sin(i * 2.1), 0.42, z), (0.06 * math.cos(i * 1.7), 0, 1), long, 0.47, 0.45, OLD * (0.96 + 0.04 * (i % 2)), 11, 0.18)
        z += long + 0.14
    w.put((0.1, 0.5, z + 0.1), (PI / 2 + 0.1, 0.15, 0))
    capital(w, (0, 0, 0), 0.42, 0.75, OLD)
    w.put()
    w.block((0, 0.2, -3.2), (1.25, 0.4, 1.2), OLD, 0.04, 0.2)
    rubble(w, (0, 0, 0), 1.6, 9, 0.34, OLD, 0.7)
    for s in ((0.7, -1), (-0.7, 1.2), (0.6, 2.2)):
        grass(w, (s[0], 0, s[1]), 9, 0.4, 0.6, GRASS)


def columnrubble(w):
    pillar(w, (-0.7, 0, -0.4), 1.6, broken=0.6)
    shaft(w, (0.4, 0.4, 0.9), (1, 0.05, -0.35), 1.2, 0.45, 0.43, OLD, 11, 0.4)
    rubble(w, (0.2, 0, 0.2), 1.9, 16, 0.42, OLD, 0.4)
    boulder(w, (1.1, 0, -0.7), (0.75, 0.75, 0.7), IVY, None, 0.3, 3, 6)
    leaves(w, [(1.1, 0.5, -0.7), (0.9, 0.8, -0.6)], 60, 0.55, (IVY, LEAF), 0.34)


def lintel(w, a, b, y, colour, broken=0.0):
    a, b = V([a[0], y, a[1]]), V([b[0], y, b[1]])
    way = unit(b - a)
    b = b - way * broken
    w.beam(a - way * 0.55, b + way * 0.55 * (broken == 0), 0.95, 0.5, colour, STONE, UP)
    w.beam(a - way * 0.7 + UP * 0.38, b + way * 0.7 * (broken == 0) - way * 0.25 * (broken > 0) + UP * 0.38, 1.2, 0.26, colour * 1.05, STONE, UP)
    if broken and w.fine > 0.4:
        for i in range(4):
            w.block(b + V([0, 0.1 * i - 0.1, 0.2 * (i % 2) - 0.1]) + way * 0.1, (0.4, 0.3, 0.4), colour, 0.15, i)


def columns(ivy, *stands):
    """Some that still carry what lay on them, from each to the next."""
    def build(w):
        c = OLD if not ivy else mix(OLD, GREY, 0.15)
        for x, z in stands:
            pillar(w, (x, 0, z), 5.5, c, 0.0, MOSS if ivy else None)
            grass(w, (x + 0.5, 0, z + 0.6), 9, 0.4, 0.6, GRASS)
        for i, (a, b) in enumerate(zip(stands, stands[1:])):
            lintel(w, a, b, 5.75, c, 0.35 * i)
        rubble(w, (0.4, 0, 0.8), 1.9, 9, 0.45, c, 0.6)
        if ivy:
            (x, z), (ax, az) = stands[0], stands[1]
            up = [(x, 0.5, z + 0.3), (x + 0.1, 1.5, z + 0.35), (x, 2.6, z + 0.35), (x + 0.2, 3.8, z + 0.3), (x + 0.1, 5.2, z + 0.4)]
            over = [(x + (ax - x) * t, 5.9, z + (az - z) * t + 0.35) for t in (0.2, 0.45, 0.7)]
            leaves(w, up + over, 150, 0.5, (IVY, LEAF), 0.36)
    return build


def tower(w, at, wide, high, wall, roof, sides=16, windows=3):
    at = V(at, float)
    w.turned(at, UP, [(0, wide * 1.12), (high * 0.05, wide * 1.04), (high * 0.08, wide), (high * 0.86, wide * 0.94), (high * 0.88, wide * 1.12), (high, wide * 1.12), (high, wide * 1.12), (high, wide * 0.8)], wall, STONE, sides)
    n = w.many(10, 5)
    for i in range(n):
        w.block(round_(i * 2 * PI / n, at, wide * 1.06, high * 1.03), (wide * 0.36, high * 0.07, wide * 0.18), wall, 0.03, i * 2 * PI / n)
    w.turned(at + UP * high * 1.02, UP, [(0, wide * 1.18), (wide * 0.25, wide * 0.98), (wide * 1.9, wide * 0.36), (wide * 2.9, 0.02)], roof, WOOD, sides, 0, 1, False)
    w.ball(at + UP * (high * 1.02 + wide * 2.9), 0.16, GOLD, METAL, 7)
    for i in range(windows):
        a = i * 2.2 + 0.4
        p = round_(a, at, wide * 0.93, high * (0.3 + 0.2 * i))
        w.block(p, (0.36, 0.8, 0.2), rgb(40, 34, 44), 0.01, a)


def castle(w):
    wall, stone = PLASTER, SAND * 0.95
    towers = [(-4.4, -4.4, 1.55, 9.0), (4.4, -4.4, 1.55, 10.5), (-4.4, 4.4, 1.45, 8.0), (4.4, 4.4, 1.45, 8.0)]
    for x, z, wide, high in towers:
        tower(w, (x, 0, z), wide, high, wall, ROOF)
    for (ax, az), (bx, bz), high in (((-4.4, -4.4), (4.4, -4.4), 5.0), ((-4.4, -4.4), (-4.4, 4.4), 4.6), ((4.4, -4.4), (4.4, 4.4), 4.6), ((-4.4, 4.4), (-1.3, 4.4), 4.6), ((1.3, 4.4), (4.4, 4.4), 4.6)):
        a, b = V([ax, 0, az]), V([bx, 0, bz])
        long, way = np.linalg.norm(b - a), unit(b - a)
        turn_ = math.atan2(-way[2], way[0])
        w.block((a + b) / 2 + UP * high / 2, (long, high, 0.9), wall, 0.01, turn_)
        w.block((a + b) / 2 + UP * 0.35, (long, 0.7, 1.15), stone, 0.02, turn_)
        n = few(w, long / 0.95, 2)
        for i in range(n):
            w.block(a + way * long * (i + 0.5) / n + UP * (high + 0.3), (long / n * 0.55, 0.62, 0.95), wall, 0.02, turn_)
    # the house in it
    w.block((0, 3.6, -1.4), (6.4, 7.2, 4.4), wall, 0.01)
    for s in (-1, 1):
        w.beam((-3.6, 7.0, -1.4 + s * 2.6), (-3.6, 7.0, -1.4 + s * 2.6), 0.01, 0.01, ROOF)
        w.plate([(-3.6, 7.0, -1.4 + s * 2.7), (3.6, 7.0, -1.4 + s * 2.7), (3.6, 10.2, -1.4), (-3.6, 10.2, -1.4)], 0.2, ROOF, WOOD)
        w.plate([(3.2 * s, 7.1, -3.6), (3.2 * s, 7.1, 0.8), (3.2 * s, 10.0, -1.4)], 0.2, wall, STONE)
        for x in (-2, 0, 2):
            w.block((x, 5.4, -1.4 + s * 2.2), (0.6, 1.2, 0.2), rgb(40, 34, 44), 0.01)
    # the gate, and its bridge
    for s in (-1, 1):
        w.block((1.75 * s, 3.1, 4.5), (0.95, 6.2, 1.5), stone, 0.02)
    w.block((0, 5.2, 4.5), (3.0, 2.0, 1.4), stone, 0.02)
    w.block((0, 6.5, 4.5), (4.8, 0.5, 1.8), wall, 0.02)
    w.block((0, 2.1, 4.35), (2.6, 4.2, 0.4), rgb(46, 34, 30), 0.01)
    for i in range(6):
        w.beam((-1.2 + i * 0.48, 0.18, 5.2), (-1.2 + i * 0.48, 0.1, 8.0), 0.45, 0.16, PINE * w.dice.uniform(0.8, 1.05))
    for s in (-1, 1):
        w.rod((1.3 * s, 4.3, 5.2), (1.3 * s, 0.25, 7.8), 0.06, IRON, METAL, 6)
        w.rod((1.75 * s, 6.7, 4.5), (1.75 * s, 8.6, 4.5), 0.05, OAK)
        w.sheet([[(1.75 * s + x * 1.2, 8.5 - y * 0.7, 4.5 + 0.12 * math.sin(4 * x)) for x in np.linspace(0, 1, 4)] for y in (0, 1)], RED, CLOTH, 0.03)
    rubble(w, (0, 0, 0), 6.6, 14, 0.5, stone, 6.0)


def pharos(w):
    """A tower that shines out to sea."""
    c, brown = PLASTER, rgb(170, 110, 72)
    w.block((0, 0.3, 0), (7.2, 0.6, 7.2), GREY, 0.02)
    w.block((0, 0.85, 0), (6.4, 0.55, 6.4), GREY * 1.1, 0.02)
    y = 1.1
    for wide, high in ((5.2, 4.6), (4.0, 4.0), (2.9, 3.0)):
        w.beam((0, y, 0), (0, y + high, 0), wide, wide, c, STONE, (0, 0, 1), 0.94, 0.02)
        for x in (-1, 1):
            for z in (-1, 1):
                w.rod((x * wide * 0.5, y, z * wide * 0.5), (x * wide * 0.47, y + high, z * wide * 0.47), 0.24, brown, STONE, 10)
        w.block((0, y + high + 0.12, 0), (wide * 1.16, 0.34, wide * 1.16), brown, 0.02)
        for k, (x, z) in enumerate(((0, 1), (1, 0), (0, -1), (-1, 0))):
            for h in (0.35, 0.7):
                w.block((x * wide * 0.485, y + high * h, z * wide * 0.485), (0.7 if z else 0.2, 0.95, 0.7 if x else 0.2), rgb(44, 36, 46), 0.01)
        y += high + 0.28
    w.block((0, 1.9, 2.62), (1.3, 1.7, 0.3), rgb(70, 44, 30), 0.01, 0, WOOD)
    for i in range(6):
        a = i * PI / 3
        w.rod(round_(a, (0, y, 0), 1.0), round_(a, (0, y + 1.7, 0), 1.0), 0.14, brown, STONE, 8)
    bowl(w, (0, y, 0), 0.6, 0.5, GOLD, rgb(255, 150, 30))
    w.fires.append((0, y + 0.45, 0))
    w.turned((0, y + 1.7, 0), UP, [(0, 1.35), (0.2, 1.35), (0.2, 1.2), (0.7, 1.05), (1.2, 0.6), (1.45, 0.12), (1.9, 0.02)], ROOF, METAL, 16)
    w.ball((0, y + 3.55, 0), 0.16, GOLD, METAL, 8)
    for i in range(4):
        w.block((0, 0.15 + 0.0 * i, 3.9 + 0.0 * i), (2.4, 0.3, 1.0), GREY, 0.02)


def colossus(w):
    """Of grey stone, a bowl of fire held up, a bow in the other hand."""
    c = rgb(150, 154, 160)
    for s in (-1, 1):
        w.block((1.7 * s, 0.7, 0), (2.4, 1.4, 3.2), DUSK, 0.03)
        w.block((1.7 * s, 1.55, 0), (2.0, 0.35, 2.7), GREY, 0.02)
    who = figure(w, (0, 1.7, 0), 14.0, c, 0, None, c * 0.8, 0.075, 0.95,
                 lf=(0.12, 0.03, 0), rf=(-0.12, 0.03, 0), lk=(0.115, 0.27, 0.03), rk=(-0.115, 0.27, 0.03), rh=(-0.2, 1.12, 0.05), re=(-0.24, 0.92, 0.03), rs=(-0.14, 0.79, 0),
                 lh=(0.27, 0.46, 0.07), le=(0.23, 0.62, -0.02), chest=(0, 0.75, 0), ls=(0.14, 0.78, 0))
    w.turned(who["hip"] - UP * 1.9, UP, [(0, 1.5), (0.3, 1.45), (2.0, 1.25), (2.6, 1.22)], SAND * 0.95, STONE, 16)
    w.turned(who["hip"] + UP * 0.45, UP, [(0, 1.28), (0.4, 1.28)], GOLD, METAL, 16)
    w.sheet([[tuple(mix(who["ls"] + V([-3.4, 0.4, 0.9]), who["hip"] + V([1.2, 0.3, 1.2]), t) + V([0, d, 0.25 * math.sin(t * PI)])) for d in (0, -0.7)] for t in np.linspace(0, 1, 5)], SAND, CLOTH, 0.1)
    bowl(w, who["rh"] + UP * 0.2, 1.3, 0.9, GOLD * 0.9, rgb(255, 150, 30))
    w.fires.append(tuple(who["rh"] + UP * 0.9))
    hand = who["lh"]
    arc = [hand + V([0.0, 3.3 * math.sin(a), 1.5 * math.cos(a) - 1.1]) for a in np.linspace(-1.35, 1.35, 9)]
    w.tube(arc, [0.06, 0.12, 0.15, 0.17, 0.17, 0.17, 0.15, 0.12, 0.06], BRONZE, WOOD, 7)
    w.tube([arc[0], arc[-1]], 0.03, WHITE, CLOTH, 4)
    for i in range(9):   # rays about its head
        a = math.pi * (i / 8 - 0.5) * 1.3
        out = who["side"] * math.sin(a) + UP * math.cos(a)
        w.turned(who["head"] + out * who["r"] * 1.05, out, [(0, 0.17), (1.3, 0.0)], GOLD, METAL, 5)
    rubble(w, (0, 0, 0), 3.6, 9, 0.6, DUSK, 2.6)


def alchemist(w):
    """A crooked hut, and before it somebody at a cauldron."""
    red, wood = rgb(186, 52, 40), rgb(130, 82, 52)
    n = 13
    for row in range(2):
        for i in range(n):
            a = (i + row * 0.5) * 2 * PI / n
            w.block(round_(a, (0, 0, -0.6), 2.55, 0.25 + 0.45 * row), (1.25, 0.47, 0.6), GREY * (0.9 + 0.12 * (i % 3)), 0.07, a)
    w.turned((0, 0.8, -0.6), UP, [(0, 2.3), (2.4, 2.15)], PLASTER, STONE, 13)
    for i in range(6):
        a = i * PI / 3 + 0.52
        line, r = smooth([round_(a, (0, 0, -0.6), 2.6, 0.6), round_(a, (0, 0, -0.6), 2.55, 2.0), round_(a, (0, 0, -0.6), 2.9, 3.0), round_(a, (0, 0, -0.6), 3.6, 3.7)], [0.18, 0.16, 0.16, 0.1])
        w.tube(line, r, red, WOOD, 7)
    for y, wide, high in ((3.0, 3.4, 1.7), (4.8, 2.1, 1.6), (6.4, 1.1, 1.5)):
        w.turned((0, y, -0.6), UP, [(0.25, wide * 1.02), (0.0, wide * 0.9), (high * 0.3, wide * 0.66), (high * 0.7, wide * 0.44), (high, wide * 0.36)], mix(rgb(84, 60, 110), rgb(60, 70, 120), y / 7), WOOD, 12, 0, 1, False)
        w.turned((0, y + high * 0.94, -0.6), UP, [(0, wide * 0.38), (0.24, wide * 0.4)], red, WOOD, 12)
    w.ball((0, 8.0, -0.6), (0.24, 0.34), GOLD, METAL, 9)
    w.plate([(-0.65, 0.5, 1.64), (0.65, 0.5, 1.64), (0.65, 2.1, 1.6), (0, 2.6, 1.6), (-0.65, 2.1, 1.6)], 0.14, wood, WOOD)
    for s in (-1, 1):
        w.ball((1.3 * s, 2.0, 1.25), (0.32, 0.36), rgb(255, 214, 90), METAL, 8, (s * 0.6, 0, 1), True)
    at = V([1.6, 0, 3.0])
    for i in range(3):
        a = i * 2.1
        w.rod(round_(a, at, 0.75), round_(a, at, 0.12, 2.3), 0.06, DARK)
    w.turned(at + UP * 0.55, UP, [(0, 0), (0.05, 0.35), (0.35, 0.56), (0.7, 0.46), (0.75, 0.52), (0.75, 0.52), (0.75, 0.42), (0.62, 0.4, rgb(120, 236, 60)), (0.62, 0.0, rgb(150, 255, 80))], rgb(52, 50, 58), METAL, 14)
    for i in range(5):
        w.rod(round_(i * 1.26, at, 0.55, 0.08), round_(i * 1.26 + PI, at, 0.12, 0.3), 0.08, DARK)
    w.fires.append((1.6, 0.2, 3.0))
    # who lives there
    robe = rgb(70, 66, 170)
    p = V([0.15, 0, 3.3])
    w.turned(p, UP, [(0, 0.55), (0.3, 0.46), (1.1, 0.3), (1.5, 0.33), (1.75, 0.12)], robe, CLOTH, 13)
    skin = rgb(238, 184, 146)
    w.ball(p + UP * 2.0, 0.33, skin, CLOTH, 12)
    w.ball(p + V([0.3, 1.95, 0.08]), 0.08, skin, CLOTH, 6)
    w.tube([p + V([0.2, 1.8, 0.1]), p + V([0.36, 1.45, 0.14]), p + V([0.34, 1.0, 0.14])], [0.2, 0.17, 0.02], WHITE, CLOTH, 7)
    w.turned(p + UP * 2.16, (-0.12, 1, 0), [(0, 0.52), (0.05, 0.5), (0.08, 0.31), (0.6, 0.17), (1.15, 0.0)], robe * 1.2, CLOTH, 13)
    w.tube([p + V([0.1, 1.5, 0.25]), p + V([0.55, 1.35, 0.2]), p + V([0.95, 1.55, -0.05])], [0.13, 0.12, 0.14], robe, CLOTH, 7)
    w.tube([p + V([0.1, 1.5, -0.25]), p + V([0.55, 1.2, -0.3]), p + V([0.95, 1.5, -0.25])], [0.13, 0.12, 0.14], robe, CLOTH, 7)
    w.rod(p + V([1.0, 1.95, -0.1]), p + V([1.4, 0.95, -0.25]), 0.04, PINE)
    for i, c in enumerate((RED, rgb(70, 180, 90), VIOLET)):
        w.turned((-1.9 + 0.35 * i, 0, 2.6 + 0.2 * (i % 2)), UP, [(0, 0), (0, 0.13), (0.22, 0.17), (0.32, 0.06), (0.45, 0.06), (0.45, 0)], c, METAL, 8)




def arrow(w):
    # (thicker than a real one: else nobody sees it from above)
    w.rod((0, 0, -0.8), (0, 0, 0.7), 0.04, PINE, WOOD, 6)
    w.turned((0, 0, 0.68), (0, 0, 1), [(0, 0.11), (0.3, 0.0)], STEEL, METAL, 6)
    for i in range(3):
        a = i * 2 * PI / 3
        out = V([math.sin(a), math.cos(a), 0]) * 0.17
        at = V([0, 0, -0.77])
        w.sheet([[at, at + out], [at + V([0, 0, 0.36]), at + out * 0.5 + V([0, 0, 0.34])]], rgb(206, 40, 26), CLOTH, 0.014)


def net(w):
    """Thrown over somebody: it lies over them, knots and weights and all."""
    rope = rgb(196, 170, 116)
    n, rings = 10, 5
    at = lambda i, k: round_(i * 2 * PI / n, (0, 0, 0), 0.12 + 1.15 * (k / rings) ** 0.75, 2.75 * (1 - (k / rings) ** 1.7) + 0.05)  # noqa: E731
    for i in range(n):
        w.tube([at(i, k) for k in range(rings + 1)], 0.03, rope, CLOTH, 4)
        w.ball(at(i, rings), 0.09, IRON, METAL, 6)
    for k in range(1, rings + 1):
        w.tube([at(i, k) for i in range(n)], 0.028, rope, CLOTH, 4, True)


def manasphere(w):
    """Mana that has come together above a mushroom farm: light inside, darker veins around it."""
    w.ball((0, 0, 0), 0.94, rgb(236, 176, 255), METAL, 24)
    for i in range(5):
        a = i * 2 * PI / 5
        ring = [round_(a + 0.5 * math.sin(3 * t), (0, 0, 0), 0.97 * math.sin(t), 0.97 * math.cos(t)) for t in (PI * (0.04 + 0.92 * k / 14) for k in range(15))]
        w.tube(ring, 0.045, VIOLET, METAL, 5)


def pointer(w):
    """An arrow that points down at a place on the land."""
    red = rgb(196, 16, 12)
    w.turned((0, 0.0, 0), UP, [(0.0, 0.02), (0.95, 0.72), (1.0, 0.7), (1.0, 0.33), (2.5, 0.36), (2.55, 0.3), (2.55, 0.0)], red, METAL, 20)


def angel(w):
    """A soldier who goes up: white, with wings."""
    white, light = rgb(252, 250, 255), rgb(255, 238, 190)
    w.turned((0, 0, 0), UP, [(0.0, 0.42), (0.06, 0.45), (0.6, 0.32), (1.15, 0.21), (1.45, 0.28), (1.72, 0.12)], white, CLOTH, 14)
    w.ball((0, 2.02, 0.02), 0.33, rgb(250, 206, 172), CLOTH, 13)
    w.ball((0, 2.09, -0.05), (0.34, 0.33), light * 0.9, CLOTH, 12, UP, True)
    w.ball((0, 2.0, 0.35), 0.07, rgb(250, 190, 156), CLOTH, 6)
    w.ring((0, 2.62, 0), (0.1, 1, 0), 0.27, 0.035, GOLD * 1.3, METAL, 16, 6)
    for s in (-1, 1):
        w.tube([(0.24 * s, 1.52, 0), (0.42 * s, 1.2, 0.2), (0.06 * s, 1.25, 0.42)], [0.11, 0.12, 0.08], white, CLOTH, 7)
        for i in range(7):
            a = 0.25 + i * 0.24
            root = V([0.1 * s, 1.5 - 0.04 * i, -0.2])
            leaf(w, root, unit(V([s * math.sin(a + 0.35), math.cos(a + 0.35) + 0.15, -0.35])), 1.45 - 0.1 * i, 0.15, white * (1.0 - 0.02 * i), 0.18, 3)


def shipwreck(w):
    """Half a boat on its side against a rock, ribs bare where planks are gone, with its mast and what is left of the sail."""
    hull, tar = rgb(176, 104, 48), rgb(70, 44, 30)
    long, wide, deep = 2.7, 1.15, 1.25

    def skin(t, a, out=0.0):
        """`t` from the stern to the bow, `a` from one edge over the keel to the other."""
        slim = max(1 - abs(t) ** 2.6, 0.0) ** 0.7
        half = a * PI / 2
        rise = 0.5 * abs(t) ** 2.4
        return V([t * long, -deep * (math.cos(half) ** 0.75) * (0.25 + 0.75 * slim) + rise - out * math.cos(half), math.sin(half) * (wide * slim + 0.05 + out)])

    w.put((-0.2, 1.25, -0.3), (1.95, 0.5, -0.16))
    strakes, n = 13, w.many(12, 5)
    gone = {(1, 0), (3, 2), (4, 2), (8, 1), (9, 1), (10, 1), (11, 0), (6, 3)}
    for i in range(strakes):
        lo, hi = -1 + 2 * i / strakes + 0.012, -1 + 2 * (i + 1) / strakes - 0.012
        tint = hull * w.dice.uniform(0.72, 1.12)
        for part in range(4):
            if (i, part) in gone:
                continue
            ts = np.linspace(-0.98 + part * 0.49, -0.98 + (part + 1) * 0.49 + 0.006, max(n // 3, 2) + 1)
            w.sheet([[skin(t, a) for t in ts] for a in (lo, hi)], tint, WOOD, 0.06)
    for t in np.linspace(-0.85, 0.85, 9):
        w.tube([skin(t, a, -0.07) for a in np.linspace(-1.0, 1.0, 9)], 0.055, tar * 1.2, WOOD, 5)
    for a in (-1, 1):
        w.tube([skin(t, a) + UP * 0.03 for t in np.linspace(-1, 1, 11)], 0.075, tar * 1.5, WOOD, 6)
    w.tube([skin(t, 0, 0.05) for t in np.linspace(-1, 1, 11)], 0.1, tar * 1.6, WOOD, 6)
    w.put()
    # the mast has broken off and lies behind it
    w.rod((-0.6, 0.35, -1.6), (3.1, 0.75, -0.1), 0.085, OAK, WOOD, 8, 0.7)
    w.rod((0.6, 2.7, -2.0), (2.9, 0.25, 0.9), 0.055, PINE, WOOD, 7, 0.7)
    rag = rgb(206, 208, 214)
    a, b, c, d = V([0.7, 2.6, -1.95]), V([2.8, 0.35, 0.8]), V([0.5, 1.5, -1.3]), V([1.6, 0.35, 0.1])
    k, m = w.many(6, 3), w.many(9, 4)
    rows = []
    for u in np.linspace(0, 1, k + 1):
        torn = u * (0.8 + 0.2 * math.sin(u * 9))
        rows.append([mix(mix(a, b, v), mix(c, d, v), torn * (0.75 + 0.25 * math.sin(v * 17))) + V([0.1, 0.05, 0.12]) * math.sin(v * 8 + u * 3) for v in np.linspace(0, 1, m + 1)])
    w.sheet(rows, rag, CLOTH, 0.02)
    boulder(w, (-0.9, 0, 1.3), (1.05, 1.5, 0.75), (rgb(190, 178, 156), rgb(74, 68, 62)), None, 0.3, 5, 10)
    boulder(w, (0.3, 0, 1.55), (0.55, 0.75, 0.45), (rgb(190, 178, 156), rgb(74, 68, 62)), None, 0.3, 8, 7)
    w.beam((1.6, 0.08, 1.5), (2.7, 0.1, 1.1), 0.22, 0.07, hull * 0.8)
    w.beam((-2.4, 0.08, 0.9), (-1.9, 0.12, 1.9), 0.2, 0.07, hull * 0.7)


def ruin(w):
    """Two walls of a house and a piece of a third, long overgrown, with the beams of its roof lying in it."""
    stones, beam = (rgb(150, 152, 158), rgb(120, 122, 128), rgb(172, 170, 166)), rgb(92, 68, 44)

    def wall(a, b, highs, thick=0.62):
        """Of stones, as high as `highs` says from one end to the other."""
        a, b = V(a, float), V(b, float)
        way, long = unit(b - a), np.linalg.norm(b - a)
        turn_ = math.atan2(-way[2], way[0])
        size = 0.66 if w.fine > 0.4 else 1.0
        n, row = max(int(long / size), 2), 0.42 if w.fine > 0.4 else 0.7
        for k in range(12):
            for i in range(n):
                t = (i + 0.5 + 0.5 * (k % 2)) / n
                if t > 1 or (k + 0.6) * row > np.interp(t, np.linspace(0, 1, len(highs)), highs):
                    continue
                at = a + way * long * t + UP * (k + 0.5) * row
                w.block(at, (long / n * 0.97, row * 0.98, thick * w.dice.uniform(0.85, 1.1)), stones[(i * 5 + k * 3) % 3] * w.dice.uniform(0.85, 1.1), 0.09, turn_ + w.dice.uniform(-0.07, 0.07))
                if w.dice.random() < 0.3:
                    leaves(w, [at + UP * row * 0.5], 5, 0.3, (MOSS, LEAF), 0.24)

    wall((-2.4, 0, 1.0), (-2.2, 0, -1.9), [1.1, 1.9, 1.5, 2.6])
    wall((-2.2, 0, -2.1), (1.9, 0, -2.0), [2.9, 2.2, 2.5, 1.2, 0.9])
    wall((0.2, 0, 2.2), (1.9, 0, 2.0), [0.6, 1.3, 1.5, 0.5])
    for a, b in (((-2.1, 1.9, -1.0), (0.4, 0.15, 0.9)), ((-1.0, 2.0, -1.9), (-0.3, 0.12, 1.3)), ((0.9, 1.4, -1.9), (2.8, 0.1, 0.4)), ((-1.9, 0.14, 1.9), (0.6, 0.3, -0.3)), ((1.4, 0.12, 1.4), (2.6, 0.5, -0.9))):
        w.beam(a, b, 0.24, 0.2, beam * w.dice.uniform(0.8, 1.25))
    rubble(w, (0.2, 0, 0), 2.3, 16, 0.5, stones[0] * 0.95)
    grass(w, (-1.4, 0, 1.6), 9, 1.4, 0.9)
    grass(w, (0.9, 0, 0.3), 10, 1.8, 0.8)
    grass(w, (1.3, 0, 2.6), 7, 1.0, 0.6)
    leaves(w, [(0.4, 0.3, -0.6), (-0.9, 0.3, 0.4), (1.9, 0.5, -1.4)], 24, 0.5, (IVY, YOUNG), 0.26)


def cattails(w):
    """Tall reeds with brown heads, taller than a person."""
    for i in range(few(w, 26, 9)):
        a, far = i * 2.4, 0.16 * math.sqrt(i)
        foot, high = V([far * math.cos(a), 0, far * 0.8 * math.sin(a)]), w.dice.uniform(2.0, 3.1)
        out = V([math.cos(a), 0, math.sin(a)]) * w.dice.uniform(0.1, 0.4)
        top = foot + UP * high + out
        w.tube([foot, foot + UP * high * 0.55 + out * 0.3, top], [0.035, 0.028, 0.018], rgb(112, 140, 52), CLOTH, 4)
        if i % 3 == 0:
            way = unit(top - foot)
            w.rod(top - way * 0.55, top - way * 0.08, 0.085, rgb(112, 66, 34), CLOTH, 7)
        for s in (-1, 1):
            b = a + s * 1.2
            side = V([math.cos(b), 0, math.sin(b)])
            across = V([-math.sin(b), 0, math.cos(b)])
            long, bow = high * w.dice.uniform(0.7, 1.0), w.dice.uniform(0.35, 0.8)
            w.sheet([[foot + UP * long * (t_ - 0.22 * t_ ** 3) + side * bow * t_ * t_ + across * e * 0.05 * (1.05 - t_) for e in (-1, 1)] for t_ in (0, 0.35, 0.7, 1.0)],
                    mix(LEAF, YOUNG, w.dice.uniform(0, 0.8)), CLOTH, 0.01)


def shells(w):
    """A few large white ones with spikes, and a scallop."""
    for at, size, turn_ in (((-0.28, 0, 0.1), 0.62, 0.5), ((0.42, 0, -0.18), 0.5, 2.6)):
        way = V([math.cos(turn_), 0.12, math.sin(turn_)])
        middle = V(at) + UP * size * 0.32
        w.turned(middle - way * size * 0.55, way, [(0, 0.0), (0.05 * size, 0.2 * size), (0.3 * size, 0.38 * size), (0.42 * size, 0.33 * size), (0.6 * size, 0.27 * size), (0.68 * size, 0.2 * size),
                                                  (0.86 * size, 0.14 * size), (0.92 * size, 0.09 * size), (1.3 * size, 0.0)], WHITE, STONE, 12)
        across = unit(np.cross(way, UP))
        for ring, (far, thick) in enumerate(((0.3, 0.36), (0.62, 0.25), (0.88, 0.13))):
            for i in range(few(w, 8 - 2 * ring, 4)):
                b = i * 2 * PI / (8 - 2 * ring)
                out = across * math.cos(b) + np.cross(across, way) * math.sin(b)
                foot = middle + way * size * (far - 0.55) + out * thick * size * 0.9
                w.rod(foot, foot + out * size * (0.3 - 0.07 * ring), 0.05 * size, rgb(248, 236, 214), STONE, 5, 0.1)
        w.ball(middle - way * size * 0.42 + UP * -0.05 * size, (0.24 * size, 0.1 * size), rgb(240, 170, 150), STONE, 9, -way)
    for i in range(7):
        a = -0.9 + i * 0.3
        w.rod((0.12, 0.05, 0.42), (0.12 + 0.42 * math.sin(a), 0.12, 0.42 + 0.42 * math.cos(a)), 0.035, mix(WHITE, rgb(238, 178, 150), 0.25 + 0.3 * (i % 2)), STONE, 6, 2.2)


SIGHTS = {
    "evilmushroom-red": evilmushroom(rgb(56, 20, 84), rgb(146, 20, 48), rgb(176, 80, 100)),
    "evilmushroom-green": evilmushroom(rgb(62, 104, 40), rgb(128, 58, 44), rgb(150, 110, 84)),
    "evilmushroom-grey": evilmushroom(rgb(110, 100, 140), rgb(190, 184, 200), rgb(196, 164, 128)),
    "carcass": carcass,
    "cattails": cattails, "shells": shells,
    "shipwreck": shipwreck, "ruin": ruin,
    "well": well, "pond": pond, "dark-pond": darkpond, "scarecrow": scarecrow, "peg": peg, "hive": hive, "wagon-wreck": wagonwreck,
    "mineset": mineset(False), "dark-mineset": mineset(True), "spitter": spitter, "dark-snowman": darksnowman, "morbus": morbus,
    "celtic-cross": celticcross, "grave-mound": gravemound, "grave-bones": gravebones, "runestone": runestone, "moai": moai(False), "leaning-moai": moai(True),
    "horse": trojanhorse, "horse-wreck": horsewreck, "horse-frame": horseframe, "tangle": tangle, "stone-gate": stonegate,
    "column": column, "broken-column": brokencolumn, "fallen-column": fallencolumn, "column-rubble": columnrubble,
    "two-columns": columns(False, (-1.2, 0), (1.2, 0)), "two-columns-ivy": columns(True, (-1.2, 0), (1.2, 0)),
    "three-columns": columns(False, (-1.2, 1.2), (-1.2, -1.2), (1.2, -1.2)), "three-columns-ivy": columns(True, (-1.2, 1.2), (-1.2, -1.2), (1.2, -1.2)),
    "castle": castle, "pharos": pharos, "colossus": colossus, "alchemist": alchemist, "arrow": arrow, "net": net, "angel": angel, "pointer": pointer, "manasphere": manasphere,
}
# Large ones stand with an edge to whoever looks from the south, as houses do
TURNED = {"horse": -0.6, "horse-wreck": -0.6, "horse-frame": -0.6}

if __name__ == "__main__":
    write(SIGHTS, TURNED)
