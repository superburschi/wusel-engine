# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes the small things for `wild.rs`: high grass, reeds, mushrooms, flowers, water lilies, fallen branches and leaves.
Each blade and each petal has its own triangles, so nothing is flat from close by. A person beside them is 1.9 high.
PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python plants.py -- FOLDER [names…]"""
import os
import sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from trees import UP, File, Shape, mix, turned, unit, write  # noqa: E402


def rgb(*c):
    """A colour of the screen as light, as the colours of corners are."""
    return (np.array(c, float) / 255) ** 2.2


class Things:
    """Shapes in plain colours for one material that sways and one that doesn't."""

    def __init__(self):
        self.soft, self.hard = Shape(), Shape()

    def blade(self, start, way, long, wide, bend, low, high, steps=5, fold=0.25):
        """A leaf of grass: it goes out into `way`, bends down by `bend` and gets narrow; darker at its root."""
        side = unit(np.cross(way, UP) + 1e-6)
        t = np.linspace(0, 1, steps + 1)[:, None]
        flat = unit(np.array([way[0], 0, way[2]]) + 1e-6)
        points = start + way * long * t + flat * bend * long * 0.35 * t ** 2 - UP * bend * long * 0.55 * t ** 2.2
        along = unit(np.gradient(points, axis=0))
        normal = unit(np.cross(side, along))
        normal *= np.sign(normal[:, 1:2] + 1e-6)
        half = wide / 2 * np.where(t < 0.35, mix(0.7, 1, t / 0.35), 1 - np.clip((t - 0.35) / 0.65, 0, 1) ** 1.7) + 0.002
        rows = [points - side * half, points - normal * half * fold * 2, points + side * half]
        normals = [unit(normal - side * 0.5), normal, unit(normal + side * 0.5)]
        n = steps + 1
        colour = np.concatenate([mix(low, high, t ** 0.8), np.ones((n, 1))], 1)
        light = [0.86, 1.0, 1.12]
        i = np.arange(steps)[:, None]
        quads = np.concatenate([np.concatenate([i + k * n, i + 1 + k * n, i + (k + 1) * n], 1) for k in range(2)]
                               + [np.concatenate([i + 1 + k * n, i + 1 + (k + 1) * n, i + (k + 1) * n], 1) for k in range(2)])
        sway = np.concatenate([np.clip(points[:, 1:2], 0, 2) ** 1.4 * 0.04, np.zeros((n, 1))], 1)
        self.soft.add(np.concatenate(rows), np.concatenate(normals), np.zeros((3 * n, 2)), np.concatenate([sway] * 3),
                      np.concatenate([np.clip(colour * [k, k, k, 1], 0, 1) for k in light]), quads)

    def round(self, shape, at, profile, colour, sides=12, way=UP, squash=1.0):
        """Something round: `profile` has (height, radius, brightness) from below."""
        way = unit(way)
        a = unit(np.cross(way, [0.3, 0.1, 1]))
        b = np.cross(way, a)
        angles = np.linspace(0, 2 * np.pi, sides + 1)
        out = np.cos(angles)[:, None] * a + np.sin(angles)[:, None] * b
        profile = np.array(profile, float)
        high, wide = profile[:, 0], profile[:, 1]
        places = np.asarray(at) + high[:, None, None] * way + wide[:, None, None] * out
        dh, dw = np.gradient(high), np.gradient(wide)
        normals = unit(out[None] * dh[:, None, None] - way * dw[:, None, None])
        k = len(profile)
        n = sides + 1
        i = (np.arange(k - 1)[:, None] * n + np.arange(sides)).reshape(-1)
        triangles = np.concatenate([np.stack([i, i + n, i + 1], 1), np.stack([i + 1, i + n, i + n + 1], 1)])
        if np.cross(b, a) @ way < 0:
            triangles = triangles[:, ::-1]
        colours = np.asarray(colour) if np.ndim(colour) == 2 else np.repeat([colour], k, 0)
        colours = np.repeat(np.clip(colours * profile[:, 2:3], 0, 1), n, 0)
        colours = np.concatenate([colours, np.ones((len(colours), 1))], 1)
        places, normals = places.reshape(-1, 3), normals.reshape(-1, 3)
        sway = np.stack([np.clip(places[:, 1], 0, 2) ** 1.4 * (0.03 if shape is self.soft else 0), np.zeros(len(places))], 1)
        shape.add(places, normals, np.zeros((len(places), 2)), sway, colours, triangles)

    def petals(self, at, way, size, colour, heart, count=5, cup=0.25):
        """A flower that looks into `way`."""
        way = unit(way)
        a = unit(np.cross(way, [0.2, 0.3, 1]))
        b = np.cross(way, a)
        for i in range(count):
            w = i * 2 * np.pi / count
            out = np.cos(w) * a + np.sin(w) * b
            side = np.cross(way, out)
            r = size
            places = np.array([at, at + out * r * 0.55 + side * r * 0.32 + way * r * cup * 0.5, at + out * r + way * r * cup,
                               at + out * r * 0.55 - side * r * 0.32 + way * r * cup * 0.5])
            normals = unit(np.array([way, way + side * 0.4, way - out * 0.3, way - side * 0.4]))
            c = np.concatenate([np.array([colour * 0.62, colour, np.clip(colour * 1.2, 0, 1), colour * 0.85]), np.ones((4, 1))], 1)
            self.soft.add(places, normals, np.zeros((4, 2)), np.full((4, 2), [0.03, 0]), c, [[0, 1, 2], [0, 2, 3]])
        self.round(self.soft, at, [(0, size * 0.2, 0.9), (size * 0.14, size * 0.14, 1.1), (size * 0.17, 0.0, 1.2)], heart, 6, way)

    def mesh(self, file, name, looks):
        parts = [(look, s.done()) for look, s in zip(looks, (self.soft, self.hard))]
        for _, s in parts:
            # The front of each triangle is where its normals point
            if len(s.triangles):
                one, two, three = (np.asarray(s.places)[s.triangles[:, k]] for k in range(3))
                normal = np.asarray(s.normals)[s.triangles].sum(1)
                wrong = np.einsum("ij,ij->i", np.cross(two - one, three - one), normal) < 0
                s.triangles[wrong] = s.triangles[wrong][:, ::-1]
        parts = [(look, s) for look, s in parts if len(s.triangles)]
        file.mesh(name, parts)
        print(f"  {name}: {sum(len(s.triangles) for _, s in parts)} triangles")


