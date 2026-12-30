# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes animals that no set of models has: blender -b --factory-startup --python beasts.py -- FOLDER [fox sheep …]
Each becomes `beasts/<name>.glb` with bones and three movements: `stand`, `walk` and `die`. It looks along +z, y is up, a
person beside it is 2.5 high. The body is put together from balls and what lies between them, which also says what hangs
on which bone; the coat is painted by a function of the place; the feet are led along the ground, and the legs follow."""
import math
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, str(Path(__file__).resolve().parent))
import glb  # noqa: E402

SIDE = 512      # of the picture of the coat
V = np.array


def noise(p, seed=0):
    """From 0 to 1, smooth, about one hill for each unit."""
    cell = np.floor(p).astype(np.int64)
    part = p - cell
    part = part * part * (3 - 2 * part)

    def dice(c):
        n = (c[:, 0] * 73856093) ^ (c[:, 1] * 19349663) ^ (c[:, 2] * 83492791) ^ (seed * 2654435761)
        n = (n ^ (n >> 13)) * 1274126177 & 0xFFFFFFFF
        return ((n ^ (n >> 16)) & 0xFFFF) / 65535
    total = 0
    for corner in range(8):
        by = V([corner & 1, corner >> 1 & 1, corner >> 2 & 1])
        total = total + dice(cell + by) * np.prod(np.where(by, part, 1 - part), 1)
    return total


def curls(p, seed=0):
    """How far it is to the middle of the nearest curl, from 0 to about 1."""
    cell = np.floor(p).astype(np.int64)
    near = np.full(len(p), 9.0)
    for i in range(27):
        c = cell + V([i % 3 - 1, i // 3 % 3 - 1, i // 9 - 1])
        middle = [noise(c + 0.0, seed + k) for k in range(3)]
        near = np.minimum(near, np.linalg.norm(c + np.stack(middle, 1) - p, axis=1))
    return near


def step(low, high, x):
    t = np.clip((x - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, part):
    return a + (V(b) - a) * part[:, None]


class Beast:
    """What a kind of animal says of itself: its `joints` (name, the one it hangs on, place), its `lumps` (joint, from,
    how thick, to, how thick, how wide for its height), and how it looks and moves."""
    fine = 0.016
    triangles = 2400
    smooth = 6
    pace = dict(seconds=1.0, far=1.0, duty=0.6, lift=0.1, low=0.03, order=(0.0, 0.5, 0.75, 0.25))

    def __init__(self):
        self.joints, self.lumps = [], []
        self.build()
        self.names = [j[0] for j in self.joints]
        self.above = [self.names.index(j[1]) if j[1] else None for j in self.joints]
        self.rest = V([j[2] for j in self.joints], float)

    def joint(self, name, on, at):
        self.joints.append((name, on, at))

    def lump(self, joint, a, ra, b=None, rb=None, wide=1.0):
        self.lumps.append((joint, V(a, float), ra, V(a if b is None else b, float), ra if rb is None else rb, wide))

    def leg(self, name, on, side, places, sizes):
        """Five places from the shoulder or hip to the toes."""
        places = [(side * x, y, z) for x, y, z in places]
        parts = [f"upper.{name}", f"lower.{name}", f"shank.{name}", f"foot.{name}"]
        for i, part in enumerate(parts):
            self.joint(part, parts[i - 1] if i else on, places[i])
            self.lump(part, places[i], sizes[i], places[i + 1], sizes[i + 1])

    # Shape

    def far(self, p):
        """How far each place is from each lump's surface, about."""
        out = []
        for _, a, ra, b, rb, wide in self.lumps:
            q, a, b = p / [wide, 1, 1], a / [wide, 1, 1], b / [wide, 1, 1]
            along = b - a
            t = np.clip((q - a) @ along / max(along @ along, 1e-9), 0, 1)
            out.append(np.linalg.norm(q - a - t[:, None] * along, axis=1) - (ra + (rb - ra) * t))
        return np.stack(out, 1)

    def holds(self, p, soft):
        """For each place its bones and how much of it is on each."""
        far = self.far(p)
        near = far - far.min(1, keepdims=True)
        parts = np.zeros((len(p), len(self.names)))
        for i, lump in enumerate(self.lumps):
            j = self.names.index(lump[0])
            parts[:, j] = np.maximum(parts[:, j], np.clip(1 - near[:, i] / soft, 0, 1) ** 2)
        order = np.argsort(-parts, 1)[:, :4]
        parts = np.take_along_axis(parts, order, 1)
        parts = np.round(parts / parts.sum(1, keepdims=True) * 255).astype(int)
        parts[:, 0] += 255 - parts.sum(1)
        # (what has fewer bones than four: the first one again, with nothing on it)
        more = [(0, 0), (0, 4 - order.shape[1])]
        order, parts = np.pad(order, more), np.pad(parts, more)
        return order.astype(np.uint8), parts.astype(np.uint8)

    def shape(self):
        whole = bmesh.new()
        ball = bmesh.new()
        bmesh.ops.create_icosphere(ball, subdivisions=3, radius=1)
        ball = [v.co.copy() for v in ball.verts]
        for _, a, ra, b, rb, wide in self.lumps:
            one = bmesh.new()
            for at, size in ((a, ra), (b, rb)):
                for v in ball:
                    one.verts.new(Vector(at) + Vector((v.x * wide, v.y, v.z)) * size)
            out = bmesh.ops.convex_hull(one, input=one.verts)
            inside = {g for g in out["geom_interior"] + out["geom_unused"] if isinstance(g, bmesh.types.BMVert)}
            bmesh.ops.delete(one, geom=list(inside))
            piece = bpy.data.meshes.new("piece")
            one.to_mesh(piece)
            whole.from_mesh(piece)
        mesh = bpy.data.meshes.new("beast")
        whole.to_mesh(mesh)
        of = bpy.data.objects.new("beast", mesh)
        bpy.context.scene.collection.objects.link(of)
        bpy.context.view_layer.objects.active = of
        of.select_set(True)

        def change(kind, **with_):
            modifier = of.modifiers.new("change", kind)
            for name, value in with_.items():
                setattr(modifier, name, value)
            bpy.ops.object.modifier_apply(modifier="change")
        change("REMESH", mode="VOXEL", voxel_size=self.fine)
        change("SMOOTH", factor=0.5, iterations=self.smooth)
        places = np.empty(len(of.data.vertices) * 3)
        of.data.vertices.foreach_get("co", places)
        normals = np.empty(len(places))
        of.data.vertices.foreach_get("normal", normals)
        places, normals = places.reshape(-1, 3), normals.reshape(-1, 3)
        of.data.vertices.foreach_set("co", (places + normals * self.rough(places)[:, None]).ravel())
        of.data.update()
        change("TRIANGULATE")
        change("DECIMATE", ratio=self.triangles / len(of.data.polygons), use_symmetry=False)
        change("TRIANGULATE")
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=1.2, island_margin=0.006)
        bpy.ops.object.mode_set(mode="OBJECT")
        return of.data

    def rough(self, p):
        return np.zeros(len(p))

    # Movements: for a time, how each joint is turned against the one it hangs on (about x, y and z), and how far the
    # first one is from its place

    def legs(self, turns, moved, feet):
        """Turns the legs so that each foot is where `feet` says: from its place, and how the shank leans."""
        def about(angle, v):
            c, s = math.cos(angle), math.sin(angle)
            return V([v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c])

        def angle(v):
            return math.atan2(v[2], v[1])
        turned, place = {}, {}
        for i, name in enumerate(self.names):
            on = self.above[i]
            if on is None:
                turned[name], place[name] = turns.get(name, (0, 0, 0))[0], self.rest[i] + moved
            elif "." not in name or name.startswith("tail"):
                up = self.names[on]
                turned[name] = turned[up] + turns.get(name, (0, 0, 0))[0]
                place[name] = place[up] + about(turned[up], self.rest[i] - self.rest[on])
        for foot, (dy, dz, lean, roll) in feet.items():
            upper, lower, shank, sole = (self.names.index(f"{part}.{foot}") for part in ("upper", "lower", "shank", "foot"))
            on = self.names[self.above[upper]]
            hip = place[on] + about(turned[on], self.rest[upper] - self.rest[self.above[upper]])
            bones = [self.rest[b] - self.rest[a] for a, b in ((upper, lower), (lower, shank), (shank, sole))]
            goal = self.rest[sole] + V([0, dy, dz])
            ankle = goal - about(lean, bones[2])
            way = ankle - hip
            way[0] = 0
            a, b = (np.linalg.norm(bone[1:]) for bone in bones[:2])
            long = min(max(np.linalg.norm(way), abs(a - b) + 1e-3), (a + b) * 0.999)
            bend = math.acos(min(max((a * a + long * long - b * b) / (2 * a * long), -1), 1))
            rest = angle(bones[0]) - angle(bones[0] + bones[1])
            rest = (rest + math.pi) % (2 * math.pi) - math.pi
            first = angle(way) + math.copysign(bend, rest)
            knee = hip + V([0, a * math.cos(first), a * math.sin(first)])
            end = hip + way / max(np.linalg.norm(way), 1e-9) * long
            now = [turned[on], first - angle(bones[0]), angle(end - knee) - angle(bones[1]), lean, roll]
            for part, (before, after) in zip((upper, lower, shank, sole), zip(now, now[1:])):
                turns[self.names[part]] = ((after - before + math.pi) % (2 * math.pi) - math.pi, 0, 0)
        return turns, moved

    def gait(self, t):
        """`t` from 0 to 1 of two steps."""
        p = self.pace
        feet = {}
        for foot, begins in zip(("fl", "fr", "hl", "hr"), p["order"]):
            u = (t - begins) % 1.0
            reach = p["far"] * p["duty"] / 2
            fore = foot[0] == "f"
            if u < p["duty"]:
                on = u / p["duty"]
                dy, dz = 0.0, reach * (1 - 2 * on)
                lean, roll = -dz * p.get("lean", 0.9) / self.high, 0.0
            else:
                off = (u - p["duty"]) / (1 - p["duty"])
                soft = off * off * (3 - 2 * off)
                dz = reach * (2 * soft - 1)
                up = math.sin(math.pi * off)
                dy = p["lift"] * up * (1.15 - 0.3 * off)
                lean = -dz * p.get("lean", 0.9) / self.high + (0.9 if fore else 0.45) * p.get("fold", 1.0) * math.sin(math.pi * min(1, off * 1.25))
                roll = 0.5 * p.get("fold", 1.0) * math.sin(math.pi * min(1, off * 1.4))
            feet[foot] = (dy, dz, lean, roll)
        return feet

    def walk(self, t):
        two, p = 2 * math.pi * t, self.pace
        turns = {
            "body": (0.02 * math.sin(2 * two), 0, 0),
            "chest": (0.025 * math.sin(2 * two + 1), 0.04 * math.sin(two), 0),
            "neck": (0.05 * math.sin(2 * two + 0.6), -0.03 * math.sin(two), 0),
            "head": (-0.05 * math.sin(2 * two + 0.3), -0.02 * math.sin(two), 0),
            "tail": (0.05 * math.sin(2 * two), 0.18 * math.sin(two), 0),
            "tail.end": (0.08 * math.sin(2 * two - 0.8), 0.25 * math.sin(two - 0.9), 0),
        }
        return self.legs(turns, V([0, -p["low"] + 0.012 * self.high * math.cos(2 * two), 0]), self.gait(t))

    def stand(self, t):
        turns = self.idle(t)
        still = {foot: (0, 0, 0, 0) for foot in ("fl", "fr", "hl", "hr")}
        return self.legs(turns, V([0, -0.004 * self.high * (1 + math.sin(self.breaths * 2 * math.pi * t)), 0]), still)

    def die(self, t):
        """Its legs give way, then it lies on its side."""
        fold, fall = (float(step(a, b, V(t))) for a, b in ((0, 0.6), (0.2, 0.85)))
        bounce = 0.05 * math.sin(math.pi * float(np.clip((t - 0.85) / 0.15, 0, 1)))
        turns = {
            "body": (0, 0, (1.5 - bounce) * fall),
            "neck": (0.35 * fold, 0, 0.12 * fall),
            "head": (0.25 * fold, 0, 0.1 * fall),
            "tail": (-0.3 * fold, 0, 0),
            "tail.end": (0.2 * fold, 0, 0),
        }
        for i, foot in enumerate(("fl", "fr", "hl", "hr")):
            more = 1.0 - 0.25 * (i % 2)
            if foot[0] == "f":
                parts = (-0.45, 0.75, 0.5, 0.35)
            else:
                parts = (-0.35, 0.55, -0.5, 0.3)
            for part, by in zip(("upper", "lower", "shank", "foot"), parts):
                turns[f"{part}.{foot}"] = (by * fold * more, 0, 0)
        first = self.rest[0]
        return turns, V([first[1] * 0.35 * fall, (self.thick - first[1]) * fall - 0.05 * fold * (1 - fall), 0])

    clips = {"walk": (24, True), "stand": (10, True), "die": (20, False)}
    seconds = {"stand": 8.0, "die": 1.1}
    breaths = 3


