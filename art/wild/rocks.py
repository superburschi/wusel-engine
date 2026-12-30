# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes the rocks for `wild.rs`: upright angular blocks that lean on each other, with cracks and rubble, as a field of
distances to their planes; from that a mesh for three distances each. A person beside them is 1.9 high.
PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python rocks.py -- FOLDER [names…]"""
import os
import sys
import bpy
import numpy as np
import openvdb

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from glb import File, Shape, half, load, png  # noqa: E402

args = sys.argv[sys.argv.index("--") + 1:]
assets, wanted = args[0], args[1:]


def mix(a, b, t):
    return a + (b - a) * t


def unit(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


# ---- The picture -----------------------------------------------------------------------------------------------------

def picture(colours):
    """The relief of a free picture of a rock face in three colours: cracks, stone, edges in the light."""
    grey = load(f"{assets}/ground/rock_face_03.colour.png")[..., :3].mean(-1)
    while len(grey) > 512:
        grey = half(grey[..., None])[..., 0]
    order = np.argsort(np.argsort(grey.reshape(-1))).reshape(grey.shape) / grey.size
    t = np.clip(order ** 0.8, 0, 1)[..., None]
    low, middle, high = (np.array(c, float) / 255 for c in colours)
    return np.where(t < 0.5, mix(low, middle, t * 2), mix(middle, high, t * 2 - 1)).astype(np.float32)


def bumps():
    p = load(f"{assets}/ground/rock_face_03.bumps.png")[..., :3]
    while len(p) > 512:
        p = half(p)
    # What the ground's pictures keep: the slope to the right and down
    x, y = (p[..., 0] - 0.5) * 2, (p[..., 1] - 0.5) * 2
    z = np.sqrt(np.clip(1 - x * x - y * y, 0.05, 1))
    return np.stack([x, y, z], -1) * 0.5 + 0.5


# ---- The shape -------------------------------------------------------------------------------------------------------

def noise(r, places, size):
    """Smooth random numbers around 0."""
    table = r.uniform(-1, 1, (24, 24, 24))
    p = places / size + 100
    i = np.floor(p).astype(int)
    f = p - i
    f = f * f * (3 - 2 * f)
    out = 0
    for c in range(8):
        d = np.array([c & 1, c >> 1 & 1, c >> 2 & 1])
        w = np.prod(np.where(d, f, 1 - f), -1)
        k = (i + d) % 24
        out = out + w * table[k[..., 0], k[..., 1], k[..., 2]]
    return out


class Block:
    def __init__(self, r, at, wide, high, lean=0.12, cuts=5, blunt=0.25):
        """An upright stone with 5 or 6 sides, a slanted top and broken edges."""
        self.planes = []
        sides, first = r.integers(5, 7), r.uniform(0, 6.3)
        tilt = r.normal(0, lean, 2)
        for i in range(sides):
            a = first + (i + r.uniform(-0.2, 0.2)) / sides * 2 * np.pi
            n = np.array([np.cos(a), r.uniform(0.0, 0.14) - tilt @ [np.cos(a), np.sin(a)], np.sin(a)])
            n /= np.linalg.norm(n)
            self.planes.append((n, n @ [at[0], 0, at[1]] + wide * r.uniform(0.42, 0.56)))
        for i in range(cuts):
            a = r.uniform(0, 6.3)
            up = r.uniform(0.75, 1.6) if i else r.uniform(2.2, 6)
            n = np.array([np.cos(a), up, np.sin(a)])
            n /= np.linalg.norm(n)
            top = np.array([at[0], high, at[1]])
            self.planes.append((n, n @ top + (0 if i == 0 else wide * r.uniform(-0.02, blunt))))
        self.low = np.array([at[0] - wide * 1.2 - high * 0.2, -0.5, at[1] - wide * 1.2 - high * 0.2])
        self.high = np.array([at[0] + wide * 1.2 + high * 0.2, high + 0.3, at[1] + wide * 1.2 + high * 0.2])

    def far(self, p):
        return np.max([p @ n - d for n, d in self.planes], 0)


class Hole:
    """What is cut out of the blocks: a vault that goes into them from its door, `wide` and `high` and `deep`."""

    def __init__(self, at, way, wide, high, deep):
        self.at, self.way = np.array([at[0], 0.0, at[1]]), unit(np.array([way[0], 0.0, way[1]]))
        self.wide, self.high, self.deep = wide, high, deep

    def far(self, p):
        q = p - self.at
        inwards = q @ self.way
        # (it gets lower and narrower)
        less = np.clip(1 - 0.3 * inwards / self.deep, 0.5, 1.1)
        aside = np.abs(q @ np.cross(self.way, [0.0, 1.0, 0.0])) / (0.5 * self.wide * less)
        up = np.maximum(q[..., 1], 0) / (self.high * less)
        return np.maximum((np.power(aside ** 2.6 + up ** 2.6, 1 / 2.6) - 1) * 0.5 * self.wide, inwards - self.deep)

    def light(self, p):
        """1 outside, and black in its depth."""
        inwards = (p - self.at) @ self.way
        return np.where(self.far(p) < 0.25, 1 - 0.97 * np.clip(inwards / (0.45 * self.deep) + 0.1, 0, 1), 1.0)


STEP = 0.075


def mesh(parts, r, rough=0.07, cracks=0.05):
    """Quads around the blocks: places, normals and light, as a Blender object and a function for its corners."""
    blocks, holes = [b for b in parts if isinstance(b, Block)], [b for b in parts if isinstance(b, Hole)]
    low = np.min([b.low for b in blocks], 0) - 0.2
    high = np.max([b.high for b in blocks], 0) + 0.2
    size = np.ceil((high - low) / STEP).astype(int) + 1
    axes = [low[k] + np.arange(size[k]) * STEP for k in range(3)]
    p = np.stack(np.meshgrid(*axes, indexing="ij"), -1)
    all = np.array([b.far(p) for b in blocks])
    all.sort(0)
    field = all[0]
    if len(blocks) > 1:
        # Where two stones touch there is a deep joint
        joint = np.clip(1 - (all[1] - all[0]) / 0.13, 0, 1)
        field = field + joint * 0.1
    field = field + rough * (noise(r, p, 0.55) * 0.7 + noise(r, p, 0.22) * 0.45)
    split = np.abs(noise(r, p * [1, 0.35, 1], 0.6))
    field = field + cracks * np.clip(1 - split / 0.1, 0, 1)
    # Edges that broke off in flat pieces
    field = field + 0.05 * np.abs(noise(r, p, 0.8))
    for hole in holes:
        field = np.maximum(field, -hole.far(p) - 0.5 * rough * noise(r, p, 0.4))

    # How much stone or ground is around a place, for the light
    full = np.clip(0.5 - field / STEP, 0, 1)
    full[p[..., 1] < 0] = 1
    around = []
    for wide in (3, 8):
        s = full
        for axis in range(3):
            pad = [(wide + 1, wide) if k == axis else (0, 0) for k in range(3)]
            c = np.cumsum(np.pad(s, pad, mode="edge"), axis)
            n = 2 * wide + 1
            s = (np.take(c, range(n, c.shape[axis]), axis) - np.take(c, range(0, c.shape[axis] - n), axis)) / n
        around.append(s)

    def at(volume, places):
        k = np.clip((places - low) / STEP, 0, size - 1.001)
        i = k.astype(int)
        f = k - i
        return sum(np.prod(np.where([c & 1, c >> 1 & 1, c >> 2 & 1], f, 1 - f), -1)
                   * volume[i[:, 0] + (c & 1), i[:, 1] + (c >> 1 & 1), i[:, 2] + (c >> 2 & 1)] for c in range(8))

    grid = openvdb.FloatGrid(1.0)
    grid.copyFromArray(field.astype(np.float32))
    places, _, quads = grid.convertToPolygons(isovalue=0.0)
    places = places * STEP + low
    slope = np.gradient(field, STEP)

    def light(places, normals):
        out = 1.0
        for volume, wide, much in ((around[0], 0.16, 1.0), (around[1], 0.45, 1.1)):
            out = out * np.clip(1.25 - much * np.clip(at(volume, places + normals * wide) - 0.12, 0, 1) * 2.1, 0.08, 1)
        out = np.clip(out, 0.06, 1) * mix(0.72, 1.12, np.clip(places[:, 1] / 3, 0, 1))
        for hole in holes:
            out = out * hole.light(places)
        return out

    def normal(places):
        return unit(np.stack([at(s, places) for s in slope], -1))

    me = bpy.data.meshes.new("rock")
    me.from_pydata(places.tolist(), [], quads.tolist())
    o = bpy.data.objects.new("rock", me)
    bpy.context.scene.collection.objects.link(o)
    return o, normal, light


def simple(o, triangles, normal, light, repeat):
    """With fewer triangles; edges stay sharp, and the picture lies on each side from where it looks."""
    much = sum(len(p.vertices) - 2 for p in o.data.polygons)
    change = o.modifiers.new("fewer", "DECIMATE")
    change.ratio = min(1, triangles / much)
    change.use_collapse_triangulate = True
    me = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    me.calc_loop_triangles()
    places, tris = np.empty(len(me.vertices) * 3), np.empty(len(me.loop_triangles) * 3, int)
    me.vertices.foreach_get("co", places)
    me.loop_triangles.foreach_get("vertices", tris)
    o.modifiers.remove(change)
    places, tris = places.reshape(-1, 3), tris.reshape(-1, 3)
    a, b, c = (places[tris[:, k]] for k in range(3))
    flat = unit(np.cross(b - a, c - a))
    keep = (places[tris][..., 1].max(1) > -0.12) & (np.linalg.norm(np.cross(b - a, c - a), axis=1) > 1e-7)
    tris, flat = tris[keep], flat[keep]
    round_ = normal(places)
    if (np.einsum("ij,ij->i", flat, round_[tris[:, 0]]) < 0).mean() > 0.5:
        tris, flat = tris[:, ::-1], -flat
    corners = tris.reshape(-1)
    face = np.repeat(flat, 3, 0)
    # Half of the way to the flat side: crisp edges, no facets
    normals = unit(round_[corners] * 0.55 + face * 0.6)
    p = places[corners]
    side = np.argmax(np.abs(face) * [1, 0.8, 1], 1)
    uv = np.where((side == 0)[:, None], p[:, [2, 1]] * [1, -0.5], np.where((side == 1)[:, None], p[:, [0, 2]], p[:, [0, 1]] * [1, -0.5]))
    much = light(places, round_)[corners][:, None]
    colour = np.concatenate([much, much, much, np.ones_like(much)], 1)
    rows = np.round(np.concatenate([p, normals, uv / repeat, colour], 1), 4)
    _, first, now = np.unique(rows, axis=0, return_index=True, return_inverse=True)
    return p[first], normals[first], (uv / repeat)[first], colour[first], now.reshape(-1, 3)


def tower(r, grown):
    """Of blocks, the highest in the middle; `grown` from 0 to 1."""
    count, reach = 3 + int(9 * grown), 0.75 + 1.35 * grown
    high = 1.5 + 5.2 * grown
    blocks, angle = [], r.uniform(0, 6.3)
    for i in range(count):
        far = reach * np.sqrt(i / count)
        angle += 2.399 + r.normal(0, 0.25)
        at = [np.cos(angle) * far, np.sin(angle) * far * 0.85]
        tall = high * mix(1, 0.36, (far / max(reach, 0.1)) ** 1.1) * r.uniform(0.8, 1.06)
        # (the one in the middle is a broad one: a tower, not a needle)
        broad = 1.3 if i == 0 else 1
        blocks.append(Block(r, at, r.uniform(1.35, 1.8) * mix(0.85, 1.2, grown) * broad, tall * (0.92 if i == 0 else 1)))
    return blocks


def rubble(r, count, reach):
    out = []
    for _ in range(count):
        a, far = r.uniform(0, 6.3), reach * r.uniform(0.95, 1.5)
        size = r.uniform(0.25, 0.6)
        out.append(Block(r, [np.cos(a) * far, np.sin(a) * far], size, size * r.uniform(0.5, 0.95), 0.3, 6, 0.15))
    return out


def spikes(r):
    """Slender ones with a point, as wind and sand leave them."""
    out, angle = [], r.uniform(0, 6.3)
    for i in range(r.integers(4, 7)):
        far = 1.1 * np.sqrt(i / 5)
        angle += 2.399
        high = r.uniform(2.6, 3.8) * mix(1, 0.4, far / 1.2)
        out.append(Block(r, [np.cos(angle) * far, np.sin(angle) * far], r.uniform(0.9, 1.3), high, 0.1, 7, 0.02))
    return out


def lumps(r):
    out, angle = [], r.uniform(0, 6.3)
    for i in range(r.integers(4, 7)):
        far = 1.2 * np.sqrt(i / 5)
        angle += 2.399
        size = r.uniform(1.2, 1.9)
        out.append(Block(r, [np.cos(angle) * far, np.sin(angle) * far], size, size * r.uniform(0.7, 1.25), 0.25, 8, 0.12))
    return out


def pillar(r, high, wide, foot):
    """One tall block with a few that lean on it."""
    out, angle = [Block(r, [0, 0], wide, high, 0.06, 7, 0.06)], r.uniform(0, 6.3)
    for i in range(3):
        angle += 2.1 + r.normal(0, 0.3)
        far = wide * r.uniform(0.35, 0.55)
        out.append(Block(r, [np.cos(angle) * far, np.sin(angle) * far * 0.8], foot * r.uniform(0.8, 1.1), high * [0.62, 0.4, 0.26][i], 0.12, 6, 0.1))
    return out


def standing():
    """The four shapes of the fourth game's lone stones: low, as high as wide, tall, and a spire."""
    return [lambda r: [Block(r, [-0.5, 0], 1.7, 1.15, 0.3, 8, 0.3), Block(r, [0.75, 0.25], 1.2, 0.8, 0.3, 7, 0.2)] + rubble(r, 5, 1.3),
            lambda r: [Block(r, [0, 0], 2.1, 2.3, 0.2, 9, 0.18), Block(r, [0.9, 0.45], 1.1, 1.2, 0.2, 7, 0.1)] + rubble(r, 3, 1.4),
            lambda r: pillar(r, 4.7, 2.0, 1.5) + rubble(r, 3, 1.4),
            lambda r: pillar(r, 6.2, 1.55, 1.5) + rubble(r, 4, 1.3)]