def looks(file):
    plain = {"baseColorFactor": [1, 1, 1, 1], "roughnessFactor": 0.75, "metallicFactor": 0}
    file.json["extensionsUsed"] = ["KHR_materials_diffuse_transmission"]
    through = {"KHR_materials_diffuse_transmission": {"diffuseTransmissionFactor": 0.4}}
    return [file.add("materials", {"name": "plant", "doubleSided": True, "extras": {"sway": 1.0}, "extensions": through, "pbrMetallicRoughness": plain}),
            file.add("materials", {"name": "firm", "doubleSided": True, "pbrMetallicRoughness": plain})]


def plant(name, seed, variants, grow):
    """`grow(things, r, part, v)`: `part` of its blades, for the three distances."""
    def make():
        file = File()
        look = looks(file)
        for v in range(variants):
            for level, part in (("near", 1.0), ("mid", 0.5), ("far", 0.22)):
                things = Things()
                grow(things, np.random.default_rng(seed * 100 + v), part, v)
                things.mesh(file, f"{v}.{level}", look)
        return file
    return name, make


GRASS = [(rgb(30, 80, 6), rgb(168, 204, 34)), (rgb(16, 66, 8), rgb(96, 172, 28)), (rgb(24, 80, 10), rgb(120, 190, 40)),
         (rgb(60, 90, 10), rgb(202, 200, 60))]


def clump(t, r, part, v, count=120, reach=1.0, long=(1.0, 1.9), wide=0.075, colours=None):
    low, high = colours or GRASS[v % len(GRASS)]
    for i in range(int(count * part)):
        a, far = r.uniform(0, 6.3), np.sqrt(r.random())
        rise = mix(1.45, 0.6, far) + r.normal(0, 0.1)
        start = np.array([np.cos(a) * far * reach * 0.55, -0.03, np.sin(a) * far * reach * 0.55])
        light = r.uniform(0.75, 1.15)
        t.blade(start, turned(a + r.normal(0, 0.4), rise), r.uniform(*long) * mix(1.0, 0.75, far), wide * r.uniform(0.8, 1.3) / part ** 0.6,
                r.uniform(0.2, 0.9), low * light, np.clip(high * light, 0, 1), 5 if part > 0.6 else 3)


def fern(t, r, part, v):
    """Broad leaves out of one place."""
    colours = [(rgb(10, 70, 12), rgb(70, 170, 40)), (rgb(10, 74, 14), rgb(92, 186, 48)), (rgb(50, 80, 8), rgb(170, 190, 50))][v % 3]
    clump(t, r, part, v, 34, 0.45, (0.8, 1.35), 0.2, colours)