class Fox(Beast):
    high, thick = 0.62, 0.17
    pace = dict(seconds=0.62, far=1.05, duty=0.5, lift=0.12, low=0.035, order=(0.0, 0.5, 0.5, 0.0), fold=1.1)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.70, -0.42))
        joint("chest", "body", (0, 0.72, 0.05))
        joint("neck", "chest", (0, 0.80, 0.40))
        joint("head", "neck", (0, 1.02, 0.60))
        joint("tail", "body", (0, 0.74, -0.62))
        joint("tail.end", "tail", (0, 0.57, -0.95))
        lump("body", (0, 0.72, -0.45), 0.165, (0, 0.72, -0.08), 0.150, 0.86)
        lump("chest", (0, 0.72, -0.08), 0.150, (0, 0.70, 0.26), 0.190, 0.80)
        lump("neck", (0, 0.76, 0.34), 0.165, (0, 0.99, 0.57), 0.115, 0.9)
        lump("head", (0, 1.04, 0.62), 0.122, (0, 1.02, 0.70), 0.108, 1.08)
        lump("head", (0, 1.01, 0.74), 0.068, (0, 0.965, 0.96), 0.030)
        for side in (1, -1):
            lump("head", (side * 0.07, 0.985, 0.68), 0.062)
            lump("head", (side * 0.075, 1.13, 0.58), 0.048, (side * 0.105, 1.30, 0.565), 0.012, 0.8)
        lump("tail", (0, 0.74, -0.60), 0.050, (0, 0.57, -0.95), 0.118)
        lump("tail.end", (0, 0.57, -0.95), 0.118, (0, 0.46, -1.22), 0.096)
        lump("tail.end", (0, 0.46, -1.22), 0.096, (0, 0.44, -1.42), 0.020)
        fore = [(0.095, 0.62, 0.27), (0.10, 0.42, 0.19), (0.10, 0.19, 0.25), (0.10, 0.045, 0.265), (0.10, 0.032, 0.33)]
        hind = [(0.095, 0.66, -0.44), (0.105, 0.44, -0.30), (0.10, 0.24, -0.52), (0.10, 0.045, -0.47), (0.10, 0.032, -0.40)]
        for name, side in (("l", 1), ("r", -1)):
            self.leg("f" + name, "chest", side, fore, (0.095, 0.052, 0.034, 0.033, 0.030))
            self.leg("h" + name, "body", side, hind, (0.130, 0.068, 0.033, 0.033, 0.030))

    def idle(self, t):
        two = 2 * math.pi * t
        look = float(step(0.15, 0.25, V(t)) - step(0.45, 0.55, V(t)))
        other = float(step(0.60, 0.68, V(t)) - step(0.88, 0.96, V(t)))
        return {
            "neck": (0.10 * other, 0.30 * look - 0.25 * other, 0),
            "head": (0.18 * other + 0.03 * math.sin(3 * two), 0.45 * look - 0.35 * other, 0.12 * look),
            "tail": (0.03 * math.sin(3 * two), 0.12 * math.sin(2 * two), 0),
            "tail.end": (0.04 * math.sin(3 * two), 0.25 * math.sin(2 * two - 0.8), 0),
        }

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.80, 0.36, 0.10]), (len(p), 1))
        c = mix(c, [0.55, 0.22, 0.07], step(0.5, 1.0, n[:, 1]) * step(0.62, 0.8, y) * (z < 0.5) * 0.7)
        head, tail = on == "head", np.char.startswith(on, "tail")
        leg = np.char.startswith(on, "f") | np.char.startswith(on, "s") | np.char.startswith(on, "l")
        white = V([0.93, 0.89, 0.82])
        # Throat, chest and belly
        under = step(0.15, 0.75, -n[:, 1] + 0.55 * np.clip(n[:, 2], 0, 1) * (z > 0.3) * (y < 0.95) * step(0.12, 0.04, x))
        c = mix(c, white, under * ~tail * ~leg * (y > 0.5))
        # Cheeks and muzzle
        c = mix(c, white, head * step(1.02, 0.985, y + 0.10 * (z - 0.75)) * step(0.60, 0.70, z))
        c = mix(c, white, tail * step(-1.17, -1.25, z + 0.04 * noise(p * 30)))
        c = mix(c, [0.10, 0.07, 0.06], leg * step(0.40, 0.26, y + 0.05 * noise(p * 25)))
        # Ears: dark behind, light inside
        ear = head & (y > 1.145)
        c = mix(c, [0.12, 0.08, 0.06], ear * step(0.1, -0.1, n[:, 2]))
        c = mix(c, [0.85, 0.72, 0.60], ear * step(0.1, 0.4, n[:, 2]) * step(1.27, 1.22, y))
        return c

    eyes = ((0.072, 1.055, 0.735), 0.019, (0.55, 0.33, 0.06))
    nose = ((0, 0.978, 0.985), 0.027)
    fur = (55, 55, 14, 0.30)


