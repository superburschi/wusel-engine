# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes what lies about for `wild.rs` and neither grows nor is a stone: a snowman, the ribs of a very large animal,
the skeleton of a whale, rolls of parchment, a doll beside two spears, a cross, a board that says that no work is done.
A person beside them is 2.5 high.
PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python odds.py -- FOLDER [names…]"""
import os
import sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from plants import plant, rgb  # noqa: E402
from trees import UP, mix, unit, write  # noqa: E402

SNOW, SHADE = rgb(250, 252, 255), rgb(196, 214, 240)
COAL, HAT = rgb(26, 26, 30), rgb(48, 48, 58)
CARROT, STICK = rgb(240, 120, 24), rgb(92, 58, 32)
BONE, OLD = rgb(240, 236, 220), rgb(188, 180, 156)
PARCHMENT, RIBBON = rgb(238, 224, 186), rgb(196, 30, 34)
LINEN, WORN = rgb(236, 230, 214), rgb(170, 158, 138)
STRAW, WOOD, IRON = rgb(250, 206, 62), rgb(112, 68, 36), rgb(206, 216, 228)
BOARD, RED = (rgb(250, 248, 240), rgb(206, 200, 184)), (rgb(226, 24, 22), rgb(168, 10, 12))


def ball(t, at, wide, light, dark, sides):
    """Somewhat flat, and darker below."""
    k = np.linspace(-np.pi / 2, np.pi / 2, max(sides // 2, 4) + 1)
    profile = [(np.sin(a) * wide * 0.93, max(np.cos(a) * wide, 0.0), 1.0) for a in k]
    t.round(t.hard, at, profile, np.array([mix(dark, light, np.clip(0.55 + 0.75 * np.sin(a), 0, 1)) for a in k]), sides)


def stick(t, a, b, thick, colour, sides, thin=0.5):
    a, b = np.array(a, float), np.array(b, float)
    t.round(t.hard, a, [(0, thick, 0.8), (np.linalg.norm(b - a), thick * thin, 1.1)], colour, sides, b - a)


def snowman(t, r, part, v):
    """It looks to +z, as houses do."""
    sides = 20 if part > 0.6 else 12 if part > 0.3 else 7
    few = max(sides // 3, 4)
    ball(t, [0, 0.45, 0], 0.62, SNOW, SHADE, sides)
    ball(t, [0, 1.17, 0], 0.45, SNOW, SHADE, sides)
    ball(t, [0, 1.73, 0], 0.31, SNOW, SHADE, sides)
    tilt = unit(np.array([0.13, 1.0, -0.06]))
    brim = np.array([0, 1.94, 0]) + tilt * 0.02
    t.round(t.hard, brim, [(0, 0.0, 0.7), (0, 0.36, 0.8), (0.04, 0.36, 1.0), (0.041, 0.23, 1.0), (0.36, 0.21, 1.15), (0.361, 0.0, 1.3)], HAT, sides, tilt)
    stick(t, [0, 1.71, 0.27], [0.02, 1.67, 0.64], 0.055, CARROT, few, 0.1)
    if part > 0.3:
        for x in (-0.11, 0.11):
            ball(t, [x, 1.82, 0.27], 0.036, COAL, COAL, few)
        for i in range(5):
            a = (i - 2) * 0.42
            ball(t, [np.sin(a) * 0.17, 1.63 - np.cos(a) * 0.055, 0.265 - abs(i - 2) * 0.012], 0.022, COAL, COAL, few)
        for y, z in ((1.36, 0.41), (1.17, 0.45), (0.98, 0.41)):
            ball(t, [0, y, z], 0.042, COAL, COAL, few)
    # One arm is lifted, both have fingers
    for side, up in ((-1, 0.12), (1, 0.55)):
        hand = np.array([side * 0.98, 1.3 + up, 0.12])
        stick(t, [side * 0.36, 1.28, 0.03], hand, 0.04, STICK, few, 0.6)
        for turn in (-0.5, 0.1, 0.6):
            stick(t, hand, hand + np.array([side * np.cos(turn), np.sin(turn) + up * 0.6, 0.12]) * 0.2, 0.022, STICK, few, 0.4)


def bow(t, points, radii, sides):
    """A bone along these points."""
    points, radii = np.asarray(points, float), np.asarray(radii, float)
    k = len(points)
    along = unit(np.gradient(points, axis=0))
    a = unit(np.cross(along, [0.05, 0.1, 1.0] if abs(along[0, 2]) < 0.9 else [1.0, 0.1, 0.05]))
    b = np.cross(along, a)
    turn = np.linspace(0, 2 * np.pi, sides + 1)
    out = np.cos(turn)[None, :, None] * a[:, None] + np.sin(turn)[None, :, None] * b[:, None]
    places = points[:, None] + out * radii[:, None, None]
    n = sides + 1
    i = (np.arange(k - 1)[:, None] * n + np.arange(sides)).reshape(-1)
    triangles = np.concatenate([np.stack([i, i + n, i + 1], 1), np.stack([i + 1, i + n, i + n + 1], 1)])
    light = np.clip(0.5 + 0.5 * out[..., 1:2] + 0.12 * places[..., 1:2], 0, 1)
    colours = np.concatenate([mix(OLD, BONE, light), np.ones((k, n, 1))], 2)
    t.hard.add(places.reshape(-1, 3), out.reshape(-1, 3), np.zeros((k * n, 2)), np.zeros((k * n, 2)), colours.reshape(-1, 4), triangles)


def ribs(t, r, part, v):
    """They stand in the earth on both sides of a back that goes down from the neck to the tail."""
    sides, steps = (8, 12) if part > 0.6 else (5, 7) if part > 0.3 else (3, 5)
    pairs = 6
    back = lambda k: np.array([-2.9 + 5.8 * k, 2.35 - 1.95 * max(k, 0) ** 1.5, 0.0])  # noqa: E731
    line = np.array([back(k) for k in np.linspace(-0.03, 1.06, steps * 2)])
    bow(t, line, np.linspace(0.17, 0.05, len(line)), sides)
    for i in range(pairs):
        k = 0.02 + i / (pairs - 1) * 0.86
        top, wide = back(k), 1.45 * (1 - 0.62 * k)
        for side in (-1, 1):
            # (some are broken off)
            whole = 0.62 if (i, side) in ((2, 1), (4, -1)) else 1.0
            a = np.linspace(0, np.pi * 0.93, steps) * whole
            points = np.stack([top[0] - 0.35 * np.sin(a / 2), top[1] * (0.5 + 0.5 * np.cos(a)) - 0.12 * (a / np.pi), side * wide * np.sin(a) ** 0.8 + side * 0.12], 1)
            bow(t, points, 0.13 * (1 - 0.4 * k) * (1 - 0.55 * np.linspace(0, 1, steps) ** 1.5), sides)
        if part > 0.3:
            stick(t, top + UP * 0.05, top + UP * (0.36 - 0.2 * k), 0.09, BONE, 5, 0.4)


def whale(way):
    """What is left of a whale that lies on its belly, bent, its head to +z and to the side `way`: jaws, ribs, tail."""
    def grow(t, r, part, v):
        sides, steps = (7, 9) if part > 0.6 else (5, 6) if part > 0.3 else (3, 4)
        # (0 is the neck, 1 the tail)
        back = lambda k: np.array([way * (2.15 - 5.1 * k), 0.95 - 0.85 * max(k, 0) ** 0.8 + 0.35 * max(k - 0.8, 0) * 5 * k, 1.25 - 2.6 * k + 1.1 * k * k])  # noqa: E731
        line = np.array([back(k) for k in np.linspace(-0.04, 1.0, steps * 2)])
        bow(t, line, np.linspace(0.17, 0.05, len(line)), sides)
        along = lambda k: unit(back(k + 0.01) - back(k - 0.01))  # noqa: E731
        for i in range(24 if part > 0.6 else 12 if part > 0.3 else 0):
            k = (i + 0.5) / 24 if part > 0.6 else (i + 0.5) / 12
            top = back(k)
            stick(t, top, top + UP * (0.34 - 0.2 * k) - along(k) * -0.08, 0.07 - 0.03 * k, BONE, 4, 0.5)
        pairs = 8 if part > 0.3 else 5
        for i in range(pairs):
            k = 0.05 + 0.5 * i / (pairs - 1)
            top, aside = back(k), unit(np.cross(along(k), UP))
            wide = 0.85 * (1 - 0.75 * (k - 0.12) ** 2 * 4)
            for side in (-1, 1):
                a = np.linspace(0, np.pi * (0.9 if (i, side) not in ((2, 1), (5, -1)) else 0.55), steps)
                points = top + along(k) * (0.28 * np.sin(a / 2))[:, None] + aside * (side * wide * np.sin(a) ** 0.8)[:, None]
                points[:, 1] = top[1] * (0.5 + 0.5 * np.cos(a)) - 0.08 * a / np.pi
                bow(t, points, 0.075 * (1 - 0.5 * np.linspace(0, 1, steps)), sides)
        # The skull: broad behind, a long snout, and the two halves of the lower jaw beside it
        neck, front = back(-0.03), unit(np.array([way * 0.8, -0.28, 0.6]))
        aside = unit(np.cross(front, UP))
        t.round(t.hard, neck - front * 0.1, [(0, 0.12, 0.7), (0.08, 0.36, 0.9), (0.38, 0.42, 1.05), (0.62, 0.3, 1.0), (1.1, 0.19, 1.0), (1.62, 0.08, 1.0), (1.68, 0.0, 0.9)], BONE, sides + 4, front)
        for side in (-1, 1):
            hinge, chin = neck + front * 0.18 + aside * side * 0.42 - UP * 0.3, neck * [1, 0, 1] + front * [1.75, 0, 1.75] + UP * 0.09
            middle = (hinge + chin) / 2 + aside * side * 0.24 - UP * 0.1
            k = np.linspace(0, 1, steps)[:, None]
            bow(t, hinge * (1 - k) ** 2 + middle * 2 * k * (1 - k) + chin * k * k, np.linspace(0.1, 0.055, steps), sides)
            if part > 0.3:
                ball(t, neck + front * 0.42 + aside * side * 0.33 + UP * 0.1, 0.1, COAL, COAL, max(sides, 6))
            # A flipper on the ground, and half of the tail
            root = back(0.12) * [1, 0, 1] + aside * side * 0.8 + UP * 0.1
            for i in range(3 if part > 0.3 else 1):
                stick(t, root, root + unit(aside * side * (0.9 - 0.25 * i) - front * (0.35 + 0.35 * i)) * (1.05 - 0.12 * i) - UP * 0.04, 0.07, BONE, 4, 0.4)
            end, out = back(1.0), unit(np.cross(along(0.99), UP))
            stick(t, end, end + unit(out * side + along(0.99) * 0.55) * 0.75 + UP * 0.12, 0.07, BONE, 4, 0.3)
    return grow


def scrolls(t, r, part, v):
    """Three rolls, and two on them, each with a ribbon."""
    sides = 14 if part > 0.6 else 9 if part > 0.3 else 5
    places = [(-0.4, 0.2, 0.05), (0.02, 0.2, 0.0), (0.44, 0.2, -0.06), (-0.19, 0.55, 0.06), (0.22, 0.55, 0.02)]
    for i, (x, y, z) in enumerate(places):
        way = unit(np.array([0.1 - 0.05 * i, 0.0, 1.0]))
        start, long = np.array([x, y, z]) - way * 0.55, 1.1 + 0.06 * (i % 3)
        thick = 0.2
        ends = [(0, thick * 0.35, 0.45), (0.02, thick * 0.9, 0.95), (0.02, thick, 0.9), (long, thick, 1.0), (long, thick * 0.9, 1.05), (long - 0.02, thick * 0.35, 0.5), (long - 0.1, 0.0, 0.3)]
        t.round(t.hard, start, ends, PARCHMENT, sides, way)
        t.round(t.hard, start + way * long * 0.45, [(0, thick * 1.05, 0.9), (0.14, thick * 1.05, 1.1)], RIBBON, sides, way)


def doll(t, r, part, v):
    """Of linen and stuffed with straw, on its back with its head to -z; and two broken spears."""
    sides = 14 if part > 0.6 else 9 if part > 0.3 else 5
    few = max(sides // 3, 4)
    lies = unit(np.array([0.12, 0.2, -1.0]))
    aside = unit(np.cross(lies, UP))
    front = np.cross(aside, lies)
    middle = np.array([-0.35, 0.3, -0.15])

    def at(x, y, z=0.0):
        return middle + aside * x + lies * y + front * z

    def tuft(place, way, many, long):
        for i in range(many if part > 0.3 else 3):
            turn = i * 2.4
            out = unit(way + 0.45 * (aside * np.cos(turn) + front * np.sin(turn)))
            stick(t, place, place + out * long * (0.8 + 0.4 * ((i * 7) % 5) / 5), 0.035, STRAW, 4, 0.3)

    t.round(t.hard, at(0, -0.42), [(0, 0.05, 0.7), (0.06, 0.24, 0.8), (0.34, 0.21, 0.95), (0.4, 0.2, 0.9), (0.72, 0.24, 1.0), (0.84, 0.1, 1.0)], LINEN, sides, lies)
    t.round(t.hard, at(0, -0.06), [(0, 0.225, 0.9), (0.07, 0.225, 1.0)], RIBBON, sides, lies)
    ball(t, at(0, 0.63), 0.27, LINEN, WORN, sides)
    for side in (-1, 1):
        hand, foot = at(side * 0.66, 0.42 + 0.1 * side, 0.02), at(side * 0.38, -0.98, -0.1)
        stick(t, at(side * 0.14, 0.3), hand, 0.105, LINEN, few + 2, 0.85)
        stick(t, at(side * 0.12, -0.36), foot, 0.125, LINEN, few + 2, 0.8)
        for end, start in ((hand, at(side * 0.14, 0.3)), (foot, at(side * 0.12, -0.36))):
            way = unit(end - start)
            t.round(t.hard, end - way * 0.09, [(0, 0.115, 0.9), (0.05, 0.115, 1.0)], WORN, few + 2, way)
            tuft(end - way * 0.03, way, 7, 0.22)
        if part > 0.3:
            ball(t, at(side * 0.1, 0.68, 0.235), 0.045, COAL, COAL, few)
    if part > 0.3:
        for i in range(5):
            stick(t, at(0.045 * (i - 2) - 0.02, 0.5 + 0.012 * abs(i - 2), 0.235), at(0.045 * (i - 2) + 0.02, 0.53, 0.24), 0.014, COAL, 4, 1.0)
    tuft(at(0, 0.84), lies, 11, 0.24)
    for a, b in (([1.35, 0.3, 0.05], [0.42, 0.1, 0.85]), ([0.95, 0.07, 0.0], [0.98, 0.2, 1.15])):
        a, b = np.array(a), np.array(b)
        way = unit(b - a)
        stick(t, a, b, 0.05, WOOD, few + 1, 1.0)
        t.round(t.hard, b - way * 0.1, [(0, 0.065, 0.8), (0.08, 0.065, 0.9), (0.14, 0.12, 1.0), (0.24, 0.1, 1.05), (0.46, 0.0, 1.2)], IRON, few + 1, way)


def cross(t, r, part, v):
    """On a grave: two beams, and some earth."""
    sides = 14 if part > 0.6 else 8 if part > 0.3 else 5
    t.round(t.hard, [0, 0, 0.0], [(-0.25, 0.4, 0.75), (0.0, 0.34, 0.85), (0.1, 0.2, 0.95), (0.14, 0.0, 1.05)], rgb(128, 90, 58), sides)
    lean = unit(np.array([0.05, 1.0, -0.04]))
    beam(t, [0, -0.5, 0], np.array([0, 0, 0]) + lean * 2.1, 0.2, 0.16)
    beam(t, np.array([-0.52, 0, 0.0]) + lean * 1.5, np.array([0.52, 0.03, 0.0]) + lean * 1.5, 0.19, 0.17)


def stopsign(t, r, part, v):
    """A white board with a red cross on it: it stands beside a door and looks to +z, as houses do."""
    lean = unit(np.array([0.03, 1.0, -0.09]))
    front = unit(np.array([0.0, 0.09, 1.0]))
    beam(t, [0, -0.5, -0.09], np.array([0, 0, -0.09]) + lean * 1.9, 0.15, 0.11)
    middle = lean * 1.42
    beam(t, middle - lean * 0.53, middle + lean * 0.53, 1.5, 0.09, *BOARD)
    for side in (-1, 1):
        way = np.array([side * 0.58, 0, 0]) + lean * 0.36
        # (one lies on the other)
        off = front * (0.055 + 0.012 * side)
        beam(t, middle + off - way, middle + off + way, 0.2, 0.06, *RED)


def beam(t, a, b, wide, deep, light=rgb(172, 118, 70), dark=rgb(96, 60, 34)):
    a, b = np.array(a, float), np.array(b, float)
    way = unit(b - a)
    side = unit(np.cross(way, [0.0, 0.0, 1.0]))
    out = np.cross(side, way)
    corners = [side * sx * wide / 2 + out * sz * deep / 2 for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    faces = [([a + corners[k], a + corners[(k + 1) % 4], b + corners[(k + 1) % 4], b + corners[k]], corners[k] + corners[(k + 1) % 4]) for k in range(4)]
    faces += [([a + c for c in corners], -way), ([b + c for c in corners], way)]
    for places, normal in faces:
        colour = np.concatenate([np.array([dark, mix(dark, light, 0.4), light, mix(dark, light, 0.8)]), np.ones((4, 1))], 1)
        t.hard.add(np.array(places), np.repeat([unit(normal)], 4, 0), np.zeros((4, 2)), np.zeros((4, 2)), colour, [[0, 1, 2], [0, 2, 3]])


if __name__ == "__main__":
    write([plant("cross", 6, 1, cross), plant("snowman", 3, 1, snowman), plant("ribs", 4, 1, ribs), plant("scrolls", 5, 1, scrolls), plant("stopsign", 7, 1, stopsign), plant("doll", 8, 1, doll),
           plant("whale", 9, 1, whale(1)), plant("whaleleft", 10, 1, whale(-1))])