def reed(t, r, part, v):
    clump(t, r, part, v, 46, 0.7, (1.5, 2.5), 0.085, (rgb(26, 76, 14), rgb(140, 170, 52)))
    for i in range(3 + v):
        a, far = r.uniform(0, 6.3), r.uniform(0.05, 0.5)
        at = np.array([np.cos(a) * far, 0, np.sin(a) * far])
        way = unit(UP + r.normal(0, 0.07, 3))
        high = r.uniform(2.0, 2.9)
        sides = 8 if part > 0.6 else 5
        t.round(t.soft, at, [(0, 0.03, 0.7), (high, 0.022, 1)], rgb(130, 140, 50), 5, way)
        top = at + way * high
        t.round(t.soft, top, [(-0.02, 0.03, 0.7), (0.05, 0.085, 0.85), (0.3, 0.095, 1.0), (0.52, 0.08, 1.05), (0.58, 0.02, 1.1), (0.78, 0.008, 1.2)],
                 rgb(120, 66, 26), sides, way)


def cap(t, r, at, size, colour, dots, way, fine, flat=0.62):
    """A mushroom."""
    sides = 20 if fine else 9
    stem = rgb(240, 230, 204)
    high = size * 1.05
    t.round(t.hard, at, [(-0.05, size * 0.24, 0.55), (size * 0.12, size * 0.2, 0.75), (high * 0.55, size * 0.14, 0.95), (high, size * 0.15, 0.6)], stem, sides, way)
    if fine:
        t.round(t.hard, at + way * high * 0.72, [(0.0, size * 0.27, 0.8), (size * 0.07, size * 0.15, 1.05)], stem, sides, way)
    top = at + way * high * 0.82
    a = np.linspace(0, np.pi / 2, 9 if fine else 5)
    profile = [(size * 0.12, size * 0.16, 0.55), (0.0, size * 0.62, 0.5)] + [(size * flat * np.sin(k), size * 0.68 * np.cos(k), mix(0.8, 1.1, k / 1.6)) for k in a]
    under = [rgb(226, 206, 170)] * 2 + [colour] * len(a)
    t.round(t.hard, top, profile, np.array(under), sides, way)
    if dots is None:
        return
    x = unit(np.cross(way, [0.3, 0.1, 1]))
    z = np.cross(way, x)
    for i in range(22 if fine else 9):
        k = np.arcsin(np.clip(0.12 + 0.86 * (i + 0.5) / (22 if fine else 9), 0, 1))
        w = i * 2.399 + r.normal(0, 0.15)
        out = np.cos(w) * x + np.sin(w) * z
        place = top + way * size * flat * np.sin(k) + out * size * 0.68 * np.cos(k)
        normal = unit(way * np.sin(k) / flat + out * np.cos(k) / 0.68)
        d = size * r.uniform(0.05, 0.1) * (1 if fine else 1.4)
        t.round(t.hard, place - normal * d * 0.12, [(0, d, 0.9), (d * 0.4, d * 0.75, 1), (d * 0.52, 0.0, 1.05)], dots, 7 if fine else 5, normal)


def mushrooms(sizes, colours, dots, reach=0.8, flat=0.62):
    def grow(t, r, part, v):
        angle = r.uniform(0, 6.3)
        for i, size in enumerate(sizes[v % len(sizes)]):
            angle += 2.3 + r.normal(0, 0.3)
            far = 0 if i == 0 else reach * r.uniform(0.75, 1.2)
            at = np.array([np.cos(angle) * far, 0, np.sin(angle) * far])
            cap(t, r, at, size * r.uniform(0.9, 1.1), colours[(i + v) % len(colours)], dots, unit(UP + r.normal(0, 0.1, 3)), part > 0.6, flat)
    return grow


def ring(t, r, part, v):
    """Of mushrooms."""
    for i in range(15):
        a = i / 15 * 6.283 + r.normal(0, 0.06)
        far = 1.9 * r.uniform(0.94, 1.06)
        cap(t, r, np.array([np.cos(a) * far, 0, np.sin(a) * far]), r.uniform(0.28, 0.5), rgb(168, 104, 52), None, unit(UP + r.normal(0, 0.1, 3)), part > 0.6)