class Sheep(Beast):
    high, thick = 0.72, 0.33
    fine, smooth, triangles = 0.02, 4, 3000
    pace = dict(seconds=1.05, far=0.78, duty=0.62, lift=0.09, low=0.02, order=(0.75, 0.25, 0.0, 0.5), fold=0.9)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.86, -0.40))
        joint("chest", "body", (0, 0.90, 0.05))
        joint("neck", "chest", (0, 0.98, 0.48))
        joint("head", "neck", (0, 1.20, 0.74))
        joint("tail", "body", (0, 0.98, -0.78))
        joint("tail.end", "tail", (0, 0.84, -0.86))
        lump("body", (0, 0.88, -0.46), 0.335, (0, 0.90, -0.05), 0.365)
        lump("chest", (0, 0.90, -0.05), 0.365, (0, 0.86, 0.36), 0.330)
        lump("neck", (0, 0.96, 0.48), 0.235, (0, 1.16, 0.70), 0.165)
        lump("head", (0, 1.26, 0.72), 0.135, (0, 1.22, 0.76), 0.125)
        lump("head", (0, 1.18, 0.82), 0.108, (0, 1.05, 1.03), 0.068, 0.9)
        for side in (1, -1):
            lump("head", (side * 0.10, 1.22, 0.76), 0.040, (side * 0.27, 1.17, 0.73), 0.022)
        lump("tail", (0, 0.98, -0.76), 0.085, (0, 0.84, -0.86), 0.072)
        lump("tail.end", (0, 0.84, -0.86), 0.072, (0, 0.66, -0.87), 0.050)
        fore = [(0.17, 0.72, 0.36), (0.17, 0.52, 0.30), (0.17, 0.28, 0.37), (0.17, 0.065, 0.375), (0.17, 0.045, 0.425)]
        hind = [(0.17, 0.74, -0.46), (0.18, 0.53, -0.32), (0.175, 0.32, -0.52), (0.175, 0.065, -0.47), (0.175, 0.045, -0.42)]
        for name, side in (("l", 1), ("r", -1)):
            self.leg("f" + name, "chest", side, fore, (0.150, 0.080, 0.046, 0.048, 0.046))
            self.leg("h" + name, "body", side, hind, (0.200, 0.105, 0.046, 0.048, 0.046))

    def wool(self, p):
        """Not on the face, the ears and the legs."""
        far = self.far(p)
        on = V([self.lumps[i][0] for i in far.argmin(1)])
        head = on == "head"
        face = head & ((p[:, 2] + 0.35 * (1.24 - p[:, 1]) > 0.795) | (np.abs(p[:, 0]) > 0.135))
        leg = step(0.60, 0.48, p[:, 1])
        return np.where(face, 0.0, 1.0) * (1 - leg)

    def rough(self, p):
        return self.wool(p) * (0.045 - 0.075 * curls(p * 9.0, 3) + 0.03 * noise(p * 4, 5))

    def idle(self, t):
        two = 2 * math.pi * t
        down = float(step(0.10, 0.24, V(t)) - step(0.72, 0.84, V(t)))
        chews = math.sin(12 * two) * (0.3 + 0.7 * down)
        return {
            "chest": (0.10 * down, 0, 0),
            "neck": (1.05 * down, 0.10 * math.sin(two) * down, 0),
            "head": (0.10 * down + 0.03 * chews, 0.25 * math.sin(two) * (1 - down) + 0.12 * math.sin(3 * two) * down, 0),
            "tail": (0, 0.25 * math.sin(9 * two) * max(0, math.sin(two)), 0),
        }

    def coat(self, p, n, on):
        wool = self.wool(p)
        c = np.tile(V([0.24, 0.19, 0.16]), (len(p), 1))
        c = mix(c, [0.36, 0.29, 0.24], step(0.0, 0.9, n[:, 1]))
        c = mix(c, [0.09, 0.07, 0.06], step(0.10, 0.07, p[:, 1]))
        white = np.tile(V([0.93, 0.90, 0.81]), (len(p), 1))
        white *= (1.08 - 0.36 * curls(p * 9.0, 3))[:, None]
        white = mix(white, [0.66, 0.58, 0.46], step(0.1, 0.9, -n[:, 1]) * 0.6)
        return c + (white - c) * step(0.3, 0.7, wool)[:, None]

    eyes = ((0.092, 1.185, 0.865), 0.018, (0.62, 0.48, 0.16))
    nose = ((0, 1.035, 1.092), 0.030)
    fur = (45, 45, 45, 0.16)


