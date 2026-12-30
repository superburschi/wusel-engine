# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""What `machines.py` and `sights.py` build with: beams, rods, wheels, blocks of stone, cloth. Each part has the
colours of its corners and a grain out of one small picture that is painted here; how much light comes between the
parts is counted. Parts may hang on bones, and some are in the colour of whom they belong to."""
import math
import os
import sys

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glb  # noqa: E402
from beasts import curls, noise, turn  # noqa: E402

V = np.array
UP = V([0.0, 1.0, 0.0])
SIDE = 512
# The four quarters of the picture
WOOD, METAL, CLOTH, STONE = (0, 0), (1, 0), (0, 1), (1, 1)
# Light sent through nothing comes from this many sides
ROUND = [(math.acos(1 - 2 * (i + 0.5) / 64), i * 2.399963) for i in range(64)]
ROUND = [Vector((math.sin(a) * math.cos(b), math.cos(a), math.sin(a) * math.sin(b))) for a, b in ROUND]


def rgb(*c):
    return (V(c, float) / 255) ** 2.2


def unit(v):
    v = np.asarray(v, float)
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def mix(a, b, t):
    return a + (b - a) * t


def grain():
    """Near white: the corners have the colours. In wood the years run along v."""
    half = SIDE // 2
    y, x = np.meshgrid(np.arange(half) / half, np.arange(half) / half, indexing="ij")
    p = np.stack([x.ravel(), y.ravel(), np.zeros(half * half)], 1)
    bend = noise(p * [5, 2.5, 1], 3) * 2.4 + noise(p * [16, 4, 1], 4) * 0.6
    years = 0.5 + 0.5 * np.sin((p[:, 0] * 15 + bend) * 2 * np.pi)
    wood = 0.80 + 0.20 * years ** 0.7 - 0.16 * (noise(p * [110, 7, 1], 5) > 0.72) - 0.07 * noise(p * [70, 3, 1], 6)
    metal = 0.86 + 0.1 * noise(p * [9, 9, 1], 7) + 0.08 * noise(p * [90, 14, 1], 8) - 0.12 * (noise(p * [26, 26, 1], 9) > 0.8)
    thread = np.abs(np.sin(p[:, 0] * 64 * np.pi)) * 0.5 + np.abs(np.sin(p[:, 1] * 64 * np.pi)) * 0.5
    cloth = 0.84 + 0.12 * thread + 0.1 * (noise(p * [6, 6, 1], 10) - 0.5)
    chips = curls(p * [11, 11, 1], 12)
    stone = 0.74 + 0.22 * noise(p * [7, 7, 1], 13) + 0.14 * noise(p * [38, 38, 1], 14) - 0.2 * np.clip(0.22 - chips, 0, 1)
    out = np.zeros((SIDE, SIDE, 3))
    for (u, v), rows in ((WOOD, wood), (METAL, metal), (CLOTH, cloth), (STONE, stone)):
        out[v * half:(v + 1) * half, u * half:(u + 1) * half] = np.clip(rows, 0, 1).reshape(half, half, 1)
    return out


def dress():
    """For what is in the owner's colour: alpha is how much of it, more from the top of the picture to its end."""
    side = 64
    y, x = np.meshgrid((np.arange(side) + 0.5) / side, np.arange(side) / side, indexing="ij")
    thread = 0.93 + 0.07 * np.abs(np.sin(x * 16 * np.pi)) * np.abs(np.sin(y * 16 * np.pi))
    return np.stack([y * 0.02] * 3 + [np.clip(y * thread, 0, 1)], 2)