def reef(r):
    """Crags with sharp points, which stand in water."""
    out, angle = [], r.uniform(0, 6.3)
    for i in range(6):
        far = 1.15 * np.sqrt(i / 5)
        angle += 2.399
        high = r.uniform(2.9, 3.7) * mix(1, 0.32, far / 1.2)
        out.append(Block(r, [np.cos(angle) * far, np.sin(angle) * far * 0.8], r.uniform(0.95, 1.25), high, 0.16, 8, 0.02))
    return out


# So wide and so high are the heaps of the second game, from the last block to a whole one
HEAPS = [(1.9, 1.25), (3.4, 1.5), (4.2, 1.7), (5.4, 1.9), (6.3, 2.4), (6.0, 2.3)]


def heap(r, wide, high, spire=0.0):
    """Broad blocks with a blunt point beside and behind each other, more wide than deep; from the last of them a spire may rise."""
    count = max(1, round((wide / 1.75) ** 1.55))
    out, angle = [], r.uniform(-0.3, 0.3)
    for i in range(count):
        far = 0.0 if count == 1 else np.sqrt((i + 0.35) / count)
        angle += 2.399
        size = r.uniform(1.65, 2.1) * (1 if count > 1 else 1.05)
        reach = max(wide - size * 0.95, 0) / 2
        at = [np.cos(angle) * far * reach, np.sin(angle) * far * reach * 0.62]
        tall = high * mix(1.0, 0.55, far ** 1.5) * r.uniform(0.85, 1.05)
        out.append(Block(r, at, size, tall, 0.3, 6, 0.42))
    for i in range(3 if spire else 0):
        a = 0.8 + i * 2.2
        out.append(Block(r, [np.cos(a) * 0.5 * i / 2, -0.25 + np.sin(a) * 0.42 * i / 2], [1.35, 1.05, 0.95][i], spire * [1.0, 0.72, 0.6][i], 0.07, 5, 0.12))
    return out