class Bear(Beast):
    high, thick = 1.15, 0.50
    fine, smooth, triangles = 0.034, 8, 2800
    pace = dict(seconds=1.25, far=1.75, duty=0.62, lift=0.18, low=0.05, order=(0.75, 0.25, 0.0, 0.5), fold=0.8, lean=0.7)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 1.18, -0.80))
        joint("chest", "body", (0, 1.20, 0.00))
        joint("neck", "chest", (0, 1.24, 0.75))
        joint("head", "neck", (0, 1.34, 1.24))
        joint("tail", "body", (0, 1.22, -1.24))
        lump("body", (0, 1.16, -0.82), 0.485, (0, 1.14, -0.15), 0.510, 0.92)
        lump("chest", (0, 1.14, -0.15), 0.510, (0, 1.16, 0.55), 0.455, 0.88)
        lump("chest", (0, 1.42, 0.40), 0.240)
        lump("neck", (0, 1.18, 0.72), 0.375, (0, 1.32, 1.20), 0.245, 0.92)
        lump("head", (0, 1.36, 1.28), 0.235, (0, 1.33, 1.42), 0.205, 1.02)
        lump("head", (0, 1.29, 1.52), 0.135, (0, 1.235, 1.80), 0.088, 0.95)
        for side in (1, -1):
            lump("head", (side * 0.175, 1.53, 1.24), 0.068)
        lump("tail", (0, 1.22, -1.24), 0.10, (0, 1.12, -1.36), 0.06)
        fore = [(0.27, 0.98, 0.56), (0.29, 0.66, 0.42), (0.29, 0.29, 0.55), (0.29, 0.12, 0.58), (0.29, 0.10, 0.79)]
        hind = [(0.26, 0.98, -0.80), (0.29, 0.62, -0.55), (0.28, 0.30, -0.88), (0.28, 0.12, -0.84), (0.28, 0.10, -0.60)]
        for name, side in (("l", 1), ("r", -1)):
            self.leg("f" + name, "chest", side, fore, (0.300, 0.205, 0.155, 0.150, 0.125))
            self.leg("h" + name, "body", side, hind, (0.370, 0.235, 0.150, 0.145, 0.120))

    def rough(self, p):
        return 0.018 * (noise(p * [9, 9, 3.5], 2) - 0.5)

    def idle(self, t):
        two = 2 * math.pi * t
        up = float(step(0.10, 0.22, V(t)) - step(0.46, 0.58, V(t)))
        down = float(step(0.62, 0.72, V(t)) - step(0.90, 0.99, V(t)))
        sniffs = 0.04 * math.sin(20 * two) * up
        return {
            "neck": (-0.28 * up + 0.45 * down, 0.22 * math.sin(two), 0),
            "head": (-0.18 * up + 0.25 * down + sniffs, 0.30 * math.sin(two) + 0.15 * math.sin(2 * two), 0),
        }

    def coat(self, p, n, on):
        c = np.tile(V([0.93, 0.90, 0.82]), (len(p), 1))
        c = mix(c, [0.80, 0.71, 0.54], step(0.0, 0.9, -n[:, 1]) * 0.75)
        c = mix(c, [0.84, 0.77, 0.62], step(0.55, 0.15, p[:, 1]) * 0.6)
        c = mix(c, [0.80, 0.74, 0.62], (on == "head") * step(1.62, 1.80, p[:, 2]) * 0.6)
        foot = np.char.startswith(on, "foot")
        claw = foot * step(0.14, 0.10, p[:, 1]) * step(0.35, 0.8, n[:, 2]) * (np.sin(np.abs(p[:, 0]) * 95) > 0.35)
        return mix(c, [0.10, 0.09, 0.09], claw * 1.0)

    eyes = ((0.118, 1.415, 1.555), 0.026, (0.10, 0.07, 0.05))
    nose = ((0, 1.268, 1.872), 0.058)
    fur = (26, 26, 7, 0.16)