def flowers(colours, count=30, high=(0.7, 1.35), size=0.25, reach=1.2, heart=rgb(250, 214, 60)):
    def grow(t, r, part, v):
        n = max(int(count * mix(part, 1, 0.45)), 6)
        for i in range(n):
            a, far = r.uniform(0, 6.3), np.sqrt(r.random()) * reach
            at = np.array([np.cos(a) * far, -0.02, np.sin(a) * far * 0.8])
            way = unit(UP + turned(a, 0) * r.uniform(0.0, 0.35) + r.normal(0, 0.1, 3))
            tall = r.uniform(*high)
            if part > 0.3:
                t.round(t.soft, at, [(0, 0.016, 0.7), (tall, 0.012, 1)], rgb(50, 120, 30), 4, way)
            colour = colours[(i + v) % len(colours)]
            top = at + way * tall
            for k in range(3 if part > 0.6 else 1):
                where = top - way * k * size * 0.9 + (turned(r.uniform(0, 6.3), 0) * size * 0.8 if k else 0)
                t.petals(where, unit(way + turned(r.uniform(0, 6.3), 0.2) * 0.7), size * r.uniform(0.8, 1.2) / mix(part, 1, 0.6) ** 0.5, colour, heart)
        clump(t, r, part, v, 40, reach * 1.5, (0.4, 0.75), 0.075, (rgb(16, 70, 14), rgb(80, 160, 40)))
    return grow


def lily(t, r, part, v):
    for i in range(6):
        a, far = i * 2.399 + r.normal(0, 0.2), 0.95 * np.sqrt(i / 6)
        at = np.array([np.cos(a) * far, 0.03, np.sin(a) * far])
        size = r.uniform(0.32, 0.5)
        n = 14
        w = np.linspace(0.18, 2 * np.pi - 0.18, n) + a
        edge = at + np.stack([np.cos(w) * size, np.full(n, 0.02), np.sin(w) * size], 1)
        low, high = rgb(18, 104, 40), rgb(94, 184, 60)
        colour = np.concatenate([np.array([low, *np.where((np.arange(n) % 2)[:, None], low * 1.2, high)]), np.ones((n + 1, 1))], 1)
        t.hard.add(np.concatenate([[at], edge]), np.repeat([UP], n + 1, 0), np.zeros((n + 1, 2)), np.zeros((n + 1, 2)), colour,
                   [[0, k + 2, k + 1] for k in range(n - 1)])
    for i in range(1 + v):
        a = r.uniform(0, 6.3)
        at = np.array([np.cos(a) * 0.4, 0.08, np.sin(a) * 0.4])
        for count, size, cup in ((8, 0.3, 0.45), (6, 0.22, 1.1)):
            t.petals(at, UP, size, rgb(250, 214, 232) if v else rgb(252, 250, 240), rgb(250, 200, 50), count, cup)


def branch(t, r, part, v):
    wood = [rgb(120, 78, 40), rgb(92, 66, 42)][v % 2]

    def stick(a, b, thick, sides):
        way = b - a
        long = np.linalg.norm(way)
        t.round(t.hard, a, [(0, 0.0, 0.8), (0.0, thick, 0.85), (long * 0.5, thick * 0.8, 1.0), (long, thick * 0.4, 1.1), (long, 0.0, 1.1)], wood, sides, way)
    a = r.uniform(0, 6.3)
    ends = [np.array([np.cos(a), 0.05, np.sin(a)]) * [1.1, 1, 1.1], np.array([0.1, 0.12, 0.05]), np.array([-np.cos(a + 0.3) * 1.2, 0.08, -np.sin(a + 0.3) * 1.2])]
    stick(ends[0], ends[1], 0.13, 8)
    stick(ends[1], ends[2], 0.1, 8)
    for i in range(5):
        start = mix(ends[1], ends[2], i / 5) if i % 2 else mix(ends[0], ends[1], 0.4 + i / 10)
        stick(start, start + turned(a + r.uniform(0.6, 2.4) * (1 if i % 2 else -1), r.uniform(0.1, 0.6)) * r.uniform(0.4, 0.8), 0.05, 5)


def stump(t, r, part, v):
    bark, wood = rgb(134, 74, 36), rgb(226, 178, 108)
    high = r.uniform(0.5, 0.8)
    way = unit(UP + r.normal(0, 0.06, 3))
    t.round(t.hard, [0, 0, 0], [(-0.1, 0.62, 0.5), (0.08, 0.5, 0.7), (high * 0.6, 0.4, 1.0), (high, 0.42, 1.1)], bark, 16, way)
    t.round(t.hard, way * high, [(0, 0.42, 0.75), (0.015, 0.36, 1.0), (0.02, 0.2, 0.9), (0.02, 0.19, 1.05), (0.02, 0, 0.85)], wood, 16, way)
    for i in range(5):
        a = i * 1.257 + r.normal(0, 0.2)
        t.round(t.hard, np.array([np.cos(a), 0.3, np.sin(a)]) * [0.32, 0.6, 0.32], [(0, 0.17, 0.9), (0.45, 0.11, 0.8), (0.95, 0.02, 0.6)], bark, 7,
                 turned(a, -0.32))