class Work:
    """`fine`: 1 for what is seen from close by, less for the same from far away."""

    def __init__(self, fine=1.0, seed=1):
        self.fine, self.dice = fine, np.random.default_rng(seed)
        self.rows = {False: glb.Shape(), True: glb.Shape()}
        self.holds = {False: [], True: []}
        self.bones, self.on, self.own = [("all", None, V([0.0, 0.0, 0.0]))], 0, False
        self.moved = np.eye(4)

    def many(self, sides, least=3):
        return max(int(round(sides * math.sqrt(self.fine))), least)

    # Bones: whatever is made after `hang` hangs on it

    def bone(self, name, on, at):
        self.bones.append((name, self.number(on), V(at, float)))
        return self.hang(name)

    def number(self, name):
        return next(i for i, b in enumerate(self.bones) if b[0] == name)

    def hang(self, name):
        self.on = self.number(name)
        return self

    def put(self, at=(0, 0, 0), about=(0, 0, 0), size=1.0):
        """Where the next parts are: turned about x, y, z, then moved."""
        x, y, z, w = turn(*about)
        self.moved = np.eye(4)
        self.moved[:3, :3] = V([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                                [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                                [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]) * size
        self.moved[:3, 3] = at
        return self

    def add(self, places, normals, uv, colour, stuff, triangles):
        """`uv` in units of length; `colour` for all or for each corner."""
        places, normals, triangles = np.asarray(places, float), unit(normals), np.asarray(triangles)
        a, b, c = (places[triangles[:, k]] for k in range(3))
        wrong = np.einsum("ij,ij->i", np.cross(b - a, c - a), normals[triangles].sum(1)) < 0
        triangles = np.where(wrong[:, None], triangles[:, ::-1], triangles)
        good = np.linalg.norm(np.cross(b - a, c - a), axis=1) > 1e-9
        places = places @ self.moved[:3, :3].T + self.moved[:3, 3]
        normals = unit(normals @ self.moved[:3, :3].T)
        n = len(places)
        uv = np.asarray(uv, float) * 0.16
        low, wide = uv.min(0), np.maximum(uv.max(0) - uv.min(0), 1e-6)
        uv = (uv - low) * np.minimum(0.94 / wide, 1.0)
        uv += 0.03 + self.dice.random(2) * np.maximum(0.94 - uv.max(0), 0)
        colours = np.ones((n, 4))
        colours[:, :3] = colour
        self.rows[self.own].add(places, normals, (uv + stuff) / 2, np.zeros((n, 2)), colours, triangles[good])
        self.holds[self.own].append(np.full(n, self.on))

    # Parts

    def beam(self, a, b, wide, deep, colour, stuff=WOOD, up=UP, thin=1.0, edge=0.12):
        """A squared one from `a` to `b`; `deep` is its size towards `up`, `thin`: how large its end is."""
        a, b = V(a, float), V(b, float)
        way = unit(b - a)
        up = V(up, float)
        if abs(way @ unit(up)) > 0.95:
            up = V([0.0, 0.0, 1.0]) if abs(way[2]) < 0.9 else V([1.0, 0.0, 0.0])
        side = unit(np.cross(way, up))
        up = np.cross(side, way)
        cut = edge * min(wide, deep) if self.fine > 0.6 else 0.0
        w, d = wide / 2, deep / 2
        if cut:
            ring = [(w, -d + cut), (w, d - cut), (w - cut, d), (-w + cut, d), (-w, d - cut), (-w, -d + cut), (-w + cut, -d), (w - cut, -d)]
        else:
            ring = [(w, -d), (w, d), (-w, d), (-w, -d)]
        ring = [side * x + up * y for x, y in ring]
        long = np.linalg.norm(b - a)
        far = 0.0
        light = self.dice.uniform(0.9, 1.1)
        for p, q in zip(ring, ring[1:] + ring[:1]):
            size = np.linalg.norm(q - p)
            self.add([a + p, a + q, b + q * thin, b + p * thin], [p + q] * 4, [(far, 0), (far + size, 0), (far + size, long), (far, long)],
                     V(colour) * light, stuff, [[0, 1, 2], [0, 2, 3]])
            far += size
        for middle, normal, size in ((a, -way, 1.0), (b, way, thin)):
            k = len(ring)
            self.add([middle + p * size for p in ring], [normal] * k, [(p @ side, p @ up) for p in ring], V(colour) * light * 1.05, stuff,
                     [[0, i, i + 1] for i in range(1, k - 1)])

    def turned(self, at, way, profile, colour, stuff=WOOD, sides=14, begin=0.0, part=1.0, smooth=True):
        """Something round about `way`; `profile`: how far along and how wide, or both and a colour. Where two rows are the
        same there is an edge."""
        at, way, sides = V(at, float), unit(way), self.many(sides, 5)
        a = unit(np.cross(way, [0.31, 0.17, 1.0] if abs(way[2]) < 0.9 else [1.0, 0.2, 0.1]))
        b = np.cross(way, a)
        w = begin + np.linspace(0, 2 * np.pi * part, sides + 1)
        out = np.cos(w)[:, None] * a + np.sin(w)[:, None] * b
        colours = [row[2] if len(row) > 2 else colour for row in profile]
        rows = V([row[:2] for row in profile], float)
        runs, first = [], 0
        for i in range(1, len(rows)):
            if np.allclose(rows[i], rows[i - 1]):
                runs.append((first, i))
                first = i
        runs.append((first, len(rows)))
        far = 0.0
        for begin_, end in runs:
            r = rows[begin_:end]
            if len(r) < 2:
                continue
            d = np.gradient(r, axis=0)
            along = far + np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(r, axis=0), axis=1))])
            far = along[-1]
            places = (at + r[:, None, :1] * way + r[:, None, 1:] * out).reshape(-1, 3)
            normals = (out[None] * d[:, None, :1] - way * d[:, None, 1:]).reshape(-1, 3)
            wide = max(r[:, 1].max(), 0.02)
            uv = [(x * wide, y) for y in along for x in w - w[0]]
            k, n = len(r), sides + 1
            i = (np.arange(k - 1)[:, None] * n + np.arange(sides)).reshape(-1)
            triangles = np.concatenate([np.stack([i, i + n, i + 1], 1), np.stack([i + 1, i + n, i + n + 1], 1)])
            tint = np.repeat(V([colours[begin_ + j] for j in range(k)]), n, 0)
            if not smooth:
                places, normals = places[triangles].reshape(-1, 3), None
                tint, uv = tint[triangles].reshape(-1, 3), V(uv)[triangles].reshape(-1, 2)
                p = places.reshape(-1, 3, 3)
                flat = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
                flat *= np.sign(np.einsum("ij,ij->i", flat, p.mean(1) - at - way * rows[:, 0].mean()))[:, None] + 1e-9
                normals = np.repeat(flat, 3, 0)
                triangles = np.arange(len(places)).reshape(-1, 3)
            self.add(places, normals, uv, tint, stuff, triangles)

    def rod(self, a, b, thick, colour, stuff=WOOD, sides=9, thin=1.0):
        """Round, with its ends."""
        a, b = V(a, float), V(b, float)
        long, end = np.linalg.norm(b - a), thick * thin
        self.turned(a, b - a, [(0, 0), (0, thick), (0, thick), (long, end), (long, end), (long, 0)], V(colour) * self.dice.uniform(0.92, 1.08), stuff, sides)

    def ball(self, at, size, colour, stuff=METAL, sides=14, way=UP, half=False):
        """`size`: one number, or how wide and how high."""
        wide, high = size if np.ndim(size) else (size, size)
        k = np.linspace(0 if half else -np.pi / 2, np.pi / 2, self.many(sides // 2, 3) + 1)
        self.turned(at, way, [(np.sin(a) * high, max(np.cos(a) * wide, 0)) for a in k], colour, stuff, sides)

    def tube(self, points, radii, colour, stuff=WOOD, sides=8, closed=False):
        """Along points; with ends if it is not closed."""
        points = V(points, float)
        if self.fine < 0.5 and len(points) > 6:
            keep = np.unique(np.linspace(0, len(points) - 1, max(len(points) // 2, 4)).round().astype(int))
            points, radii = points[keep], np.broadcast_to(radii, len(points))[keep]
        k, sides = len(points), self.many(sides)
        radii = np.broadcast_to(np.asarray(radii, float), k)
        along = unit(np.roll(points, -1, 0) - np.roll(points, 1, 0) if closed else np.gradient(points, axis=0))
        side = unit(np.cross(along[0], [0.1, 1, 0.2] if abs(along[0][1]) < 0.9 else [1, 0.1, 0.2]))
        w = np.linspace(0, 2 * np.pi, sides + 1)
        places, normals, uv, far = [], [], [], 0.0
        for i in range(k):
            side = unit(side - along[i] * (side @ along[i]))
            other = np.cross(along[i], side)
            out = np.cos(w)[:, None] * side + np.sin(w)[:, None] * other
            far += np.linalg.norm(points[i] - points[i - 1]) if i else 0
            places.append(points[i] + out * radii[i])
            normals.append(out)
            uv += [(x * radii.max(), far) for x in w]
        n = sides + 1
        rows = k if closed else k - 1
        i = (np.arange(rows)[:, None] * n + np.arange(sides)).reshape(-1)
        next_ = (i + n) % (k * n)
        triangles = np.concatenate([np.stack([i, next_, i + 1], 1), np.stack([i + 1, next_, next_ + 1], 1)])
        colour = np.repeat(colour, n, 0) if np.ndim(colour) == 2 else colour
        self.add(np.concatenate(places), np.concatenate(normals), uv, colour, stuff, triangles)
        if not closed:
            for end, way in ((0, -1), (k - 1, 1)):
                if radii[end] > 0.004:
                    ring = places[end][:-1]
                    tint = colour[end * n] if np.ndim(colour) == 2 else colour
                    self.add(ring, [along[end] * way] * sides, ring[:, :2], tint, stuff, [[0, j, j + 1] for j in range(1, sides - 1)])

    def ring(self, at, way, radius, thick, colour, stuff=METAL, sides=20, round_=6):
        way = unit(way)
        a = unit(np.cross(way, [0.31, 0.17, 1.0] if abs(way[2]) < 0.9 else [1.0, 0.2, 0.1]))
        w = np.linspace(0, 2 * np.pi, self.many(sides, 6), endpoint=False)
        self.tube([V(at, float) + (a * math.cos(x) + np.cross(way, a) * math.sin(x)) * radius for x in w], thick, colour, stuff, round_, True)

    def plate(self, outline, thick, colour, stuff=WOOD, way=None):
        """A board of any outline (points that all lie on one plane, none of them inside the others)."""
        points = V(outline, float)
        middle = points.mean(0)
        if way is None:
            way = np.cross(points[1] - points[0], points[2] - points[0])
        way = unit(way)
        a = unit(points[1] - points[0])
        b = np.cross(way, a)
        flat = [((p - middle) @ a, (p - middle) @ b) for p in points]
        k = len(points)
        for side in (1, -1):
            rows = np.concatenate([[middle], points]) + way * side * thick / 2
            self.add(rows, [way * side] * (k + 1), [(0, 0)] + flat, colour, stuff, [[0, i + 1, (i + 1) % k + 1] for i in range(k)])
        for p, q in zip(points, np.roll(points, -1, 0)):
            out = np.cross(q - p, way)
            out *= np.sign(out @ ((p + q) / 2 - middle)) or 1
            long = np.linalg.norm(q - p)
            self.add([p - way * thick / 2, q - way * thick / 2, q + way * thick / 2, p + way * thick / 2], [out] * 4,
                     [(0, 0), (0, long), (thick, long), (thick, 0)], V(colour) * 0.92, stuff, [[0, 1, 2], [0, 2, 3]])

    def sheet(self, points, colour, stuff=CLOTH, thick=0.02):
        """Cloth or leather: rows of points; it has two sides."""
        points = V(points, float)
        k, n = points.shape[:2]
        down, right = np.gradient(points, axis=0), np.gradient(points, axis=1)
        normals = unit(np.cross(right, down))
        far = np.cumsum(np.concatenate([np.zeros((k, 1)), np.linalg.norm(np.diff(points, axis=1), axis=2)], 1), 1)
        deep = np.cumsum(np.concatenate([np.zeros((1, n)), np.linalg.norm(np.diff(points, axis=0), axis=2)]), 0)
        uv = np.stack([far, deep], 2).reshape(-1, 2)
        i = (np.arange(k - 1)[:, None] * n + np.arange(n - 1)).reshape(-1)
        triangles = np.concatenate([np.stack([i, i + n, i + 1], 1), np.stack([i + 1, i + n, i + n + 1], 1)])
        colour = np.asarray(colour)
        colour = colour.reshape(-1, 3) if colour.ndim == 3 else colour
        for side in (1, -1):
            self.add((points + normals * side * thick / 2).reshape(-1, 3), (normals * side).reshape(-1, 3), uv, colour, stuff, triangles)

    def block(self, at, size, colour, rough=0.05, turn_=0.0, stuff=STONE, lean=0.0, round_=0.12):
        """A hewn stone with its middle at `at`: every edge is a little different."""
        half = V(size, float) / 2
        n = 3 if self.fine > 0.6 else 1
        c, s = math.cos(turn_), math.sin(turn_)
        about = V([[c, 0, s], [0, 1, 0], [-s, 0, c]])
        if lean:
            c, s = math.cos(lean), math.sin(lean)
            about = about @ V([[1, 0, 0], [0, c, -s], [0, s, c]])
        begin = self.dice.uniform(0, 50, 3)
        tint = self.dice.uniform(0.88, 1.1)
        for axis in range(3):
            for side in (-1, 1):
                u, v = (axis + 1) % 3, (axis + 2) % 3
                t = np.linspace(-1, 1, n + 1)
                places = np.zeros(((n + 1) ** 2, 3))
                places[:, u], places[:, v], places[:, axis] = np.repeat(t, n + 1), np.tile(t, n + 1), side
                # (corners are worn, and the same place is the same on each side)
                many = (np.abs(places) > 0.99).sum(1)
                places = places * (1 - round_ * np.clip(many - 1, 0, 2) * 0.5)[:, None] * half
                bump = np.stack([noise(places * 2.3 / max(half.max(), 1e-6) + begin + k * 9, k) for k in range(3)], 1) - 0.5
                places = places + bump * 2 * rough * min(size)
                flat = places.copy()
                i = (np.arange(n)[:, None] * (n + 1) + np.arange(n)).reshape(-1)
                triangles = np.concatenate([np.stack([i, i + n + 1, i + 1], 1), np.stack([i + 1, i + n + 1, i + n + 2], 1)])
                normal = np.zeros(3)
                normal[axis] = side
                grid = places.reshape(n + 1, n + 1, 3)
                normals = np.cross(np.gradient(grid, axis=0), np.gradient(grid, axis=1)).reshape(-1, 3)
                normals *= np.sign(normals @ normal)[:, None]
                self.add(places @ about.T + at, normals @ about.T, flat[:, [u, v]], V(colour) * tint, stuff, triangles)

    def nails(self, places, way, size, colour):
        if self.fine > 0.6:
            for at in places:
                self.ball(at, (size, size * 0.6), colour, METAL, 6, way, True)

    def wheel(self, at, radius, wide, colour, spokes=8, tyre=None, hub=None, thick=0.12, spoke=None):
        """It turns about x; `tyre`: the colour of an iron band around it."""
        at = V(at, float)
        x = V([1.0, 0, 0])
        w, inner = wide / 2, radius - thick
        self.turned(at, x, [(-w, inner), (-w, radius), (-w, radius), (w, radius), (w, radius), (w, inner), (w, inner), (-w, inner)],
                    colour, WOOD if tyre is None else METAL, 26)
        if tyre is not None:
            for side in (-1, 1):
                self.turned(at + x * side * w * 1.02, x * side, [(0, inner - thick * 0.6), (0, radius - thick * 0.45), (0, radius - thick * 0.45), (0.004, radius)], tyre, METAL, 26)
        for i in range(spokes):
            a = 2 * np.pi * i / spokes
            out = V([0, math.cos(a), math.sin(a)])
            self.rod(at, at + out * (inner + 0.02), wide * 0.3, spoke if spoke is not None else colour, WOOD, 6, 0.8)
        hub = colour if hub is None else hub
        self.turned(at - x * wide * 0.95, x, [(0, 0), (0, radius * 0.1), (wide * 0.3, radius * 0.17), (wide * 1.6, radius * 0.17), (wide * 1.9, radius * 0.1), (wide * 1.9, 0)], hub, METAL, 10)

    # The finished thing

    def open(self, far=1.6, ground=True):
        """Takes light away where the parts are close to each other."""
        done = {own: s.done() for own, s in self.rows.items()}
        places, triangles, first = [], [], 0
        for s in done.values():
            places.append(s.places)
            triangles.append(np.asarray(s.triangles, int) + first)
            first += len(s.places)
        if ground:
            wide = 60
            places.append(V([[-wide, 0, -wide], [wide, 0, -wide], [wide, 0, wide], [-wide, 0, wide]]))
            triangles.append(V([[0, 2, 1], [0, 3, 2]]) + first)
        tree = BVHTree.FromPolygons([Vector(p) for p in np.concatenate(places)], [tuple(map(int, t)) for t in np.concatenate(triangles)])
        for own, s in done.items():
            known, light = {}, np.ones(len(s.places))
            for i, (p, n) in enumerate(zip(s.places, s.normals)):
                key = tuple(np.round(np.concatenate([p, n * 0.3]) * 40).astype(int))
                if key not in known:
                    n, start = Vector(n), Vector(p) + Vector(n) * 0.012
                    seen = there = 0.0
                    for d in ROUND[::1 if self.fine > 0.6 else 2]:
                        weight = n.dot(d)
                        if weight > 0.05:
                            there += weight
                            hit = tree.ray_cast(start, d, far)
                            seen += weight * (1.0 if hit[0] is None else 0.7 * hit[3] / far)
                    known[key] = seen / max(there, 1e-6)
                light[i] = known[key]
            light = 0.34 + 0.66 * light
            if own:
                s.uv = np.stack([np.clip(s.uv[:, 0] % 1.0, 0.05, 0.95), np.clip(light, 0.03, 0.97)], 1)
                s.colour[:] = 1
            else:
                s.colour[:, :3] *= light[:, None]
        return done

    def height(self):
        return max((s.done().places[:, 1].max() for s in self.rows.values() if s.count), default=1.0)


def looks(file, picture):
    """The two materials: with the grain, and in the owner's colour."""
    grained = {"baseColorTexture": file.picture(picture["grain"]), "roughnessFactor": 0.8, "metallicFactor": 0.0}
    out = [file.add("materials", {"name": "made", "doubleSided": True, "pbrMetallicRoughness": grained})]
    if "dress" in picture:
        own = {"baseColorTexture": file.picture(picture["dress"]), "roughnessFactor": 0.8, "metallicFactor": 0.0}
        out.append(file.add("materials", {"name": "own", "doubleSided": True, "extras": {"owned": True}, "pbrMetallicRoughness": own}))
    return out