class Duck(Beast):
    """A drake. It swims: y = 0 is the water, and nobody sees its feet."""
    high, thick = 0.3, 0.10
    fine, smooth, triangles = 0.011, 5, 1700
    seconds = {"walk": 2.0, "stand": 8.0, "die": 1.6}

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.10, 0.0))
        joint("neck", "body", (0, 0.20, 0.27))
        joint("head", "neck", (0, 0.44, 0.35))
        joint("tail", "body", (0, 0.17, -0.36))
        lump("body", (0, 0.08, -0.26), 0.130, (0, 0.09, 0.04), 0.200, 1.05)
        lump("body", (0, 0.09, 0.04), 0.200, (0, 0.13, 0.24), 0.150, 1.0)
        for side in (1, -1):
            lump("body", (side * 0.145, 0.15, 0.08), 0.095, (side * 0.085, 0.19, -0.38), 0.022, 0.7)
        lump("tail", (0, 0.15, -0.34), 0.080, (0, 0.235, -0.54), 0.020, 1.5)
        lump("neck", (0, 0.17, 0.25), 0.105, (0, 0.40, 0.33), 0.066)
        lump("head", (0, 0.47, 0.355), 0.092, (0, 0.46, 0.39), 0.084)
        lump("head", (0, 0.440, 0.45), 0.034, (0, 0.408, 0.565), 0.016, 2.1)

    def walk(self, t):
        two = 2 * math.pi * t
        turns = {
            "body": (0.02 * math.sin(2 * two), 0.03 * math.sin(two), 0.02 * math.sin(two)),
            "neck": (0.10 * math.sin(2 * two), 0, 0),
            "head": (-0.10 * math.sin(2 * two), 0, 0),
            "tail": (0, 0.10 * math.sin(2 * two), 0),
        }
        return turns, V([0, 0.006 * math.sin(2 * two + 1), 0])

    def stand(self, t):
        two = 2 * math.pi * t
        # It looks about, then it looks below the water
        dive = float(step(0.50, 0.58, V(t)) - step(0.76, 0.84, V(t)))
        wags = math.sin(24 * two) * float(step(0.86, 0.88, V(t)) - step(0.94, 0.97, V(t)))
        turns = {
            "body": (0.10 * dive + 0.02 * math.sin(3 * two), 0, 0.02 * math.sin(2 * two)),
            "neck": (1.15 * dive, 0.25 * math.sin(two) * (1 - dive), 0),
            "head": (0.45 * dive, 0.5 * math.sin(two) * (1 - dive) + 0.1 * math.sin(9 * two) * dive, 0),
            "tail": (-0.1 * dive, 0.4 * wags, 0),
        }
        return turns, V([0, 0.006 * math.sin(3 * two + 1), 0])

    def die(self, t):
        over = float(step(0, 0.7, V(t)))
        turns = {"body": (0, 0, 2.6 * over), "neck": (0.5 * over, 0.3 * over, 0), "head": (0.3 * over, 0, 0)}
        return turns, V([0, -0.04 * over, 0])

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.62, 0.60, 0.57]), (len(p), 1))
        c *= (0.92 + 0.12 * np.sin(z * 260 + 9 * noise(p * 20)))[:, None]
        c = mix(c, [0.36, 0.29, 0.23], step(0.22, 0.26, y + 0.05 * n[:, 1]) * (z < 0.2) * 0.85)
        # Breast, and the mirror on the wing
        c = mix(c, [0.33, 0.15, 0.09], step(0.13, 0.19, z + 0.02 * noise(p * 25)))
        far = np.hypot((z + 0.215 + 0.8 * (y - 0.180)) / 0.080, (y - 0.180) / 0.030) + (x < 0.09) * 9
        c = mix(c, [0.90, 0.89, 0.86], step(1.35, 1.20, far))
        c = mix(c, [0.10, 0.16, 0.50], step(1.02, 0.90, far))
        c = mix(c, [0.05, 0.06, 0.06], step(-0.33, -0.36, z) * 1.0)
        c = mix(c, [0.90, 0.89, 0.86], step(-0.46, -0.49, z) * 1.0)
        neck = (on == "neck") | (on == "head")
        c = mix(c, [0.03, 0.26, 0.13], neck * step(0.285, 0.295, y))
        c = mix(c, [0.02, 0.14, 0.17], neck * step(0.285, 0.295, y) * step(0.3, 0.9, n[:, 1]) * 0.6)
        c = mix(c, [0.95, 0.94, 0.92], (z > 0.15) * step(0.258, 0.264, y) * step(0.290, 0.284, y))
        return mix(c, [0.86, 0.66, 0.12], (on == "head") * step(0.462, 0.468, z + 0.08 * (y - 0.44)))

    eyes = ((0.076, 0.492, 0.408), 0.0135, (0.03, 0.02, 0.02))
    nose = None
    fur = (60, 60, 25, 0.10)