def leaves(t, r, part, v):
    """Fallen ones."""
    for i in range(int(60 * part)):
        a, far = r.uniform(0, 6.3), np.sqrt(r.random()) * 1.4
        colour = [rgb(176, 92, 24), rgb(214, 148, 40), rgb(128, 62, 22), rgb(150, 130, 40)][r.integers(4)]
        start = np.array([np.cos(a) * far, r.uniform(0.02, 0.09), np.sin(a) * far])
        t.blade(start, turned(r.uniform(0, 6.3), r.uniform(-0.05, 0.3)), 0.3, 0.17, 0.1, colour * 0.8, colour, 2)


def wheat(t, r, part, v):
    """A field, `v` from young to ripe: straw in rows, ears on it."""
    young, ripe = (rgb(70, 150, 20), rgb(140, 200, 40)), (rgb(190, 120, 16), rgb(255, 214, 70))
    grown = [0.35, 0.6, 0.85, 1.0][v]
    gold = max(0.0, grown * 1.6 - 0.6)
    low, high = (np.array(young[k]) * (1 - gold) + np.array(ripe[k]) * gold for k in (0, 1))
    for i in range(int(900 * part)):
        a, far = r.uniform(0, 6.3), np.sqrt(r.random()) * (1 + 0.08 * np.sin(5 * i))
        x, z = np.cos(a) * far * 2.9, np.sin(a) * far * 2.1
        z = round(z / 0.3) * 0.3 + r.normal(0, 0.045)
        light = r.uniform(0.78, 1.12)
        long = 1.25 * grown * r.uniform(0.85, 1.15) * (1 - 0.25 * far ** 4)
        way = turned(r.uniform(0, 6.3), r.uniform(1.25, 1.5))
        start = np.array([x, -0.03, z])
        t.blade(start, way, long, 0.055 / part ** 0.6, r.uniform(0.1, 0.4), low * light, np.clip(high * light, 0, 1), 4 if part > 0.6 else 3)
        if v > 1 and i % (2 if part > 0.6 else 3) == 0:
            top = start + way * long * 0.93
            t.round(t.soft, top, [(-0.02, 0.02, 0.8), (0.12, 0.062, 1.0), (0.3, 0.012, 1.1)], np.clip(high * light, 0, 1), 4, way)


def stubble(t, r, part, v):
    """A tuft of what is left of a field: short. 0: weeds and flowers of the corn are already between it; 1: straw alone."""
    for i in range(int([84, 60][v] * part)):
        a, far = r.uniform(0, 6.3), np.sqrt(r.random()) * (1 + 0.08 * np.sin(5 * i))
        x, z = np.cos(a) * far * 0.85, np.sin(a) * far * 0.85
        straw = v == 1 or i % 3 == 0
        low, high = (rgb(150, 100, 24), rgb(246, 210, 90)) if straw else (rgb(20, 76, 12), rgb(96, 168, 40))
        light = r.uniform(0.75, 1.15)
        t.blade(np.array([x, -0.03, z]), turned(r.uniform(0, 6.3), r.uniform(0.8, 1.5)), r.uniform(0.22, 0.4) * (1 if straw else 1.35),
                0.075 / part ** 0.6, 0.15 if straw else 0.7, low * light, np.clip(high * light, 0, 1), 2)
        if v == 0 and i % 14 == 0:
            t.petals(np.array([x, r.uniform(0.28, 0.4), z]), unit(UP + r.normal(0, 0.3, 3)), 0.13, rgb(226, 60, 30) if i % 28 else rgb(250, 200, 60), rgb(90, 30, 20), 4)


def vines(t, r, part, v):
    """Vines on sticks in two rows."""
    grown = [0.4, 0.65, 0.85, 1.0][v]
    for row in (-0.75, 0.75):
        for k in range(5):
            at = np.array([(k - 2) * 1.05 + r.normal(0, 0.05), 0, row + r.normal(0, 0.05)])
            t.round(t.soft, at, [(-0.05, 0.06, 0.7), (1.75, 0.045, 1.0)], rgb(130, 84, 36), 5, UP)
            for i in range(int(46 * part * grown)):
                a, up = r.uniform(0, 6.3), r.uniform(0.3, 1.7 * grown + 0.15)
                start = at + np.array([np.cos(a) * 0.12, up, np.sin(a) * 0.12])
                light = r.uniform(0.7, 1.2)
                t.blade(start, turned(a, r.uniform(-0.3, 0.7)), r.uniform(0.35, 0.62), 0.26 / part ** 0.5, 0.8,
                        rgb(24, 84, 10) * np.float64(light), np.clip(rgb(96, 170, 34) * np.float64(light), 0, 1), 3)
            if v > 1:
                for i in range(5 if part > 0.6 else 3):
                    a = r.uniform(0, 6.3)
                    hang = at + np.array([np.cos(a) * 0.3, r.uniform(0.55, 1.3), np.sin(a) * 0.3])
                    t.round(t.soft, hang, [(-0.34, 0.02, 0.8), (-0.18, 0.09, 0.95), (0.0, 0.12, 1.1), (0.08, 0.03, 1.2)], rgb(96, 24, 150), 6, UP)