def cave(r):
    """A hill of rock that goes down to the left, with a way into it on its right that looks to +z, as houses do."""
    out = []
    for x, z, wide, high in ((-2.35, 0.1, 1.5, 1.5), (-1.35, -0.45, 1.9, 2.3), (-1.2, 0.75, 1.6, 1.5), (0.0, -0.7, 2.1, 2.9), (-0.05, 0.6, 1.5, 2.2),
                             (1.15, -0.55, 2.2, 3.1), (1.3, 0.35, 2.1, 2.5), (2.35, -0.2, 1.8, 1.9), (2.6, 0.6, 1.2, 0.9)):
        out.append(Block(r, [x, z], wide * r.uniform(0.98, 1.1), high * r.uniform(0.95, 1.05), 0.22, 6, 0.3))
    for x, z, size in ((-3.4, 0.9, 0.6), (-2.7, 1.35, 0.45), (-0.9, 1.75, 0.4), (2.95, 1.35, 0.4)):
        out.append(Block(r, [x, z], size, size * 0.8, 0.3, 6, 0.15))
    return out + [Hole([1.2, 1.7], [0.0, -1.0], 1.35, 1.6, 2.2)]


GREY = ((8, 11, 8), (132, 138, 128), (252, 254, 246))
SAND = ((46, 18, 4), (200, 124, 48), (255, 220, 144))
PALE = ((30, 28, 16), (170, 162, 118), (252, 248, 216))
WARM = ((22, 18, 18), (124, 114, 108), (236, 226, 216))
BROWN = ((38, 20, 12), (156, 112, 86), (240, 210, 184))
DARK = ((16, 12, 12), (74, 46, 40), (160, 104, 84))
BLACK = ((8, 7, 9), (46, 40, 42), (128, 112, 108))
RED = ((20, 6, 6), (92, 30, 22), (170, 82, 56))
CRAG = ((36, 32, 28), (150, 138, 124), (246, 238, 224))