KINDS = {"fox": Fox, "sheep": Sheep, "bear": Bear, "duck": Duck}


def rows(mesh):
    """Its corners as a card wants them: which vertex, places, normals, places on the picture, triangles."""
    mesh.calc_loop_triangles()
    loops = np.empty(len(mesh.loop_triangles) * 3, int)
    mesh.loop_triangles.foreach_get("loops", loops)
    of = np.empty(len(mesh.loops), int)
    mesh.loops.foreach_get("vertex_index", of)
    uv = np.empty(len(mesh.loops) * 2, np.float32)
    mesh.uv_layers.active.data.foreach_get("uv", uv)
    places, normals = (np.empty(len(mesh.vertices) * 3) for _ in range(2))
    mesh.vertices.foreach_get("co", places)
    mesh.vertices.foreach_get("normal", normals)
    key = np.column_stack([of, np.round(uv.reshape(-1, 2) * 65535).astype(int)])[loops]
    key, triangles = np.unique(key, axis=0, return_inverse=True)
    uv = key[:, 1:] / 65535
    # (a picture begins at its top, Blender's at its bottom)
    uv[:, 1] = 1 - uv[:, 1]
    return key[:, 0], places.reshape(-1, 3), normals.reshape(-1, 3), uv, triangles.reshape(-1, 3)