def vine(t, r, part, v):
    """A single one at its stick, from young to ripe."""
    grown = [0.4, 0.65, 0.85, 1.0][v]
    t.round(t.soft, np.zeros(3), [(-0.05, 0.07, 0.7), (2.7, 0.05, 1.0)], rgb(130, 84, 36), 6, UP)
    for i in range(int(110 * part * grown)):
        a, up = r.uniform(0, 6.3), r.uniform(0.5, 2.5 * grown + 0.25)
        far = r.uniform(0.05, 0.35) * grown
        light = r.uniform(0.7, 1.2)
        t.blade(np.array([np.cos(a) * far, up, np.sin(a) * far]), turned(a, r.uniform(-0.5, 0.7)), r.uniform(0.35, 0.6), 0.27 / part ** 0.5, 0.8,
                rgb(24, 84, 10) * light, np.clip(rgb(110, 176, 34) * light, 0, 1), 3)
    if v > 1:
        for i in range([0, 0, 4, 8][v]):
            a = i * 2.4
            hang = np.array([np.cos(a) * 0.52, r.uniform(0.75, 2.0), np.sin(a) * 0.52])
            for k in range(14 if part > 0.6 else 4):
                q = k / 14 if part > 0.6 else k / 4
                b, out = k * 2.4, 0.15 * (1 - q) ** 0.6
                size = 0.062 if part > 0.6 else 0.12
                at = hang + np.array([np.cos(b) * out, -0.5 * q, np.sin(b) * out])
                t.round(t.hard, at, [(-size, 0.0, 0.7), (-size * 0.5, size * 0.87, 0.8), (size * 0.5, size * 0.87, 1.05), (size, 0.0, 1.2)], [rgb(70, 60, 180), rgb(104, 40, 160)][k % 2], 6 if part > 0.6 else 4, UP)


def agave(t, r, part, v):
    """Long pointed leaves, yellow at their edges, and a red stalk with blossoms out of their middle."""
    for i in range(18 if part > 0.6 else 10):
        a = i * 2.4
        t.blade(np.array([np.cos(a) * 0.07, 0.02, np.sin(a) * 0.07]), turned(a, mix(1.25, 0.35, (i % 6) / 5)), r.uniform(1.1, 1.45), 0.2, 1.0, rgb(50, 96, 16), rgb(190, 200, 60), 5, 0.4)
    red = rgb(186, 52, 28)
    t.round(t.soft, np.zeros(3), [(0, 0.05, 0.7), (2.2, 0.035, 1.0), (3.5, 0.012, 1.1)], red, 6, UP)
    for i in range(int(46 * mix(part, 1, 0.3))):
        q = i / 46 / mix(part, 1, 0.3)
        a, up = i * 2.4, 1.95 + 1.5 * q
        t.blade(np.array([0, up, 0]), turned(a, 0.6), 0.5 * (1.05 - 0.75 * q), 0.075 / part ** 0.4, 0.2, red * 0.7, rgb(236, 92, 44), 2)


def foxglove(t, r, part, v):
    """Stalks full of bells."""
    clump(t, r, part, v, 26, 0.5, (0.5, 0.9), 0.17, (rgb(20, 80, 12), rgb(130, 190, 50)))
    for i in range(4):
        a, far = i * 1.7, 0.0 if i == 0 else 0.42
        at = np.array([np.cos(a) * far, 0, np.sin(a) * far])
        way, high = unit(UP + turned(a, 0) * 0.12 * (i > 0)), [2.9, 2.3, 2.0, 2.4][i]
        t.round(t.soft, at, [(0, 0.035, 0.7), (high, 0.015, 1)], rgb(110, 150, 50), 5, way)
        many = int(24 * mix(part, 1, 0.3))
        for k in range(many):
            q = k / many
            out = turned(k * 2.4, -0.25)
            size = mix(1.0, 0.4, q)
            foot = at + way * (0.75 + (high - 0.85) * q)
            colour = mix(rgb(206, 40, 170), rgb(236, 110, 210), r.random())
            t.round(t.soft, foot, [(0.0, 0.03, 0.8), (0.1 * size, 0.085 * size, 0.95), (0.24 * size, 0.1 * size, 1.05), (0.32 * size, 0.15 * size, 1.2)], colour, 6 if part > 0.6 else 4, out)