def files():
    yield "granite", GREY, [lambda r, g=(i + 0.5) / 6: tower(r, g) + rubble(r, 4 + int(5 * g), 0.9 + 1.5 * g) for i in range(6)]
    yield "sandstone", SAND, [lambda r: spikes(r) + rubble(r, 4, 1.4)] * 3 + [lambda r: lumps(r) + rubble(r, 3, 1.6)]
    yield "palestone", PALE, [lambda r: lumps(r) + rubble(r, 4, 1.7)] * 4
    yield "darkstone", DARK, [lambda r: spikes(r) + rubble(r, 5, 1.4)] * 2 + [lambda r: lumps(r) + rubble(r, 3, 1.6)]
    yield "pebbles", GREY, [lambda r: rubble(r, 5, 0.55)] * 4
    yield "heap", WARM, [lambda r, w=w, h=h, i=i: heap(r, w, h, 4.7 if i == 5 else 0) + rubble(r, 5 + i, 0.52 * w) for i, (w, h) in enumerate(HEAPS)]
    yield "brownheap", BROWN, [lambda r, w=w, h=h, s=s: heap(r, w, h, s) + rubble(r, 2, 0.5 * w) for w, h, s in ((1.8, 1.2, 0), (3.2, 1.7, 0), (3.6, 2.6, 5.4))]
    yield "cave", WARM, [cave]
    yield "brownstones", SAND, standing()
    yield "greystones", PALE, standing()
    yield "blackstones", BLACK, standing()
    yield "redstones", RED, standing()
    yield "darkgranite", BLACK, [lambda r, g=(i + 0.5) / 6: tower(r, g) + rubble(r, 4 + int(5 * g), 0.9 + 1.5 * g) for i in range(6)]
    yield "reef", CRAG, [lambda r: reef(r) + rubble(r, 4, 1.3)] * 4


