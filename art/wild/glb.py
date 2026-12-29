# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Pictures and glTF files for `trees.py` and `rocks.py`, which run in Blender."""
import json
import struct
import zlib
import bpy
import numpy as np


def load(path):
    """A picture's pixels as in the file, from the top, 0 to 1."""
    image = bpy.data.images.load(path, check_existing=False)
    image.colorspace_settings.name = "Non-Color"
    image.alpha_mode = "CHANNEL_PACKED"
    wide, high = image.size
    pixels = np.empty(wide * high * 4, np.float32)
    image.pixels.foreach_get(pixels)
    bpy.data.images.remove(image)
    return pixels.reshape(high, wide, 4)[::-1].copy()


def half(picture):
    h, w = (n // 2 * 2 for n in picture.shape[:2])
    p = picture[:h, :w]
    return (p[::2, ::2] + p[1::2, ::2] + p[::2, 1::2] + p[1::2, 1::2]) / 4


def png(picture):
    """The bytes of a PNG file; every pixel as the difference to the one on its left."""
    pixels = (np.clip(picture, 0, 1) * 255 + 0.5).astype(np.uint8)
    high, wide, parts = pixels.shape
    rows = pixels.reshape(high, -1)
    less = rows.copy()
    less[:, parts:] -= rows[:, :-parts]
    data = np.concatenate([np.ones((high, 1), np.uint8), less], 1).tobytes()

    def chunk(name, data):
        return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))
    head = struct.pack(">IIBBBBB", wide, high, 8, {3: 2, 4: 6}[parts], 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(data, 6)) + chunk(b"IEND", b"")


class File:
    def __init__(self):
        self.data = bytearray()
        self.json = {"asset": {"version": "2.0", "generator": "wusel"}, "scene": 0, "scenes": [{"nodes": []}]}

    def add(self, name, value):
        self.json.setdefault(name, []).append(value)
        return len(self.json[name]) - 1

    def view(self, data):
        self.data += bytes(-len(self.data) % 4)
        at = len(self.data)
        self.data += data
        return self.add("bufferViews", {"buffer": 0, "byteOffset": at, "byteLength": len(data)})

    def picture(self, data):
        image = self.add("images", {"bufferView": self.view(data), "mimeType": "image/png"})
        return {"index": self.add("textures", {"source": image})}

    def numbers(self, rows, kind, normalized=False):
        rows = np.ascontiguousarray(rows)
        code = {"f4": 5126, "u1": 5121, "u4": 5125, "u2": 5123}[rows.dtype.str[1:]]
        of = {"bufferView": self.view(rows.tobytes()), "componentType": code, "count": len(rows), "type": kind}
        if normalized:
            of["normalized"] = True
        if kind == "VEC3":
            of["min"], of["max"] = rows.min(0).tolist(), rows.max(0).tolist()
        return self.add("accessors", of)

    def mesh(self, name, parts):
        """`parts`: material and [`Shape`]."""
        primitives = []
        for material, s in parts:
            if not len(s.triangles):
                continue
            has = {
                "POSITION": self.numbers(s.places.astype("<f4"), "VEC3"),
                "NORMAL": self.numbers(s.normals.astype("<f4"), "VEC3"),
                "TEXCOORD_0": self.numbers(s.uv.astype("<f4"), "VEC2"),
                "TEXCOORD_1": self.numbers(s.uv2.astype("<f4"), "VEC2"),
                "COLOR_0": self.numbers((np.clip(s.colour, 0, 1) * 255 + 0.5).astype(np.uint8), "VEC4", True),
            }
            indices = s.triangles.reshape(-1).astype("<u4" if len(s.places) > 65535 else "<u2")
            primitives.append({"attributes": has, "indices": self.numbers(indices, "SCALAR"), "material": material})
        mesh = self.add("meshes", {"name": name, "primitives": primitives})
        self.json["scenes"][0]["nodes"].append(self.add("nodes", {"name": name, "mesh": mesh}))

    def save(self, path):
        self.data += bytes(-len(self.data) % 4)
        self.json["buffers"] = [{"byteLength": len(self.data)}]
        text = json.dumps(self.json, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        size = 12 + 8 + len(text) + 8 + len(self.data)
        with open(path, "wb") as f:
            f.write(struct.pack("<4sII", b"glTF", 2, size) + struct.pack("<I4s", len(text), b"JSON") + text)
            f.write(struct.pack("<I4s", len(self.data), b"BIN\0") + self.data)


class Shape:
    """Vertices and triangles that are collected."""

    def __init__(self):
        self.lists = [[] for _ in range(6)]
        self.count = 0

    def add(self, places, normals, uv, uv2, colour, triangles):
        n = len(places)
        colour = np.broadcast_to(colour, (n, 4))
        for list, rows in zip(self.lists, (places, normals, uv, uv2, colour, np.asarray(triangles) + self.count)):
            list.append(np.asarray(rows))
        self.count += n

    def done(self):
        empty = ((0, 3), (0, 3), (0, 2), (0, 2), (0, 4), (0, 3))
        rows = [np.concatenate(l) if l else np.zeros(e) for l, e in zip(self.lists, empty)]
        self.places, self.normals, self.uv, self.uv2, self.colour, self.triangles = rows
        return self