def orchid(t, r, part, v):
    """One large violet blossom over broad leaves."""
    for i in range(8):
        a = i * 0.785 + r.normal(0, 0.1)
        t.blade(np.array([np.cos(a) * 0.05, 0.02, np.sin(a) * 0.05]), turned(a, mix(0.35, 0.9, i % 2)), r.uniform(0.75, 1.0), 0.34, 0.7, rgb(16, 90, 60), rgb(70, 186, 130), 5 if part > 0.6 else 3)
    t.round(t.soft, np.zeros(3), [(0, 0.035, 0.7), (1.25, 0.03, 1)], rgb(70, 140, 70), 5, UP)
    top = np.array([0, 1.25, 0])
    for k, (size, rise) in enumerate(((0.62, 0.55), (0.52, 1.0), (0.4, 1.35))):
        for i in range(6):
            a = i * 1.047 + k * 0.5
            t.blade(top, turned(a, rise), size, 0.26, -0.4, rgb(96, 16, 140), rgb(222, 120, 246), 4 if part > 0.6 else 2)
    t.round(t.hard, top, [(0.0, 0.1, 0.8), (0.2, 0.08, 1.1), (0.27, 0.0, 1.2)], rgb(250, 214, 60), 7, UP)


def coral(t, r, part, v):
    """A bush without leaves: thick dark arms that fork, with orange fruits like cups at them."""
    skin, fruit = rgb(48, 84, 84), rgb(238, 104, 40)
    for i in range(8):
        a, high = i * 2.4, r.uniform(1.4, 3.3) if i else 3.7
        way = unit(UP + turned(a, 0) * r.uniform(0.25, 0.8) * (i > 0))
        at = np.array([np.cos(a) * 0.12, -0.05, np.sin(a) * 0.12])
        # (in three pieces, each a little more upright)
        thick = 0.17
        for k in range(3):
            long = high / 3
            t.round(t.soft, at, [(-0.03, thick, 0.75 + 0.1 * k), (long, thick * 0.72, 0.9 + 0.1 * k)], skin, 7 if part > 0.6 else 4, way)
            at, thick = at + way * long * 0.98, thick * 0.72
            if k < 2 and (i + k) % 2 == 0:
                side = unit(way + turned(a + 1.5 - 3 * k, 0.2) * 0.9)
                t.round(t.soft, at, [(-0.03, thick * 0.8, 0.8), (0.55, thick * 0.3, 1.05)], skin, 6 if part > 0.6 else 4, side)
                cup = at + side * 0.5
                t.round(t.hard, cup, [(-0.04, 0.05, 0.75), (0.08, 0.17, 0.95), (0.22, 0.2, 1.1), (0.16, 0.12, 0.7), (0.1, 0.0, 0.6)], fruit, 9 if part > 0.6 else 5, unit(UP + side * 0.5))
            way = unit(way + UP * 0.45 + r.normal(0, 0.16, 3))
        t.round(t.soft, at, [(0, thick, 1.0), (0.22, 0.0, 1.15)], skin, 6 if part > 0.6 else 4, way)


def foliage(t, r, part, v):
    """Dry leaves on the ground, below trees. A small patch: many of them follow the land. The first one is grey and fine."""
    wide = deep = 1.9
    for i in range(int(46 * part)):
        a, far = r.uniform(0, 6.3), np.sqrt(r.random()) * (1 + 0.12 * np.sin(5 * i))
        grey, brown = [(112, 98, 76), (84, 72, 56), (58, 50, 44), (132, 116, 90)], [(124, 100, 42), (92, 72, 28), (66, 52, 26), (146, 122, 58)]
        colour = rgb(*(brown if v else grey)[r.integers(4)]) * r.uniform(0.8, 1.15)
        start = np.array([np.cos(a) * far * wide, r.uniform(0.02, 0.12), np.sin(a) * far * deep])
        t.blade(start, turned(r.uniform(0, 6.3), r.uniform(-0.05, 0.7)), (r.uniform(0.5, 0.85) if v else r.uniform(0.35, 0.6)), (0.26 if v else 0.19) / part ** 0.5, 0.9, colour * 0.6, np.clip(colour, 0, 1), 3 if part > 0.6 else 2)