bpy.ops.wm.read_factory_settings(use_empty=True)
for number, (name, colours, shapes) in enumerate(files()):
    if wanted and name not in wanted:
        continue
    file = File()
    look = file.add("materials", {
        "name": "stone", "normalTexture": file.picture(png(bumps())),
        "pbrMetallicRoughness": {"baseColorTexture": file.picture(png(picture(colours))), "roughnessFactor": 0.9, "metallicFactor": 0}})
    for v, shape in enumerate(shapes):
        r = np.random.default_rng(number * 100 + v)
        blocks = shape(r)
        o, normal, light = mesh(blocks, r)
        much = min(1, 0.25 + len(blocks) / 16) if name != "pebbles" else 0.12
        for level, triangles in (("near", 5200), ("mid", 1100), ("far", 220)):
            places, normals, uv, colour, corners = simple(o, triangles * much, normal, light, 3.4)
            s = Shape()
            s.add(places, normals, uv, np.zeros((len(places), 2)), colour, corners)
            file.mesh(f"{v}.{level}", [(look, s.done())])
            print(f"  {name} {v}.{level}: {len(s.triangles)} triangles, {len(s.places)} corners, up to {places.max(0).round(1)}")
        bpy.data.objects.remove(o)
    file.save(f"{assets}/things/{name}.glb")
