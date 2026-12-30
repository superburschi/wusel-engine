# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""What `sights.py` and `monuments.py` have in common: figures and horses out of stone, columns, ivy, flowers, boulders,
pools, rubble; and how such a thing gets into a file for three distances. Built with `craft.py`."""
import math
import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glb  # noqa: E402
from beasts import noise  # noqa: E402
from craft import CLOTH, METAL, STONE, UP, V, WOOD, Work, dress, grain, looks, mix, rgb, unit  # noqa: E402
from wares import flower, leaf, lump  # noqa: E402

PI = math.pi
MARBLE, GREY, DUSK, SAND = rgb(236, 230, 216), rgb(164, 164, 160), rgb(104, 104, 112), rgb(206, 186, 146)
MOSS, IVY, LEAF, YOUNG = rgb(96, 122, 48), rgb(52, 108, 40), rgb(88, 150, 52), rgb(168, 206, 84)
OAK, PINE, DARK, GOLD, BRONZE = rgb(168, 108, 56), rgb(214, 166, 98), rgb(84, 56, 36), rgb(255, 200, 44), rgb(200, 142, 62)
IRON, STEEL, RED, WATER = rgb(112, 116, 126), rgb(196, 206, 220), rgb(200, 36, 30), rgb(84, 160, 206)
VIOLET, PINK, WHITE = rgb(150, 84, 200), rgb(226, 76, 160), rgb(252, 250, 244)
EARTH = rgb(120, 86, 56)


def few(w, many, least=0):
    """As many of something small as one sees from there."""
    return max(int(round(many * w.fine)), least)


def round_(w, at, out, up=0.0):
    return V(at, float) + V([math.sin(w) * out, up, math.cos(w) * out])


def smooth(points, radii, steps=3):
    """A curve through the points."""
    p, r = V(points, float), V(radii, float)
    p = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    r = np.concatenate([[r[0]], r, [r[-1]]])
    all_ = np.concatenate([p, r[:, None]], 1)
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = all_[i - 1:i + 3]
        for k in range(steps):
            t = k / steps
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    out = V(out + [all_[-2]])
    return out[:, :3], np.maximum(out[:, 3], 0.004)


def boulder(w, at, size, colour, moss=None, rough=0.22, seed=0, rows=9, part=1.0, tilt=0.0):
    """A stone with lumps, flat below. `colour`: one, or two that change in bands; `moss` lies on top of it."""
    n, k = w.many(rows * 1.7, 5), w.many(rows, 3)
    a, b = np.meshgrid(np.linspace(0, 2 * PI, n + 1), np.linspace(0, PI * 0.62, k + 1))
    way = np.stack([np.sin(b) * np.cos(a), np.cos(b), np.sin(b) * np.sin(a)], 2).reshape(-1, 3)
    bump = noise(way * 1.7 + seed * 7.3, seed) - 0.5 + 0.5 * (noise(way * 4.1 + seed * 3.1, seed + 9) - 0.5)
    places = way * (1 + 2 * rough * bump)[:, None] * V(size)
    places[:, 0] += tilt * places[:, 1]
    grid = places.reshape(k + 1, n + 1, 3)
    normals = np.cross(np.gradient(grid, axis=1), np.gradient(grid, axis=0)).reshape(-1, 3)
    normals *= np.where(np.einsum("ij,ij->i", normals, way) < 0, -1, 1)[:, None]
    normals[:n + 1] = UP
    normals = unit(normals)
    if np.ndim(colour) == 2:
        band = noise(way * V([1.3, 3.4, 1.3]) + seed * 1.7, seed + 4) > 0.52
        tint = np.where(band[:, None], colour[0], colour[1])
    else:
        tint = np.repeat([colour], len(way), 0)
    tint = tint * (0.8 + 0.4 * noise(way * 3.0 + seed, seed + 2))[:, None]
    if moss is not None:
        green = np.clip((normals[:, 1] + 0.7 * (noise(way * 2.6 + seed, seed + 5) - 0.5) - 0.55) * 5, 0, 1)[:, None]
        tint = mix(tint, moss, green)
    i = (np.arange(k)[:, None] * (n + 1) + np.arange(n)).reshape(-1)
    triangles = np.concatenate([np.stack([i, i + n + 1, i + 1], 1), np.stack([i + 1, i + n + 1, i + n + 2], 1)])
    uv = np.stack([a.reshape(-1) * max(size[0], size[2]), b.reshape(-1) * size[1]], 1)
    w.add(places + V(at, float) + UP * size[1] * 0.3 * part, normals, uv, tint, STONE, triangles)


def rubble(w, at, out, many, size, colour, inner=0.0):
    for i in range(few(w, many, 2)):
        a, r = i * 2.4 + 0.7, inner + (out - inner) * math.sqrt((i + 0.5) / max(few(w, many, 2), 1))
        s = size * w.dice.uniform(0.6, 1.3)
        w.block(round_(a, at, r, s * 0.22), (s, s * 0.6, s * 0.75), colour, 0.12, w.dice.uniform(0, 3), STONE, w.dice.uniform(-0.3, 0.3))


def leaves(w, places, many, out, colours=(IVY, LEAF), size=0.3, fruit=None, sag=0.3):
    """Leaves of something that climbs, about each of the places."""
    count = few(w, many, 2)
    size = size / math.sqrt(max(w.fine, 0.25)) ** 0.8
    for i in range(count):
        middle = V(places[i % len(places)], float)
        d = unit(w.dice.normal(size=3) + V([0, 0.15, 0]))
        at = middle + d * out * w.dice.uniform(0.4, 1.0)
        at[1] = max(at[1], 0.05)
        way = unit(d + V([0, -sag, 0]) + 0.5 * w.dice.normal(size=3))
        leaf(w, at, way, size * w.dice.uniform(0.7, 1.3), size * 0.34, mix(colours[0], colours[1], w.dice.random()), 0.3, 2)
        if fruit is not None and i % 5 == 0:
            w.ball(at + d * 0.05, size * 0.24, fruit, METAL, 5)


def blooms(w, at, out, many, high, colours, petals=True, thick=0.02, size=0.2):
    """Flowers on stalks, with a few leaves of grass between them."""
    for i in range(few(w, many, 2)):
        a, r = i * 2.4 + 0.3, out * math.sqrt((i + 0.4) / few(w, many, 2))
        foot = round_(a, at, r * 0.75)
        top = round_(a, at, r * 1.2, high * w.dice.uniform(0.75, 1.1))
        colour = colours[i % len(colours)]
        w.tube([foot, mix(foot, top, 0.5) + UP * 0.05, top], thick, IVY, CLOTH, 4)
        if petals and w.fine > 0.4:
            flower(w, top, unit(top - foot + V([0, 0.2, 0.25])), size, 5, rgb(250, 214, 60), colour)
        else:
            w.ball(top, (size * 0.8, size * 0.5), colour, CLOTH, 6)
        for s in (-1, 1):
            if (i + s) % 3:
                leaf(w, mix(foot, top, 0.3), unit(V([s * 0.6, 0.8, w.dice.uniform(-0.6, 0.6)])), high * 0.5, 0.05, LEAF, 0.4, 2)


def spikes(w, at, many, high, colour, out=0.3):
    """Flowers like foxglove: many small ones along the stalk."""
    for i in range(few(w, many, 1)):
        foot = round_(i * 2.4, at, out * 0.4)
        top = round_(i * 2.4, at, out, high * w.dice.uniform(0.75, 1.1))
        w.tube([foot, top], 0.02, IVY, CLOTH, 4)
        n = few(w, 9, 3)
        for k in range(n):
            t = 0.4 + 0.6 * k / n
            w.ball(round_(k * 2.4, mix(foot, top, t), 0.07 * (1.3 - t)), 0.1 * (1.35 - t) / max(w.fine, 0.3) ** 0.4, colour * w.dice.uniform(0.85, 1.15), CLOTH, 5)
        leaf(w, foot, unit(V([0.5, 0.7, 0.4])), high * 0.4, 0.07, LEAF, 0.5, 2)


def grass(w, at, many, out, high, colour=LEAF):
    for i in range(few(w, many, 2)):
        a = i * 2.4
        leaf(w, round_(a, at, out * 0.4 * w.dice.random()), unit(round_(a, (0, 1, 0), w.dice.uniform(0.2, 0.9))), high * w.dice.uniform(0.7, 1.2), 0.04 + 0.03 * high, colour * w.dice.uniform(0.8, 1.2), 0.3, 2)


def shaft(w, at, way, high, wide, thin, colour, flutes=11, broken=0.0, moss=None):
    """The round part of a column, with grooves; `broken`: how ragged its upper end is."""
    at, way = V(at, float), unit(way)
    a = unit(np.cross(way, [0.31, 0.17, 1.0] if abs(way[2]) < 0.9 else [1.0, 0.2, 0.1]))
    b = np.cross(way, a)
    grooves = w.fine > 0.6
    n = flutes * 4 if grooves else w.many(12, 6)
    angle = np.linspace(0, 2 * PI, n + 1)
    deep = 1 - 0.1 * np.tile([0, 0.75, 1, 0.75], flutes + 1)[:n + 1] if grooves else np.ones(n + 1)
    begin = w.dice.uniform(0, 40)
    ragged = broken * (noise(np.stack([np.cos(angle) * 1.6 + begin, np.sin(angle) * 1.6, angle * 0], 1), 3) - 0.35)
    ragged[-1] = ragged[0]
    out = np.cos(angle)[:, None] * a + np.sin(angle)[:, None] * b
    steps = [0.0, 0.33, 0.7, 1.0] if grooves else [0.0, 1.0]
    places, normals, uv, tint = [], [], [], []
    for t in steps:
        r = mix(wide, thin, t) * (1 + 0.03 * math.sin(t * PI))
        far = t * high + ragged * t
        places.append(at + way * far[:, None] + out * (r * deep)[:, None])
        side = np.gradient(deep) * 3.0
        side[0] = side[-1] = 0
        normals.append(out - np.cross(way, out) * side[:, None])
        uv += [(x * wide, y) for x, y in zip(angle, far)]
        shade = (0.72 + 0.28 * (deep - 0.9) / 0.1) if grooves else np.ones(n + 1)
        c = colour * shade[:, None]
        if moss is not None:
            c = mix(c, moss, np.clip((noise(places[-1] * 1.1 + begin, 6) - 0.45) * 4, 0, 1)[:, None] * 0.8)
        tint.append(c)
    k = len(steps)
    i = (np.arange(k - 1)[:, None] * (n + 1) + np.arange(n)).reshape(-1)
    triangles = np.concatenate([np.stack([i, i + n + 1, i + 1], 1), np.stack([i + 1, i + n + 1, i + n + 2], 1)])
    w.add(np.concatenate(places), np.concatenate(normals), uv, np.concatenate(tint), STONE, triangles)
    for rows, middle, normal in ((places[0], at, -way), (places[-1], at + way * (high + ragged.mean() * 0.8), way)):
        w.add(np.concatenate([[middle], rows]), [normal] * (n + 2), [(0, 0)] + [(x, y) for x, y in zip(np.cos(angle) * wide, np.sin(angle) * wide)],
              colour * 1.06, STONE, [[0, j + 1, j + 2] for j in range(n)])
    return at + way * high


def base(w, at, wide, high, colour, turn_=0.0):
    """The foot of a column: a slab and two rings."""
    at = V(at, float)
    w.block(at + UP * high * 0.22, (wide * 2.5, high * 0.44, wide * 2.5), colour, 0.02, turn_)
    w.turned(at + UP * high * 0.44, UP, [(0, wide * 1.18), (high * 0.14, wide * 1.24), (high * 0.28, wide * 1.12), (high * 0.34, wide * 1.02), (high * 0.44, wide * 1.12), (high * 0.56, wide * 1.0)], colour, STONE, 16)


def capital(w, at, wide, high, colour, scrolls=True, turn_=0.0):
    """The head of a column."""
    at = V(at, float)
    w.turned(at, UP, [(0, wide), (high * 0.1, wide * 1.1), (high * 0.18, wide), (high * 0.55, wide * 1.32), (high * 0.62, wide * 1.32)], colour, STONE, 16)
    if scrolls:
        c, s = math.cos(turn_), math.sin(turn_)
        for x in (-1, 1):
            for z in (-1, 1):
                p = V([x * wide * 1.15, 0, z * wide * 1.05])
                p = V([c * p[0] + s * p[2], high * 0.42, -s * p[0] + c * p[2]])
                w.turned(at + p, (s * z, 0, c * z), [(-0.1 * wide, high * 0.26), (0.2 * wide, high * 0.26), (0.2 * wide, high * 0.26), (0.2 * wide, high * 0.12), (0.3 * wide, high * 0.08), (0.3 * wide, 0)], colour, STONE, 10)
    w.block(at + UP * high * 0.8, (wide * 2.9, high * 0.36, wide * 2.9), colour, 0.02, turn_)
    return at + UP * high


def steps(w, at, wide, deep, high, many, colour, shrink=0.8, turn_=0.0):
    """Slabs that get smaller: what a monument stands on. Gives how high they are."""
    each = high / many
    for i in range(many):
        k = 1 - (1 - shrink) * i / max(many - 1, 1)
        w.block(V(at, float) + UP * each * (i + 0.5), (wide * k, each * 1.02, deep * k), colour * (0.92 + 0.08 * (i % 2)), 0.015, turn_)
    return at[1] + high


def pedestal(w, at, wide, deep, high, colour, panel=None):
    """A block with a foot and a rim, and a field on each side."""
    at = V(at, float)
    w.block(at + UP * high * 0.09, (wide * 1.24, high * 0.18, deep * 1.24), colour * 0.94, 0.015)
    w.block(at + UP * high * 0.24, (wide * 1.1, high * 0.12, deep * 1.1), colour, 0.015)
    w.block(at + UP * high * 0.55, (wide, high * 0.5, deep), colour, 0.01)
    w.block(at + UP * high * 0.86, (wide * 1.12, high * 0.12, deep * 1.12), colour, 0.015)
    w.block(at + UP * high * 0.96, (wide * 1.2, high * 0.09, deep * 1.2), colour * 1.04, 0.015)
    if w.fine > 0.4:
        for x, z, a, b in ((1, 0, 0.02, deep * 0.72), (-1, 0, 0.02, deep * 0.72), (0, 1, wide * 0.72, 0.02), (0, -1, wide * 0.72, 0.02)):
            c = colour * 0.72 if panel is None or z != 1 else panel
            w.block(at + V([x * wide * 0.5, high * 0.55, z * deep * 0.5]), (a + 0.02, high * 0.3, b + 0.02), c, 0.01, 0, METAL if panel is not None and z == 1 else STONE)
    return at[1] + high


STAND = {"hip": (0, 0.5, 0), "chest": (0, 0.72, 0), "head": (0, 0.92, 0.01), "ls": (0.13, 0.75, 0), "rs": (-0.13, 0.75, 0), "le": (0.2, 0.6, 0), "re": (-0.2, 0.6, 0), "lh": (0.2, 0.46, 0.06), "rh": (-0.2, 0.46, 0.06),
         "ll": (0.065, 0.49, 0), "rl": (-0.065, 0.49, 0), "lk": (0.08, 0.27, 0.02), "rk": (-0.08, 0.27, 0.02), "lf": (0.09, 0.03, 0), "rf": (-0.09, 0.03, 0)}


def figure(w, at, high, colour, turn_=0.0, cloth=None, hair=None, big=0.12, stout=1.0, toes=None, stuff=STONE, look=0.0, **pose):
    """Somebody out of stone, `high` when they stand; `pose` moves joints (as parts of the height). Tells where all are."""
    p = {k: V(pose.get(k, v), float) for k, v in STAND.items()}
    if "chest" in pose:
        for s in "lr":
            if f"{s}s" not in pose:
                p[f"{s}s"] = p["chest"] + V([0.13 if s == "l" else -0.13, 0.03, 0])
    c, s = math.cos(turn_), math.sin(turn_)
    here = lambda q: V(at, float) + V([c * q[0] + s * q[2], q[1], -s * q[0] + c * q[2]]) * high  # noqa: E731
    cloth, hair = colour if cloth is None else cloth, colour * 0.9 if hair is None else hair
    body = [p["hip"] - (p["chest"] - p["hip"]) * 0.12, p["hip"], mix(p["hip"], p["chest"], 0.5), p["chest"], p["chest"] + (p["head"] - p["chest"]) * 0.42, p["head"]]
    line, r = smooth([here(q) for q in body], [high * k * stout for k in (0.085, 0.105, 0.092, 0.118, 0.05, 0.045)], 3 if w.fine > 0.6 else 1)
    w.tube(line, r, cloth, stuff, 11)
    for a in "lr":
        line, r = smooth([here(q) for q in (p[f"{a}s"], mix(p[f"{a}s"], p[f"{a}e"], 0.45), p[f"{a}e"], mix(p[f"{a}e"], p[f"{a}h"], 0.4), p[f"{a}h"])], [high * k * stout for k in (0.052, 0.05, 0.036, 0.04, 0.027)], 2 if w.fine > 0.6 else 1)
        w.tube(line, r, colour, stuff, 8)
        w.ball(here(p[f"{a}s"]), high * 0.054 * stout, cloth, stuff, 8)
        w.ball(here(p[f"{a}h"]), high * 0.04, colour, stuff, 7)
        line, r = smooth([here(q) for q in (p[f"{a}l"], mix(p[f"{a}l"], p[f"{a}k"], 0.5), p[f"{a}k"], mix(p[f"{a}k"], p[f"{a}f"], 0.35), p[f"{a}f"])], [high * k * stout for k in (0.075, 0.066, 0.048, 0.05, 0.03)], 2 if w.fine > 0.6 else 1)
        w.tube(line, r, colour, stuff, 8)
        way = unit(V((toes or {}).get(a, (0, 0, 1)), float))
        w.tube([here(p[f"{a}f"] - way * 0.025), here(p[f"{a}f"] + way * 0.035), here(p[f"{a}f"] + way * 0.095)], [high * 0.034, high * 0.034, high * 0.022], colour, stuff, 7)
    top = here(p["head"])
    face = V([math.sin(turn_ + look), 0, math.cos(turn_ + look)])
    side = V([face[2], 0, -face[0]])
    r = high * big
    w.ball(top, (r * 0.92, r * 1.08), colour, stuff, 14)
    w.ball(top - face * r * 0.14 + UP * r * 0.12, (r * 0.98, r * 1.06), hair, stuff, 12, UP, True)
    w.ball(top - face * r * 0.3, (r * 0.86, r * 0.96), hair, stuff, 10)
    if w.fine > 0.4:
        w.ball(top + face * r * 0.95 - UP * r * 0.08, r * 0.2, colour, stuff, 6)
        for a in (-1, 1):
            w.ball(top + face * r * 0.86 + side * a * r * 0.34 + UP * r * 0.16, r * 0.1, colour * 0.45, stuff, 5)
            w.ball(top + side * a * r * 0.92, r * 0.18, colour, stuff, 5)
        w.tube([top + face * r * 0.82 + side * x * r * 0.26 - UP * r * (0.46 + 0.06 * (x == 0)) for x in (-1, 0, 1)], r * 0.05, colour * 0.6, stuff, 4)
    return {k: here(q) for k, q in p.items()} | {"face": face, "side": side, "r": r}


def helmet(w, who, colour, crest=None, horns=None):
    top, r, face, side = who["head"], who["r"], who["face"], who["side"]
    w.ball(top + UP * r * 0.15, (r * 1.1, r * 1.05), colour, METAL, 12, UP, True)
    w.ring(top + UP * r * 0.15, UP, r * 1.1, r * 0.09, colour * 0.9, METAL, 14, 5)
    if crest is not None:
        line = [top + face * math.sin(a) * r * 1.2 + UP * (r * 0.1 + math.cos(a) * r * 1.45) for a in np.linspace(0.9, -2.0, 7)]
        for a, b in zip(line, line[1:]):
            w.beam(a, b, r * 0.2, r * 0.42, crest, CLOTH, unit((a + b) / 2 - top))
    if horns is not None:
        for s in (-1, 1):
            q = top + UP * r * 0.4 + side * s * r * 0.9
            w.tube([q, q + side * s * r * 0.5 + UP * r * 0.15, q + side * s * r * 0.75 + UP * r * 0.7], [r * 0.2, r * 0.15, r * 0.02], horns, STONE, 6)


def beard(w, who, colour, long=1.0):
    top, r, face = who["head"], who["r"], who["face"]
    w.tube([top + face * r * 0.6 - UP * r * 0.45, top + face * r * 0.75 - UP * r * (0.6 + 0.6 * long), top + face * r * 0.62 - UP * r * (0.7 + 1.2 * long)], [r * 0.55, r * 0.4, r * 0.05], colour, STONE, 7)


def shield(w, at, way, wide, colour, rim, boss=None):
    way = unit(way)
    w.turned(V(at, float) - way * 0.02, way, [(0, 0), (0, wide), (0, wide), (wide * 0.12, wide), (wide * 0.12, wide * 0.88), (wide * 0.12, wide * 0.88, colour), (wide * 0.2, wide * 0.4, colour), (wide * 0.22, 0, colour)], rim, WOOD, 14)
    w.ball(V(at, float) + way * wide * 0.17, (wide * 0.24, wide * 0.2), rim if boss is None else boss, METAL, 8, way, True)


def horse(w, at, size, colour, mane, turn_=0.0, lifts=True, head=0.0, stuff=STONE):
    """A horse with its head to +z, 1.0 high at the back for `size` 1. Tells a function that places something on it."""
    c, s = math.cos(turn_), math.sin(turn_)
    here = lambda *q: V(at, float) + V([c * q[0] + s * q[2], q[1], -s * q[0] + c * q[2]]) * size  # noqa: E731
    k = 3 if w.fine > 0.6 else 1

    def limb(points, radii, colour, sides=9):
        line, r = smooth([here(*q) for q in points], [size * x for x in radii], k)
        w.tube(line, r, colour, stuff, sides)

    limb([(0, 0.84, -0.6), (0, 0.86, -0.42), (0, 0.8, -0.1), (0, 0.83, 0.22), (0, 0.86, 0.42)], [0.1, 0.225, 0.205, 0.225, 0.13], colour, 12)
    limb([(0, 0.86, 0.3), (0, 1.08, 0.48), (0, 1.28 - head * 0.1, 0.58), (0, 1.4 - head * 0.2, 0.62)], [0.2, 0.15, 0.105, 0.09], colour)
    limb([(0, 1.42 - head * 0.2, 0.56), (0, 1.36 - head * 0.25, 0.72), (0, 1.24 - head * 0.3, 0.9), (0, 1.19 - head * 0.3, 0.97)], [0.1, 0.105, 0.07, 0.05], colour)
    legs = [(0.13, 0.32, [(0, 0), (0.08, 0.3), (0.02, 0.42)] if lifts else [(0, 0), (0, 0), (0, 0)]), (-0.13, 0.32, [(0, 0)] * 3), (0.13, -0.46, [(0, 0)] * 3), (-0.13, -0.46, [(0, 0), (0, 0.02), (0, 0.08)])]
    for i, (x, z, ((_, _), (dy, dz), (hy, hz))) in enumerate(legs):
        back = -0.09 if i > 1 else 0.02
        knee = (x, 0.46 + dy * 2, z + back + dz * 0.8)
        foot = (x, 0.09 + hy * 9, z + hz * 0.45)
        limb([(x * 0.9, 0.78, z), (x, 0.62, z + 0.02 + dz * 0.4), knee, tuple(mix(V(knee), V(foot), 0.6)), foot], [0.12, 0.1, 0.06, 0.045, 0.05], colour, 7)
        w.turned(here(*foot) - UP * 0.09 * size, UP, [(0, 0), (0, 0.075 * size), (0, 0.075 * size), (0.1 * size, 0.05 * size)], mane, stuff, 7)
    limb([(0, 0.95, -0.6), (0, 0.98, -0.76), (0, 0.7, -0.88), (0, 0.42, -0.86)], [0.04, 0.075, 0.08, 0.02], mane, 6)
    for i in range(few(w, 9, 4)):
        t = i / max(few(w, 9, 4) - 1, 1)
        q = here(0, 1.02 + 0.44 * t - head * 0.2 * t, 0.24 + 0.27 * t)
        w.ball(q, (0.05 * size, 0.1 * size), mane, stuff, 6, unit(here(0, 1, 0.5) - here(0, 0, 0) - V([0, 1.2 * size, 0])))
    for a in (-1, 1):
        w.turned(here(0.055 * a, 1.46 - head * 0.2, 0.56), unit(V([0.2 * a, 1, 0])), [(0, 0.035 * size), (0.13 * size, 0)], colour, stuff, 5)
        if w.fine > 0.4:
            w.ball(here(0.085 * a, 1.36 - head * 0.24, 0.72), 0.02 * size, colour * 0.3, METAL, 5)
    return here


def pool(w, at, radius, colour=WATER, sides=20, oval=1.0):
    """Water that lies still."""
    n = w.many(sides, 7)
    a = np.linspace(0, 2 * PI, n, endpoint=False)
    rim = V([[math.sin(x) * radius * oval, 0, math.cos(x) * radius] for x in a])
    inner = rim * 0.55
    places = np.concatenate([[V([0.0, 0, 0])], inner, rim]) + V(at, float)
    tint = np.concatenate([[colour * 1.25], [colour * 1.1] * n, [colour * 0.7] * n]) * (0.9 + 0.2 * noise(places * 2.3, 3))[:, None]
    j = np.arange(n)
    k = (j + 1) % n
    triangles = np.concatenate([np.stack([j * 0, j + 1, k + 1], 1), np.stack([j + 1, j + 1 + n, k + 1], 1), np.stack([k + 1, j + 1 + n, k + 1 + n], 1)])
    w.add(places, [UP] * len(places), places[:, [0, 2]], tint, METAL, triangles)


def lilies(w, at, out, many):
    for i in range(few(w, many, 2)):
        q = round_(i * 2.4 + 1, at, out * math.sqrt((i + 0.6) / few(w, many, 2)), 0.02)
        w.turned(q, UP, [(0, 0.2), (0.015, 0.0)], LEAF * w.dice.uniform(0.8, 1.2), CLOTH, 8, 0, 0.9)
        if i % 3 == 0:
            flower(w, q + UP * 0.06, UP, 0.14, 6, rgb(250, 214, 60), (WHITE, PINK)[i % 2])


def pot(w, at, high, wide, colour, bands=(), sides=16, earth=EARTH):
    """A round pot; `bands`: from, to (as parts of the height) and colour."""
    side = [(0.0, 0.55), (0.12, 0.62), (0.4, 0.98), (0.55, 1.0), (0.78, 0.8), (0.88, 0.7), (0.94, 0.84), (1.0, 0.86)]
    rows = [(0, 0, colour)]
    heights = sorted({h for h, _ in side} | {x for a, b, _ in bands for x in (a, a + 1e-4, b, b + 1e-4)})
    for h in heights:
        r = float(np.interp(h, [a for a, _ in side], [b for _, b in side]))
        c = next((c for a, b, c in bands if a < h <= b + 5e-5), colour)
        rows.append((h * high, r * wide, c))
    rows += [(high, 0.86 * wide, colour), (high, 0.7 * wide, colour), (high, 0.7 * wide, colour), (high * 0.92, 0.66 * wide, earth), (high * 0.92, 0, earth)]
    w.turned(at, UP, rows, colour, STONE, sides)


def bowl(w, at, wide, high, colour, inside=None):
    inside = colour * 0.6 if inside is None else inside
    w.turned(at, UP, [(0, 0), (0, wide * 0.25), (high * 0.3, wide * 0.72), (high, wide), (high, wide), (high, wide * 0.9), (high, wide * 0.9), (high * 0.55, wide * 0.6, inside), (high * 0.45, 0, inside)], colour, METAL, 14)


def about_middle(shape, about):
    """Turned about the middle."""
    c, s = math.cos(about), math.sin(about)
    turn_ = V([[c, 0, -s], [0, 1, 0], [s, 0, c]])
    for name in ("places", "normals"):
        setattr(shape, name, getattr(shape, name) @ turn_)


def write(all_, turned=None):
    """Each of `all_`: name and what builds it. `turned`: how far round it stands (0: its front to +z)."""
    folder, *wanted = sys.argv[sys.argv.index("--") + 1:]
    pictures = {"grain": glb.png(glb.half(grain())), "dress": glb.png(dress())}
    for number, (name, build) in enumerate(all_.items()):
        if wanted and name not in wanted:
            continue
        file, sizes, materials, parts = glb.File(), [], None, []
        about = (turned or {}).get(name, 0.0)
        for level, fine in (("near", 1.0), ("mid", 0.42), ("far", 0.1)):
            w = Work(fine, number + 1)
            w.fires = []
            build(w)
            done = w.open()
            for shape in done.values():
                if len(shape.triangles):
                    about_middle(shape, about)
            parts.append((level, done))
            sizes.append(sum(len(s.triangles) for s in done.values()))
            if level == "near":
                rows = np.concatenate([s.places for s in done.values() if len(s.triangles)])
                c, s = math.cos(about), math.sin(about)
                fires = [tuple(float(round(x, 2)) for x in (c * x + s * z, y, -s * x + c * z)) for x, y, z in w.fires]
        dyed = any(len(done[True].triangles) for _, done in parts)
        materials = looks(file, {k: p for k, p in pictures.items() if k == "grain" or dyed})
        for level, done in parts:
            file.mesh(f"0.{level}", [(materials[own], shape) for own, shape in done.items() if len(shape.triangles)])
        path = Path(folder) / "things" / f"{name}.glb"
        path.parent.mkdir(parents=True, exist_ok=True)
        file.save(path)
        low, high = rows.min(0), rows.max(0)
        print(f"{name}: {sizes} triangles, {path.stat().st_size // 1024} kB, x {low[0]:.1f}..{high[0]:.1f} y {low[1]:.1f}..{high[1]:.1f} z {low[2]:.1f}..{high[2]:.1f}" + (f" fires {fires}" if w.fires else ""))