def flag(t, r, part, v):
    """A pole one unit high with a cloth in a player's colour, blown to the east."""
    colour = [rgb(24, 70, 236), rgb(226, 24, 16), rgb(250, 214, 20), rgb(24, 176, 40)][v]
    t.round(t.hard, [0, 0, 0], [(-0.05, 0.022, 0.8), (0.98, 0.015, 1.0)], rgb(150, 96, 40), 8, UP)
    t.round(t.hard, [0, 0.98, 0], [(-0.01, 0.0, 0.8), (0.0, 0.028, 0.9), (0.03, 0.034, 1.1), (0.06, 0.02, 1.25), (0.07, 0.0, 1.3)], rgb(250, 196, 40), 10, UP)
    cols, rows = (14, 5) if part > 0.6 else (7, 2)
    x, y = np.meshgrid(np.linspace(0, 1, cols + 1), np.linspace(0, 1, rows + 1))
    x, y = x.reshape(-1), y.reshape(-1)
    wave = 0.055 * x ** 0.7 * np.sin(x * 7.5 + y * 0.9)
    slope = 0.055 * 7.5 * np.cos(x * 7.5 + y * 0.9) / 0.46
    # (a swallow's tail)
    tail = 1 - 0.24 * (1 - np.abs(2 * y - 1)) * (x > 0.93)
    places = np.stack([0.015 + 0.46 * x * tail, 0.95 - 0.3 * y - 0.05 * x * x, wave], 1)
    normals = unit(np.stack([-slope, np.full_like(x, 0.25), np.ones_like(x)], 1))
    k = (np.arange(rows)[:, None] * (cols + 1) + np.arange(cols)).reshape(-1)
    n = cols + 1
    triangles = np.concatenate([np.stack([k, k + n, k + 1], 1), np.stack([k + 1, k + n, k + n + 1], 1)])
    light = (0.9 + 0.25 * np.sin(x * 7.5 + y * 0.9 + 0.9))[:, None]
    sway = np.stack([0.02 * x, 0.05 * x], 1)
    t.soft.add(places, normals, np.zeros((len(x), 2)), sway, np.concatenate([np.clip(colour * light, 0, 1), np.ones((len(x), 1))], 1), triangles)


def all():
    yield plant("grass", 1, 4, clump)
    yield plant("fern", 2, 3, fern)
    yield plant("reed", 3, 3, reed)
    red = [rgb(250, 24, 10)]
    white = rgb(255, 250, 238)
    yield plant("toadstool", 4, 3, mushrooms([(1.05, 0.62, 0.45), (0.85, 0.75), (0.95, 0.5, 0.4, 0.3)], red, white))
    yield plant("mushroom", 5, 3, mushrooms([(0.42, 0.34, 0.28), (0.36, 0.3), (0.45, 0.25, 0.3, 0.24)], [rgb(176, 104, 46), rgb(150, 82, 36)], None, 0.42))
    yield plant("darkmushroom", 6, 2, mushrooms([(0.8, 0.55, 0.42), (0.7, 0.5)], [rgb(78, 104, 26), rgb(104, 92, 24)], rgb(206, 74, 34), 0.7, 0.85))
    yield plant("mushroomring", 7, 1, ring)
    yield plant("flowers", 8, 3, flowers([rgb(190, 60, 226), rgb(160, 40, 200), rgb(222, 110, 240)]))
    yield plant("whiteflowers", 9, 2, flowers([rgb(250, 250, 255), rgb(236, 226, 255)]))
    yield plant("redflowers", 10, 2, flowers([rgb(236, 30, 30), rgb(250, 70, 50)]))
    yield plant("sunflowers", 11, 2, flowers([rgb(255, 200, 20)], 9, (1.6, 2.3), 0.4, 0.8, rgb(120, 66, 20)))
    yield plant("lily", 12, 2, lily)
    yield plant("branch", 13, 3, branch)
    yield plant("stump", 14, 2, stump)
    yield plant("leaves", 15, 2, leaves)
    yield plant("wheat", 16, 4, wheat)
    yield plant("vines", 17, 4, vines)
    yield plant("flag", 18, 4, flag)
    yield plant("blueflowers", 19, 2, flowers([rgb(70, 104, 250), rgb(50, 74, 226), rgb(120, 150, 255)]))
    yield plant("stubble", 20, 2, stubble)
    yield plant("vine", 21, 4, vine)
    yield plant("bloomingagave", 22, 1, agave)
    yield plant("foxglove", 23, 1, foxglove)
    yield plant("orchid", 24, 1, orchid)
    yield plant("coralbush", 25, 2, coral)
    yield plant("foliage", 26, 3, foliage)


if __name__ == "__main__":
    write(all())