def openness(mesh, places, normals, far):
    """How much of the sky and of the ground's light comes to each vertex: 1 where nothing is in the way."""
    mesh.calc_loop_triangles()
    tree = BVHTree.FromPolygons([Vector(p) for p in places], [t.vertices[:] for t in mesh.loop_triangles])
    around = [(math.acos(1 - 2 * (i + 0.5) / 96), i * 2.399963) for i in range(96)]
    around = [Vector((math.sin(a) * math.cos(b), math.cos(a), math.sin(a) * math.sin(b))) for a, b in around]
    out = np.ones(len(places))
    for i, (p, n) in enumerate(zip(places, normals)):
        n = Vector(n)
        seen, there = 0.0, 0.0
        for d in around:
            weight = n.dot(d)
            if weight > 0.05:
                there += weight
                seen += weight * (tree.ray_cast(Vector(p) + n * 0.004, d, far)[0] is None)
        out[i] = seen / max(there, 1e-6)
    return out


def paint(beast, vertex, places, normals, uv, triangles, open_):
    """The picture of its coat, pixel by pixel from the places on the model."""
    at = np.zeros((SIDE, SIDE, 3))
    way = np.zeros((SIDE, SIDE, 3))
    sky = np.zeros((SIDE, SIDE))
    there = np.zeros((SIDE, SIDE), bool)
    pixel = uv * SIDE - 0.5
    for t in triangles:
        a, b, c = pixel[t]
        size = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(size) < 1e-9:
            continue
        low = np.clip(np.floor(np.min([a, b, c], 0)).astype(int) - 1, 0, SIDE - 1)
        high = np.clip(np.ceil(np.max([a, b, c], 0)).astype(int) + 1, 0, SIDE - 1)
        x, y = np.meshgrid(np.arange(low[0], high[0] + 1), np.arange(low[1], high[1] + 1))
        v = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / size
        w = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / size
        # (half a pixel beyond the edge, too)
        inside = (v > -0.02) & (w > -0.02) & (v + w < 1.02)
        x, y, v, w = x[inside], y[inside], v[inside], w[inside]
        parts = np.stack([1 - v - w, v, w], 1)
        at[y, x], way[y, x] = parts @ places[vertex[t]], parts @ normals[vertex[t]]
        sky[y, x], there[y, x] = parts @ open_[vertex[t]], True
    p, n = at[there], way[there]
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    on = V([beast.lumps[i][0] for i in beast.far(p).argmin(1)])
    c = beast.coat(p, n, on)
    *grain, much = beast.fur
    c = c * (1 + much * (noise(p * grain, 11) - 0.5) + much * 0.7 * (noise(p * 5 / beast.high, 12) - 0.5))[:, None]
    # Eyes with a glint, and the nose
    (x, y, z), size, iris = beast.eyes
    d = np.linalg.norm(V([np.abs(p[:, 0]), p[:, 1], p[:, 2]]).T - [x, y, z], axis=1) / size
    c = mix(c, c * 0.45, step(1.9, 1.1, d))
    c = mix(c, [0.02, 0.015, 0.015], step(1.15, 1.0, d))
    c = mix(c, iris, step(0.92, 0.82, d) * step(0.45, 0.55, d))
    glint = np.linalg.norm(V([np.abs(p[:, 0]), p[:, 1], p[:, 2]]).T - [x, y + size * 0.42, z + size * 0.25], axis=1) / size
    c = mix(c, [1.0, 1.0, 1.0], step(0.34, 0.22, glint))
    if beast.nose:
        middle, size = beast.nose
        c = mix(c, [0.05, 0.04, 0.045], step(1.15, 0.85, np.linalg.norm(p - middle, axis=1) / size))
    c = np.clip(c, 0.01, 1) * (0.42 + 0.58 * sky[there])[:, None]
    picture = np.zeros((SIDE, SIDE, 3))
    picture[there] = c
    # Smaller sizes of the picture must not see what is beside it
    for _ in range(12):
        near, many = np.zeros_like(picture), np.zeros((SIDE, SIDE))
        for by in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            near += np.roll(picture * there[..., None], by, (0, 1))
            many += np.roll(there, by, (0, 1))
        new = ~there & (many > 0)
        picture[new], there = near[new] / many[new][:, None], there | new
    picture[~there] = picture[there].mean(0)
    return picture


