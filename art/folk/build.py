# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes the files of our houses: PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python build.py -- FOLDER [roman-winery …]

A house is FOLDER/houses/<people>-<house>.glb and beside it a .json with what moves, where it smokes and where one goes
in. Its materials are named after the pictures of The Settlers II - 10th Anniversary that they are painted with
(`paint:buildings/pb_r_mill01.dds`), which whoever shows the house takes from the game. The only picture in the file tells
how much of the sky each place sees."""
import importlib
import json
import math
import os
import sys
import time
from pathlib import Path
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(os.path.dirname(HERE), "wild")]
from glb import File, Shape, png  # noqa: E402

PEOPLES = ("roman", "african", "chinese")
WIDE = 256      # of the picture with the light, and at most as high
FINE = 7.0      # pixels of it for a unit, if they fit
WAYS = 160      # into which one looks for the sky
NEAR, FAR = 1.5, 9.0    # what is farther away takes less light: it is bright itself


def around(many):
    """As many directions, evenly."""
    k = np.arange(many) + .5
    y, a = 1 - 2 * k / many, k * math.pi * (1 + math.sqrt(5))
    r = np.sqrt(1 - y * y)
    return np.stack([np.cos(a) * r, y, np.sin(a) * r], 1)


def fan(face):
    return [(0, i, i + 1) for i in range(1, len(face.points) - 1)]


class Sheet:
    """Faces that lie beside each other in the picture."""

    def __init__(self, faces):
        self.faces = faces
        lies = np.concatenate([f.lies for f in faces])
        self.low, self.size = lies.min(0), np.maximum(lies.max(0) - lies.min(0), 1e-6)

    def pixels(self, fine):
        # (the middle of the first and of the last pixel lie on its edges)
        self.many = np.maximum(np.ceil(self.size * fine).astype(int) + 1, 2)

    def places(self):
        """Place and normal for each pixel, of the nearest triangle."""
        w, h = self.many
        x, y = np.meshgrid(np.linspace(0, 1, w), np.linspace(0, 1, h))
        at = np.stack([x.ravel(), y.ravel()], 1) * self.size + self.low
        best, places, normals = np.full(len(at), np.inf), np.zeros((len(at), 3)), np.zeros((len(at), 3))
        for f in self.faces:
            for three in fan(f):
                a, b, c = (f.lies[i] for i in three)
                m = np.array([b - a, c - a]).T
                if abs(np.linalg.det(m)) < 1e-9:
                    continue
                uv = (at - a) @ np.linalg.inv(m).T
                parts = np.stack([1 - uv[:, 0] - uv[:, 1], uv[:, 0], uv[:, 1]], 1)
                parts = np.maximum(parts, 0)
                parts /= parts.sum(1, keepdims=True)
                off = np.linalg.norm(parts @ np.stack([a, b, c]) - at, axis=1)
                take = off < best - 1e-7
                best[take] = off[take]
                places[take] = (parts @ f.points[list(three)])[take]
                normals[take] = (parts @ f.normals[list(three)])[take]
        return places, normals / np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-9)


def pack(sheets):
    """Puts them beside each other in rows, as fine as they fit."""
    fine = FINE
    while True:
        for s in sheets:
            s.pixels(fine)
            s.over = s.many[1] > s.many[0]     # lying down
        if all(max(s.many) <= WIDE for s in sheets):
            x = y = high = 0
            for s in sorted(sheets, key=lambda s: (-min(s.many), -max(s.many))):
                w, h = s.many[::-1] if s.over else s.many
                if x + w > WIDE:
                    x, y, high = 0, y + high, 0
                s.at = x, y
                x, high = x + w, max(high, h)
            if y + high <= WIDE:
                tall = 1
                while tall < y + high:
                    tall *= 2
                return fine, tall
        fine *= .95


def light(sheets, tree, tall):
    ways = around(WAYS)
    picture = np.ones((tall, WIDE), np.float32)
    for s in sheets:
        places, normals = s.places()
        open_ = np.zeros(len(places))
        inside = np.zeros(len(places), bool)
        for i, (p, n) in enumerate(zip(places, normals)):
            seen = ways @ n
            o = Vector(p + n * .02)
            total = got = behind = 0.0
            for k in np.nonzero(seen > .05)[0]:
                share = seen[k]
                total += share
                _, normal, _, far = tree.ray_cast(o, Vector(ways[k]), FAR)
                if far is None:
                    got += share
                    continue
                behind += share if normal.dot(Vector(ways[k])) > 0 and far < NEAR else 0
                got += share * max(far - NEAR, 0) / (FAR - NEAR)
            open_[i], inside[i] = got / max(total, 1e-9), behind > .5 * total
        # What lies within something else is as light as what is seen beside it
        w, h = s.many
        open_, inside = open_.reshape(h, w), inside.reshape(h, w)
        if inside.any() and not inside.all():
            seen = np.argwhere(~inside)
            for y, x in np.argwhere(inside):
                near = seen[np.argmin(((seen - (y, x)) ** 2).sum(1))]
                open_[y, x] = open_[tuple(near)]
        x, y = s.at
        if s.over:
            open_ = open_.T
        picture[y:y + open_.shape[0], x:x + open_.shape[1]] = open_
    return picture


def ends(faces):
    """The lowest and the highest corner of what is the house itself, not of what stands around it."""
    cells = {}
    for f in faces:
        for three in fan(f):
            p = f.points[list(three)]
            for a in np.linspace(0, 1, 7):
                for b in np.linspace(0, 1 - a, 7):
                    x, y, z = p[0] * (1 - a - b) + p[1] * a + p[2] * b
                    key = (math.floor(x * 4), math.floor(z * 4))
                    cells[key] = max(cells.get(key, 0), y)
    top = max(cells.values())
    # (a chimney or a mast alone isn't a house)
    walls = sorted(cells.values())[int(len(cells) * .8)]
    there = np.array([k for k, y in cells.items() if y > .42 * walls]) / 4
    (x0, z0), (x1, z1) = there.min(0), there.max(0) + .25
    return [[round(float(v), 3) for v in corner] for corner in ((x0, 0, z0), (x1, top, z1))]


def write(house, name, folder):
    start = time.time()
    by = {}
    for f in house.faces:
        by.setdefault(f.sheet, []).append(f)
    sheets = {k: Sheet(faces) for k, faces in by.items()}
    fine, tall = pack(list(sheets.values()))
    points, triangles = [], []
    for f in house.faces:
        if f.solid and f.part == "still":
            triangles += [tuple(len(points) + i for i in three) for three in fan(f)]
            points += [tuple(p) for p in f.points]
    # The ground, for whoever looks down through a gap
    tree = BVHTree.FromPolygons(points, triangles)
    picture = light(sheets.values(), tree, tall)

    file, materials, meshes, count = File(), {}, {}, 0
    shade = file.picture(png(np.repeat(picture[..., None], 3, 2)))
    for f in house.faces:
        if f.picture not in materials:
            materials[f.picture] = file.add("materials", {
                "name": f"paint:buildings/{f.picture}.dds", "occlusionTexture": shade | {"texCoord": 1},
                "pbrMetallicRoughness": {"metallicFactor": 0, "roughnessFactor": 1}})
        shape = meshes.setdefault(f.part, {}).setdefault(materials[f.picture], Shape())
        s = sheets[f.sheet]
        at = (f.lies - s.low) / s.size * (s.many - 1)
        at = (at[:, ::-1] if s.over else at) + s.at + .5
        shape.add(f.points, f.normals, f.uv / 512, at / (WIDE, tall), (*f.tint, 1), fan(f))
        count += len(f.points) - 2
    # Corners that are the same are there once
    for parts in meshes.values():
        for shape in parts.values():
            shape.done()
            rows = np.concatenate([shape.places, shape.normals, shape.uv, shape.uv2, shape.colour], 1).round(5)
            _, first, number = np.unique(rows, axis=0, return_index=True, return_inverse=True)
            for what in ("places", "normals", "uv", "uv2", "colour"):
                setattr(shape, what, getattr(shape, what)[first])
            shape.triangles = number.reshape(-1)[shape.triangles]
    order = ["still"] + [n for n in ("door", *sorted(set(meshes) - {"still", "door"})) if n in meshes]
    for part in order:
        file.mesh(part, sorted(meshes[part].items()))
    os.makedirs(f"{folder}/houses", exist_ok=True)
    file.save(f"{folder}/houses/{name}.glb")
    near = lambda list: [round(float(v), 4) for v in list]
    told = {
        "ends": ends([f for f in house.faces if f.part == "still"]), "entry": near(house.entry),
        "moves": {n: {"kind": m.kind, "at": near(m.at), "axis": near(m.axis), "far": m.far, "seconds": m.seconds} for n, m in house.moves.items()},
        "bursts": house.bursts,
    }
    if house.flags:
        told["flags"] = house.flags
    Path(f"{folder}/houses/{name}.json").write_text(json.dumps(told, indent=1) + "\n")
    print(f"{name}: {count} triangles, {len(sheets)} sheets, light {WIDE}x{tall} at {fine:.1f} pixels a unit, ends {told['ends']}, {time.time() - start:.0f} s", flush=True)


def main():
    folder, *wanted = sys.argv[sys.argv.index("--") + 1:]
    for people in PEOPLES:
        # `roman.py` and whatever else begins with that word: `roman_town.py` …
        houses = {}
        for file in sorted(Path(HERE).glob(f"{people}*.py")):
            more = importlib.import_module(file.stem).HOUSES
            assert not houses.keys() & more.keys(), f"{file.name} makes a house that another file makes"
            houses |= more
        for house, make in houses.items():
            name = f"{people}-{house}"
            if not wanted or name in wanted or people in wanted:
                write(make(), name, folder)


main()