def turn(x, y, z):
    """A quaternion: about x, then y, then z."""
    (a, b, c), (d, e, f) = ([g(n / 2) for n in (x, y, z)] for g in (math.sin, math.cos))
    return [a * e * f - d * b * c, d * b * f + a * e * c, d * e * c - a * b * f, d * e * f + a * b * c]


def make(name, folder):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    beast = KINDS[name]()
    mesh = beast.shape()
    vertex, places, normals, uv, triangles = rows(mesh)
    open_ = openness(mesh, places, normals, beast.high * 1.5)
    picture = paint(beast, vertex, places, normals, uv, triangles, open_)
    bones, parts = beast.holds(places, beast.high * 0.09)

    file = glb.File()
    coat = file.picture(glb.png(picture))
    surface = {"baseColorTexture": coat, "roughnessFactor": 0.85, "metallicFactor": 0.0}
    material = file.add("materials", {"name": name, "pbrMetallicRoughness": surface})
    has = {
        "POSITION": file.numbers(places[vertex].astype("<f4"), "VEC3"),
        "NORMAL": file.numbers(normals[vertex].astype("<f4"), "VEC3"),
        "TEXCOORD_0": file.numbers(np.round(uv * 65535).astype("<u2"), "VEC2", True),
        "JOINTS_0": file.numbers(bones[vertex], "VEC4"),
        "WEIGHTS_0": file.numbers(parts[vertex], "VEC4", True),
    }
    indices = file.numbers(triangles.reshape(-1).astype("<u2"), "SCALAR")
    body = file.add("meshes", {"name": name, "primitives": [{"attributes": has, "indices": indices, "material": material}]})

    def place(i):
        return beast.rest[i] - (0 if beast.above[i] is None else beast.rest[beast.above[i]])
    for i, joint in enumerate(beast.names):
        node = {"name": joint, "translation": [round(float(n), 5) for n in place(i)]}
        children = [k for k, on in enumerate(beast.above) if on == i]
        file.add("nodes", node | ({"children": children} if children else {}))
    unbind = np.tile(np.eye(4, dtype="<f4"), (len(beast.names), 1, 1))
    unbind[:, 3, :3] = -beast.rest
    of = file.numbers(unbind.reshape(-1, 16), "MAT4")
    skin = file.add("skins", {"joints": list(range(len(beast.names))), "inverseBindMatrices": of, "skeleton": 0})
    file.json["scenes"][0]["nodes"] = [0, file.add("nodes", {"name": name, "mesh": body, "skin": skin})]

    for clip, (rate, round_) in beast.clips.items():
        seconds = beast.seconds.get(clip) or beast.pace["seconds"]
        steps = round(seconds * rate)
        poses = [getattr(beast, clip)(i / steps) for i in range(steps + 1)]
        if round_:
            poses[-1] = poses[0]
        times = file.numbers((np.arange(steps + 1) * seconds / steps).astype("<f4"), "SCALAR")
        file.json["accessors"][times] |= {"min": [0.0], "max": [float(np.float32(seconds))]}
        moves = {"name": clip, "channels": [], "samplers": []}

        def channel(joint, path, values, kind):
            moves["samplers"].append({"input": times, "output": file.numbers(V(values).astype("<f4"), kind)})
            moves["channels"].append({"sampler": len(moves["samplers"]) - 1, "target": {"node": joint, "path": path}})
        channel(0, "translation", [beast.rest[0] + moved for _, moved in poses], "VEC3")
        for i, joint in enumerate(beast.names):
            turns = [turn(*turns.get(joint, (0, 0, 0))) for turns, _ in poses]
            if any(q != turns[0] for q in turns) or turns[0][3] != 1:
                channel(i, "rotation", turns, "VEC4")
        file.add("animations", moves)
    path = Path(folder) / "beasts" / f"{name}.glb"
    path.parent.mkdir(parents=True, exist_ok=True)
    file.save(path)
    size = path.stat().st_size // 1024
    print(f"{name}: {len(triangles)} triangles, {len(vertex)} corners, {len(beast.names)} bones, {size} kB")


if __name__ == "__main__":
    folder, *wanted = sys.argv[sys.argv.index("--") + 1:]
    for name in wanted or KINDS:
        make(name, folder)
