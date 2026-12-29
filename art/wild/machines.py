# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes what soldiers and traders of The Settlers IV push and drive: blender -b --factory-startup --python machines.py -- FOLDER [names…]
Each becomes `machines/<name>.glb` with bones and the movements `stand`, `walk` (its wheels roll) and, if it shoots, `shoot`.
It looks along +z, a person beside it is 2.5 high. Carts have shafts for a donkey, who is not in here."""
import math
import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glb  # noqa: E402
from beasts import turn  # noqa: E402
from craft import CLOTH, METAL, STONE, UP, V, WOOD, Work, dress, grain, looks, mix, rgb, unit  # noqa: E402

PI = math.pi
OAK, PINE, REDWOOD, DARKWOOD = rgb(168, 108, 56), rgb(206, 158, 92), rgb(176, 78, 36), rgb(96, 62, 38)
IRON, STEEL, BLACK, BRASS = rgb(120, 124, 134), rgb(178, 188, 202), rgb(52, 52, 58), rgb(220, 172, 70)
ROPE, LEATHER, BONE = rgb(204, 176, 120), rgb(134, 80, 44), rgb(236, 226, 200)
GREY, DARKGREY, LINEN = rgb(150, 148, 146), rgb(104, 104, 110), rgb(238, 230, 210)
GREEN = rgb(70, 92, 56)


def ease(a, b, t):
    t = min(max((t - a) / (b - a), 0.0), 1.0)
    return t * t * (3 - 2 * t)


class Machine(Work):
    """`turns(clip, t)` says for each bone how it is turned (about x, y, z, or a quaternion) and moved."""
    clips = {"stand": (1.0, 2), "walk": (2.0, 32)}
    wheels = {}     # name: how often it goes round while the first one does so `rounds` times
    rounds = 1

    def __init__(self, seed=1):
        super().__init__(1.0, seed)
        self.build()

    def rolling(self, name, at, radius, *how, on=None, **more):
        """Its wheel, with marks on its rim that say how far it comes."""
        self.bone(name, on or "all", at)
        self.wheel(at, radius, *how, **more)
        if not self.wheels:
            self.wheels, self.radius = {}, radius
            for i in range(8):
                a = i * PI / 4
                self.bones.append((f"foot.{i}", self.number(name), V(at, float) + [0, radius * math.cos(a), radius * math.sin(a)]))
        self.wheels[name] = self.radius / radius

    def turns(self, clip, t):
        if clip != "walk":
            return self.does(clip, t)
        out = {name: ((2 * PI * self.rounds * round(by * self.rounds) / self.rounds * t, 0, 0), None) for name, by in self.wheels.items()}
        return out | self.does(clip, t)

    def does(self, clip, t):
        # (what is loose shakes on the way)
        return {} if clip != "walk" else {"frame": ((0.008 * math.sin(4 * PI * t), 0, 0.006 * math.sin(6 * PI * t + 1)), V([0, 0.02 * math.sin(8 * PI * t), 0]))}

    def save(self, name, folder):
        done = self.open()
        file = glb.File()
        materials = looks(file, PICTURES)
        primitives = []
        for own, s in done.items():
            if not len(s.triangles):
                continue
            n = len(s.places)
            bones = np.zeros((n, 4), np.uint8)
            bones[:, 0] = np.concatenate(self.holds[own])
            parts = np.zeros((n, 4), np.uint8)
            parts[:, 0] = 255
            has = {
                "POSITION": file.numbers(s.places.astype("<f4"), "VEC3"),
                "NORMAL": file.numbers(s.normals.astype("<f4"), "VEC3"),
                "TEXCOORD_0": file.numbers(np.round(s.uv * 65535).astype("<u2"), "VEC2", True),
                "COLOR_0": file.numbers((np.clip(s.colour, 0, 1) * 255 + 0.5).astype(np.uint8), "VEC4", True),
                "JOINTS_0": file.numbers(bones, "VEC4"),
                "WEIGHTS_0": file.numbers(parts, "VEC4", True),
            }
            indices = file.numbers(s.triangles.reshape(-1).astype("<u4" if n > 65535 else "<u2"), "SCALAR")
            primitives.append({"attributes": has, "indices": indices, "material": materials[own]})
        body = file.add("meshes", {"name": name, "primitives": primitives})
        rest = V([b[2] for b in self.bones])
        for i, (joint, on, at) in enumerate(self.bones):
            node = {"name": joint, "translation": [round(float(n), 5) for n in (at if on is None else at - rest[on])]}
            children = [k for k, b in enumerate(self.bones) if b[1] == i]
            file.add("nodes", node | ({"children": children} if children else {}))
        unbind = np.tile(np.eye(4, dtype="<f4"), (len(rest), 1, 1))
        unbind[:, 3, :3] = -rest
        of = file.numbers(unbind.reshape(-1, 16), "MAT4")
        skin = file.add("skins", {"joints": list(range(len(rest))), "inverseBindMatrices": of, "skeleton": 0})
        file.json["scenes"][0]["nodes"] = [0, file.add("nodes", {"name": name, "mesh": body, "skin": skin})]
        for clip, (seconds, steps) in self.clips.items():
            poses = [self.turns(clip, i / steps) for i in range(steps + 1)]
            times = file.numbers((np.arange(steps + 1) * seconds / steps).astype("<f4"), "SCALAR")
            file.json["accessors"][times] |= {"min": [0.0], "max": [float(np.float32(seconds))]}
            moves = {"name": clip, "channels": [], "samplers": []}

            def channel(joint, path, values, kind):
                moves["samplers"].append({"input": times, "output": file.numbers(V(values).astype("<f4"), kind)})
                moves["channels"].append({"sampler": len(moves["samplers"]) - 1, "target": {"node": joint, "path": path}})
            channel(0, "translation", [rest[0]] * (steps + 1), "VEC3")
            for i, (joint, on, at) in enumerate(self.bones):
                there = [pose.get(joint, ((0, 0, 0), None)) for pose in poses]
                if any(joint in pose for pose in poses):
                    channel(i, "rotation", [turn(*about) if len(about) == 3 else about for about, _ in there], "VEC4")
                    if any(moved is not None for _, moved in there):
                        begin = at - (0 if on is None else rest[on])
                        channel(i, "translation", [begin + (0 if moved is None else moved) for _, moved in there], "VEC3")
            file.add("animations", moves)
        path = Path(folder) / "machines" / f"{name}.glb"
        path.parent.mkdir(parents=True, exist_ok=True)
        file.save(path)
        count = sum(len(s.triangles) for s in done.values())
        print(f"{name}: {count} triangles, {len(rest)} bones, {path.stat().st_size // 1024} kB")


def aim(a, b):
    """The turn that brings direction `a` to `b`."""
    a, b = unit(a), unit(b)
    q = np.concatenate([np.cross(a, b), [1 + a @ b]])
    return list(q / np.linalg.norm(q))


class Catapult(Machine):
    """A long arm with a spoon, wound back with a winch, that beats against a padded beam. A ram looks ahead."""
    clips = Machine.clips | {"shoot": (3.0, 60)}

    def build(self):
        self.bone("frame", "all", (0, 0.75, 0))
        for x in (-0.8, 0.8):
            self.beam((x, 0.9, -2.3), (x, 0.9, 2.2), 0.24, 0.32, REDWOOD)
            # The posts with their struts
            self.beam((x, 0.9, 0.55), (x, 2.75, 0.55), 0.26, 0.3, REDWOOD, up=(0, 0, 1))
            self.beam((x, 1.0, 1.95), (x, 2.35, 0.7), 0.16, 0.2, OAK, up=(0, 0, 1))
            self.beam((x, 1.0, -0.75), (x, 2.0, 0.4), 0.14, 0.17, OAK, up=(0, 0, 1))
            for z in (-1.9, 0.55, 1.75):
                self.beam((x * 1.02, 0.72, z), (x * 1.02, 1.08, z), 0.29, 0.16, BLACK, METAL, up=(0, 0, 1), edge=0.05)
                self.nails([(x * 1.02 + math.copysign(0.15, x), y, z) for y in (0.8, 1.0)], (x, 0, 0), 0.035, STEEL)
            self.ball((x, 2.92, 0.55), (0.16, 0.15), BRASS)
        for z in (-2.05, 1.95):
            self.beam((-0.95, 0.9, z), (0.95, 0.9, z), 0.24, 0.24, OAK)
        self.beam((-1.0, 2.5, 0.55), (1.0, 2.5, 0.55), 0.26, 0.26, OAK)
        self.own = True
        self.rod((-0.55, 2.5, 0.36), (0.55, 2.5, 0.36), 0.2, LEATHER, CLOTH, 12)
        self.own = False
        for x in (-0.42, 0, 0.42):
            self.ring((x, 2.5, 0.38), (1, 0, 0), 0.205, 0.025, ROPE, WOOD, 14, 5)
        # The twisted ropes that the arm sits in
        for k in range(4):
            w = np.linspace(0, 5 * PI, 26)
            points = [(x, 1.02 + 0.13 * math.cos(a + k * PI / 2), -0.15 + 0.13 * math.sin(a + k * PI / 2)) for x, a in zip(np.linspace(-0.72, 0.72, 26), w)]
            self.tube(points, 0.075, ROPE, CLOTH, 6)
        for x in (-0.98, 0.98):
            self.rod((x * 0.95, 1.02, -0.15), (x * 1.08, 1.02, -0.15), 0.25, IRON, METAL, 14)
        # The ram
        self.turned((0, 1.3, 1.9), (0, 0.45, 1), [(-0.35, 0.0), (-0.3, 0.3), (0.05, 0.36), (0.45, 0.28), (0.78, 0.17), (0.88, 0.1), (0.9, 0.0)], OAK, WOOD, 14)
        self.beam((0, 0.95, 2.0), (0, 1.35, 2.05), 0.3, 0.3, OAK, up=(0, 0, 1))
        for side in (-1, 1):
            a = np.linspace(-0.4, 5.2, 16)
            far = 0.34 * (1 - 0.1 * a / 5)
            curl = [(side * (0.27 + 0.045 * w), 1.52 + math.cos(w) * f * 0.95, 1.86 - math.sin(w) * f) for w, f in zip(a, far)]
            self.tube(curl, np.linspace(0.11, 0.025, 16), BRASS, METAL, 8)
            self.ball((side * 0.2, 1.56, 2.4), 0.05, BLACK)
        # The winch
        self.bone("winch", "frame", (0, 1.15, -1.95))
        self.rod((-1.0, 1.15, -1.95), (1.0, 1.15, -1.95), 0.1, PINE)
        self.rod((-0.3, 1.15, -1.95), (0.3, 1.15, -1.95), 0.17, ROPE, CLOTH, 12)
        for x in (-1.02, 1.02):
            for k in range(2):
                a = k * PI / 2 + 0.4
                way = V([0, math.cos(a), math.sin(a)]) * 0.42
                self.rod(V([x, 1.15, -1.95]) - way, V([x, 1.15, -1.95]) + way, 0.04, OAK, sides=6)
        # The arm, wound back
        self.arm = V([0, 1.02, -0.15])
        self.bone("arm", "frame", self.arm)
        way = unit([0, 0.36, -1.0])
        end = self.arm + way * 2.55
        self.beam(self.arm - way * 0.25, end, 0.24, 0.26, PINE, up=(1, 0, 0), thin=0.75)
        for k in (0.9, 1.5, 2.1):
            at = self.arm + way * k
            self.ring(at, way, 0.165, 0.03, ROPE, CLOTH, 12, 5)
        across = np.cross(way, [1, 0, 0])
        across *= np.sign(across[1])
        bowl = end + way * 0.36 + across * 0.12
        self.turned(bowl, across, [(-0.2, 0.0), (-0.2, 0.2), (-0.08, 0.38), (0.1, 0.45), (0.1, 0.45), (0.1, 0.39), (0.1, 0.39), (-0.06, 0.3), (-0.12, 0.0)], IRON, METAL, 16)
        self.bone("stone", "arm", bowl)
        self.block(bowl + across * 0.12, (0.5, 0.46, 0.5), GREY, 0.09, 0.4, round_=0.5)
        self.hang("frame")
        # Feathers as on a helmet
        self.own = True
        for side in (-1, 1):
            rows = [[(side * (0.8 + 0.04 * math.sin(j)), 3.0 + 0.5 * math.sin(PI * i / 6) * (j / 3), 0.95 - 0.8 * i / 6 - 0.1 * j / 3) for i in range(7)] for j in range(4)]
            self.sheet(rows, LEATHER, CLOTH, 0.08)
        self.own = False
        for name, x, z in (("fl", 1, 1.45), ("fr", -1, 1.45), ("bl", 1, -1.55), ("br", -1, -1.55)):
            self.rolling(f"wheel.{name}", (x * 1.13, 0.72, z), 0.72, 0.17, OAK, 8, tyre=IRON, hub=IRON)
        self.hang("frame")
        for z in (1.45, -1.55):
            self.rod((-1.1, 0.72, z), (1.1, 0.72, z), 0.09, IRON, METAL)

    def does(self, clip, t):
        out = super().does(clip, t)
        if clip == "shoot":
            # (about 0.15 s up, then it is wound back)
            up = min(t / 0.05, 1.0) ** 2 if t < 0.05 else 1.0 - 0.06 * math.sin(min((t - 0.05) / 0.1, 1.0) * PI)
            back = ease(0.3, 0.92, t)
            out["arm"] = ((1.52 * up * (1 - back), 0, 0), None)
            out["winch"] = ((-9.0 * back, 0, 0), None)
            kick = math.exp(-((t - 0.055) / 0.03) ** 2)
            out["frame"] = ((-0.05 * kick, 0, 0), V([0, 0, 0.06 * kick]))
            # The stone is away (deep below) until a new one lies there
            gone = 0.05 < t < 0.95
            angle = out["arm"][0][0]
            out["stone"] = ((0, 0, 0), V([0, -math.cos(angle), math.sin(angle)]) * (6.5 if gone else 0.0))
        return out


class HammerMachine(Machine):
    """A hammer of stone that falls on a bowl; low, on four small wheels, with horns in front."""
    clips = Machine.clips | {"shoot": (3.0, 60)}

    def build(self):
        self.bone("frame", "all", (0, 0.6, 0))
        for x in (-0.72, 0.72):
            self.beam((x, 0.78, -2.0), (x, 0.78, 2.0), 0.26, 0.34, OAK)
            for z in (-0.35, 0.45):
                self.own = True
                self.beam((x, 0.78, z - 0.14), (x, 0.78, z + 0.14), 0.31, 0.4, IRON, METAL)
                self.own = False
            for z in (-1.0, 1.05):
                self.beam((x, 0.78, z - 0.07), (x, 0.78, z + 0.07), 0.3, 0.39, BLACK, METAL)
                self.nails([(x + math.copysign(0.16, x), y, z) for y in (0.68, 0.88)], (x, 0, 0), 0.04, STEEL)
            # The posts
            self.beam((x * 0.75, 0.85, 0.5), (x * 0.62, 2.0, 0.15), 0.2, 0.26, OAK, up=(0, 0, 1))
            self.beam((x * 0.8, 0.9, 1.5), (x * 0.65, 1.75, 0.35), 0.14, 0.18, REDWOOD, up=(0, 0, 1))
        for z in (-1.85, 0.5, 1.75):
            self.beam((-0.85, 0.78, z), (0.85, 0.78, z), 0.26, 0.28, OAK)
        for x in (-0.36, 0, 0.36):
            self.beam((x, 0.98, -0.4), (x, 0.98, 1.7), 0.33, 0.07, PINE)
        # Horns that look ahead
        for x in (-0.75, -0.38, 0.0, 0.38, 0.75):
            a = np.linspace(0, 1, 9)
            self.tube([(x * (1 + 0.3 * k), 0.85 - 0.16 * math.sin(PI * k) + 0.32 * k * k, 1.85 + 1.0 * k) for k in a], 0.12 * (1 - a) + 0.012, BONE, STONE, 8)
            self.ring((x, 0.84, 1.95), (0, 0, 1), 0.12, 0.03, BLACK, METAL, 12, 5)
        # The bowl, black with rivets, and what lies in it
        at = V([0, 0.95, -1.15])
        self.turned(at, UP, [(0.0, 0.0), (0.0, 0.42), (0.18, 0.66), (0.48, 0.82), (0.62, 0.84), (0.62, 0.84), (0.62, 0.76), (0.62, 0.76), (0.4, 0.7), (0.25, 0.45), (0.2, 0.0)], DARKGREY, METAL, 22)
        self.ring(at + UP * 0.6, UP, 0.84, 0.05, STEEL, METAL, 24, 6)
        self.nails([at + V([math.cos(a) * 0.77, 0.4, math.sin(a) * 0.77]) for a in np.linspace(0, 2 * PI, 12, endpoint=False)], UP, 0.05, STEEL)
        for i in range(7):
            a, far = i * 2.4, 0.16 + 0.055 * i
            self.block(at + V([math.cos(a) * far, 0.42 + 0.02 * (i % 3), math.sin(a) * far]), (0.34, 0.27, 0.3), GREY * 1.25, 0.12, a, round_=0.5)
        # The hammer: a head of one large stone in iron bands on a shaft that turns between the posts
        hub = V([0, 1.95, 0.2])
        self.rod(hub - [0.75, 0, 0], hub + [0.75, 0, 0], 0.1, IRON, METAL, 10)
        self.bone("hammer", "frame", hub)
        way = unit([0, 0.62, -0.5])
        head = hub + way * 1.55
        self.beam(hub - way * 0.75, head, 0.24, 0.28, REDWOOD, up=(1, 0, 0))
        self.block(hub - way * 0.85, (0.62, 0.5, 0.5), DARKGREY, 0.06, lean=0.6)
        out = np.cross(way, [1, 0, 0])
        lean = math.atan2(out[1], -out[2])
        self.block(head, (0.95, 0.9, 1.5), GREY, 0.05, lean=lean, round_=0.35)
        for k in (-0.42, 0.42):
            at_ = head + out * k
            side = V([0.5, 0, 0])
            ring = [at_ + side * sx * 1.02 + way * sy * 0.49 for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            for p, q in zip(ring, ring[1:] + ring[:1]):
                self.beam(p, q, 0.07, 0.2, BLACK, METAL, up=out)
            self.nails([at_ + side * sx * 1.09 + way * sy * 0.25 for sx in (-1, 1) for sy in (-1, 1)], (1, 0, 0), 0.06, STEEL)
        for name, x, z in (("fl", 1, 1.25), ("fr", -1, 1.25), ("bl", 1, -1.2), ("br", -1, -1.2)):
            self.rolling(f"wheel.{name}", (x * 1.05, 0.56, z), 0.56, 0.2, DARKWOOD, 6, tyre=IRON, hub=STEEL)
            self.own = True
            self.turned((x * 1.16, 0.56, z), (x, 0, 0), [(0, 0.3), (0.02, 0.4), (0.02, 0.4), (0, 0.44)], IRON, METAL, 24)
            self.own = False
        self.hang("frame")
        for z in (1.25, -1.2):
            self.rod((-1.0, 0.56, z), (1.0, 0.56, z), 0.09, IRON, METAL)

    def does(self, clip, t):
        out = super().does(clip, t)
        if clip == "shoot":
            down = min(t / 0.06, 1.0) ** 2
            jump = 0.12 * abs(math.sin((t - 0.06) * 34)) * math.exp(-(t - 0.06) * 18) if t > 0.06 else 0
            out["hammer"] = ((-(1.02 * down - jump) * (1 - ease(0.35, 0.95, t)), 0, 0), None)
            kick = math.exp(-((t - 0.065) / 0.025) ** 2)
            out["frame"] = ((-0.03 * kick, 0, 0), V([0, -0.05 * kick, 0]))
        return out


class StoneMachine(Machine):
    """A pot out of clay in which powder burns, with a bent pipe and a bellows; on two wheels."""
    clips = Machine.clips | {"shoot": (2.4, 48)}

    def build(self):
        self.bone("frame", "all", (0, 0.8, 0))
        for x in (-0.55, 0.55):
            self.beam((x, 0.95, 1.6), (x * 0.6, 0.5, -2.3), 0.18, 0.22, OAK)
            self.beam((x, 0.95, -0.35), (x, 3.0, -0.55), 0.18, 0.2, REDWOOD, up=(0, 0, 1))
            self.beam((x, 0.95, 0.9), (x, 2.4, -0.4), 0.12, 0.14, OAK, up=(0, 0, 1))
        self.beam((-0.72, 2.9, -0.54), (0.72, 2.9, -0.54), 0.2, 0.2, REDWOOD)
        for z, x in ((1.45, 0.75), (0.2, 0.7), (-1.3, 0.55), (-2.1, 0.45)):
            y = 0.95 - max(0, (1.6 - z) / 3.9) * 0.45
            self.beam((-x, y, z), (x, y, z), 0.18, 0.16, OAK)
        # Green cloth around the top, with its ends
        self.own = True
        self.rod((-0.4, 2.9, -0.54), (0.4, 2.9, -0.54), 0.16, GREEN, CLOTH, 10)
        for x in (-0.36, 0.3):
            self.sheet([[(x + 0.1 * j - 0.05 + 0.03 * math.sin(i * 1.3), 2.8 - 0.17 * i, -0.36 + 0.03 * math.sin(i * 1.7 + j)) for j in range(3)] for i in range(6)], GREEN)
        self.sheet([[(x, y, 1.72 + 0.03 * math.sin(6 * x)) for x in np.linspace(-0.62, 0.62, 9)] for y in np.linspace(1.03, 0.55, 5)], GREEN)
        self.own = False
        # The bellows: folds between two boards
        self.bone("bellows", "frame", (0, 0.95, -0.7))
        folds = []
        for i in range(9):
            folds.append((i * 0.17, 0.62 if i % 2 else 0.5))
        self.turned((0, 0.95, -1.15), (0, 1, 0.05), [(0, 0)] + folds + [(1.38, 0)], BLACK * 1.4, CLOTH, 18)
        for i in (1, 4, 7):
            self.ring((0, 0.95 + i * 0.17, -1.15 + i * 0.008), UP, 0.6 if i % 2 else 0.52, 0.035, BRASS, METAL, 20, 5)
        self.rod((0, 2.28, -1.1), (0, 2.42, -1.09), 0.5, DARKWOOD, WOOD, 16)
        self.beam((0, 2.45, -1.05), (0, 2.5, -2.3), 0.1, 0.1, PINE)
        self.beam((-0.4, 2.5, -2.3), (0.4, 2.5, -2.3), 0.08, 0.08, PINE)
        # The pot
        self.bone("pot", "frame", (0, 1.25, 0.75))
        at = V([0, 1.55, 0.95])
        way = unit([0, 0.75, 0.66])
        clay = rgb(182, 46, 26)
        self.turned(at, way, [(-0.72, 0), (-0.68, 0.24), (-0.45, 0.56), (-0.05, 0.72), (0.3, 0.6), (0.55, 0.36), (0.72, 0.3), (0.9, 0.4), (0.95, 0.42), (0.95, 0.42), (0.95, 0.32), (0.95, 0.32), (0.7, 0.22), (0.5, 0.0)], clay, STONE, 22)
        for k, r, c in ((-0.05, 0.73, BRASS), (0.42, 0.5, BRASS), (-0.5, 0.52, BLACK)):
            self.ring(at + way * k, way, r, 0.05, c, METAL, 24, 6)
        for i in range(6):
            a = i * PI / 3
            side = V([math.cos(a), 0, 0]) + np.cross([1, 0, 0], way) * math.sin(a)
            self.tube([at + way * k + side * r for k, r in ((-0.5, 0.53), (-0.25, 0.69), (-0.05, 0.745), (0.2, 0.66), (0.42, 0.51))], 0.04, BRASS, METAL, 5)
        for x in (-1, 1):
            self.rod((x * 0.5, 1.55, 0.95), (x * 0.9, 1.55, 0.95), 0.12, IRON, METAL, 10)
        self.hang("frame")
        for x in (-0.72, 0.72):
            self.beam((x * 0.95, 0.9, 0.95), (x * 0.95, 1.65, 0.95), 0.12, 0.3, OAK, up=(0, 0, 1))
        # The pipe from the bellows into the pot
        k = np.linspace(0, 1, 12)
        points = [(0.0, 2.35 + 0.6 * math.sin(PI * min(x * 1.15, 1)) - 0.55 * x, -0.95 + 1.55 * x) for x in k]
        self.tube(points, 0.13, IRON * 0.8, METAL, 10)
        for i in (2, 5, 8):
            self.ring(points[i], V(points[i + 1]) - points[i - 1], 0.15, 0.035, BLACK, METAL, 14, 5)
        self.rolling("wheel.l", (0.98, 0.8, 0.15), 0.8, 0.14, OAK, 8, tyre=IRON, hub=IRON)
        self.rolling("wheel.r", (-0.98, 0.8, 0.15), 0.8, 0.14, OAK, 8, tyre=IRON, hub=IRON)
        self.rolling("wheel.b", (0, 0.4, -2.25), 0.4, 0.16, DARKWOOD, 4, hub=IRON)
        self.hang("frame")
        self.rod((-0.95, 0.8, 0.15), (0.95, 0.8, 0.15), 0.09, IRON, METAL)
        self.rod((-0.4, 0.42, -2.25), (0.4, 0.42, -2.25), 0.06, IRON, METAL)

    def does(self, clip, t):
        out = super().does(clip, t)
        if clip == "shoot":
            # The kick, then the bellows blow the fire up again
            kick = min(t / 0.03, 1.0) * math.exp(-max(t - 0.03, 0) * 9)
            blow = ease(0.35, 0.5, t) * (1 - ease(0.55, 0.65, t)) + ease(0.68, 0.8, t) * (1 - ease(0.85, 0.97, t))
            out["pot"] = ((-0.22 * kick, 0, 0), V([0, 0, -0.16 * kick]))
            out["bellows"] = ((0.10 * blow, 0, 0.05 * blow), V([0, -0.14 * blow, 0]))
            out["frame"] = ((-0.05 * kick, 0, 0), V([0, 0, -0.12 * kick]))
        return out


class Ballista(Machine):
    """Two bows across each other over a groove, on two wheels, with the skull of a bull; a chest with bolts behind."""
    clips = Machine.clips | {"shoot": (2.6, 52)}

    def build(self):
        self.bone("frame", "all", (0, 0.85, 0))
        self.beam((0, 1.45, -2.2), (0, 1.75, 1.75), 0.34, 0.3, OAK)
        for x in (-0.12, 0.12):
            self.beam((x, 1.64, -2.0), (x, 1.92, 1.7), 0.08, 0.1, REDWOOD)
        for x in (-0.6, 0.6):
            self.beam((x, 0.85, 0.35), (x * 0.25, 1.6, 0.9), 0.18, 0.2, OAK, up=(0, 0, 1))
            self.beam((x * 0.9, 0.85, 0.2), (0, 0.32, -2.5), 0.16, 0.18, OAK)
        self.beam((-0.85, 0.85, 0.3), (0.85, 0.85, 0.3), 0.26, 0.24, OAK)
        self.beam((0, 0.35, -2.35), (0, 1.5, -1.6), 0.16, 0.18, OAK, up=(0, 0, 1))
        # The chest, with yellow bands
        self.beam((0, 2.05, -2.3), (0, 2.12, -1.35), 0.75, 0.6, DARKWOOD)
        for z in (-2.15, -1.5):
            self.own = True
            self.beam((0, 2.06, z - 0.06), (0, 2.065, z + 0.06), 0.79, 0.64, BRASS, METAL)
            self.own = False
        for x in (-0.22, 0.0, 0.22):
            self.rod((x, 2.4, -2.1), (x, 2.45, -1.3), 0.045, PINE, sides=6)
        # The skull
        at = V([0, 1.42, 1.95])
        self.turned(at + [0, 0.28, 0.0], (0, -1, 0.35), [(-0.18, 0), (-0.12, 0.24), (0.1, 0.33), (0.35, 0.26), (0.62, 0.17), (0.85, 0.19), (0.95, 0.12), (0.97, 0)], BONE, STONE, 14)
        for side in (-1, 1):
            self.ball(at + V([side * 0.16, 0.2, 0.27]), 0.085, BLACK, METAL, 10)
            self.ball(at + V([side * 0.07, -0.42, 0.38]), 0.04, BLACK, METAL, 6)
            a = np.linspace(0, 1, 9)
            self.tube([at + V([side * (0.2 + 0.62 * k), 0.36 + 0.02 * math.sin(k) + 0.42 * k ** 2.2, 0.02 + 0.12 * k]) for k in a], 0.105 * (1 - a) + 0.012, BONE * 0.85, STONE, 8)
        # The bows: four arms and four strings that go to the claw
        middle = V([0, 1.83, 1.1])
        self.turned(middle, (0, 0.07, 1), [(-0.25, 0), (-0.25, 0.42), (-0.25, 0.42), (0.25, 0.42), (0.25, 0.42), (0.25, 0)], IRON, METAL, 8)
        self.own = True
        self.turned(middle, (0, 0.07, 1), [(-0.09, 0.42), (-0.09, 0.47), (-0.09, 0.47), (0.09, 0.47), (0.09, 0.47), (0.09, 0.42)], BRASS, CLOTH, 8)
        self.own = False
        self.claw = middle + V([0, -0.12, -2.0])
        self.free = middle + V([0, 0.02, -0.55])
        self.arms = {}
        for i, (x, y) in enumerate(((1, 0.62), (-1, 0.62), (1, -0.5), (-1, -0.5))):
            out = unit([x, y, 0])
            root = middle + out * 0.36
            drawn = unit(out + V([0, 0, -0.5]))
            tip = root + drawn * 1.75
            self.bone(f"arm.{i}", "frame", root)
            k = np.linspace(0, 1, 7)
            line = [root + drawn * 1.75 * t + V([0, 0, 0.14]) * math.sin(PI * t) for t in k]
            for p, q, t in zip(line, line[1:], k):
                self.beam(p, q, 0.24 - 0.11 * t, 0.12 - 0.05 * t, STEEL, METAL, up=np.cross(drawn, [0, 0, 1]))
            self.beam(line[-2], tip + drawn * 0.08, 0.17, 0.1, REDWOOD, up=np.cross(drawn, [0, 0, 1]))
            self.nails([line[j] + V([0, 0, 0.07]) for j in (1, 3)], (0, 0, 1), 0.045, BLACK)
            self.bone(f"string.{i}", "frame", tip)
            self.rod(tip, self.claw, 0.022, ROPE, CLOTH, 5)
            self.arms[i] = (root, drawn, tip, out)
        self.bone("bolt", "frame", self.claw)
        self.rod(self.claw + V([0, 0.03, 0]), self.claw + V([0, 0.19, 2.4]), 0.05, PINE, WOOD, 8)
        self.turned(self.claw + V([0, 0.19, 2.4]), (0, 0.07, 1), [(0, 0.05), (0, 0.11), (0, 0.11), (0.35, 0.0)], STEEL, METAL, 6)
        for a in range(3):
            w = a * 2 * PI / 3 + PI / 2
            way = V([math.cos(w), math.sin(w), 0])
            self.sheet([[self.claw + V([0, 0.03, 0.1]) + way * r + V([0, 0, z + 0.12 * (r > 0.1)]) for z in (0, 0.35)] for r in (0.03, 0.17)], REDWOOD)
        self.hang("frame")
        for x in (-1, 1):
            self.rolling("wheel.l" if x > 0 else "wheel.r", (x * 1.05, 0.82, 0.3), 0.82, 0.18, DARKWOOD, 8, tyre=IRON, hub=STEEL)
        self.rod((-1.0, 0.82, 0.3), (1.0, 0.82, 0.3), 0.1, IRON, METAL)
        self.rod((0, 0.33, -2.45), (0, 0.05, -2.65), 0.1, IRON, METAL)

    def does(self, clip, t):
        out = super().does(clip, t)
        if clip == "shoot":
            gone = min(t / 0.03, 1.0) * (1 - ease(0.35, 0.85, t))
            shake = 0.05 * math.sin(t * 160) * math.exp(-t * 14) if t > 0.03 else 0
            claw = mix(self.claw, self.free, gone)
            for i, (root, drawn, tip, side) in self.arms.items():
                # (as far as the string lets it)
                angle = 0.62 * gone + shake
                axis = unit(np.cross(drawn, [0, 0, 1]))
                q = [*(axis * math.sin(angle / 2)), math.cos(angle / 2)]
                way = drawn * math.cos(angle) + np.cross(axis, drawn) * math.sin(angle)
                now = root + way * np.linalg.norm(tip - root)
                out[f"arm.{i}"] = (q, None)
                goal = unit(claw - now) if np.linalg.norm(claw - now) > 0.1 else unit(-side)
                out[f"string.{i}"] = (aim(self.claw - tip, goal), now - tip)
            out["bolt"] = ((0, 0, 0), V([0, -8.0, 0]) if 0.0 < t < 0.93 else V([0.0, 0, 0]))
            kick = math.exp(-((t - 0.04) / 0.03) ** 2)
            out["frame"] = ((-0.03 * kick, 0, 0), V([0, 0, -0.08 * kick]))
        return out


class Cart(Machine):
    """What all have: two wheels, an axle and shafts. The donkey goes 2.6 before the axle."""
    axle = -1.0
    at = 0.9        # how high the wheels' middle is

    def shafts(self, wide, colour, high):
        self.bone("frame", "all", (0, self.at, self.axle))
        for x in (-1, 1):
            self.tube([(x * wide, self.at + 0.15, self.axle - 1.0), (x * wide, self.at + 0.15, self.axle + 1.2), (x * 0.62, high, self.axle + 2.1), (x * 0.56, high + 0.03, self.axle + 3.2)],
                      0.075, colour, WOOD, 8)
        self.rod((-0.95, self.at, self.axle), (0.95, self.at, self.axle), 0.09, IRON, METAL)
        self.beam((-0.62, high, self.axle + 2.1), (0.62, high, self.axle + 2.1), 0.08, 0.08, colour)


class RomanCart(Cart):
    """Hoops with striped cloth over its back half."""
    at = 0.95

    def build(self):
        self.shafts(0.66, REDWOOD, 1.12)
        back, front, low, high = self.axle - 1.35, self.axle + 1.3, 1.15, 1.75
        for x in (-0.44, -0.15, 0.15, 0.44):
            self.beam((x, low, back), (x, low, front), 0.28, 0.08, OAK)
        for x in (-1, 1):
            for y, c in ((low + 0.14, REDWOOD), (low + 0.36, OAK)):
                self.beam((x * (0.62 + 0.1 * (y - low)), y, back), (x * (0.62 + 0.1 * (y - low)), y, front), 0.07, 0.2, c)
            # A band of woven cloth, dark and light
            rows = [[(x * 0.72, y, z) for z in np.linspace(back, front, 25)] for y in (high - 0.02, high - 0.13, high - 0.24)]
            tint = V([[GREEN if (i // 2 + j) % 2 else LINEN * 0.8 for i in range(25)] for j in range(3)])
            self.sheet(rows, tint, CLOTH, 0.04)
            for z in (back, (back + front) / 2, front):
                self.beam((x * 0.64, low - 0.05, z), (x * 0.7, high + 0.04, z), 0.09, 0.1, REDWOOD, up=(0, 0, 1))
        self.beam((-0.68, low + 0.3, back), (0.68, low + 0.3, back), 0.06, 0.5, OAK)
        self.beam((-0.68, low + 0.2, front), (0.68, low + 0.2, front), 0.06, 0.32, OAK)

        def hoop(z, out=0.0):
            a = np.linspace(0, PI, 15)
            return [(math.cos(w) * (0.7 + out), high + math.sin(w) * (1.05 + out), z) for w in a]
        for z in np.linspace(back + 0.02, front - 0.05, 5):
            self.tube(hoop(z), 0.035, DARKWOOD, WOOD, 6)
        # The stripes: white ones, and ones in the colour of the owner
        ends = np.linspace(back - 0.03, self.axle + 0.35, 8)
        for i, (z0, z1) in enumerate(zip(ends, ends[1:])):
            self.own = i % 2 == 0
            self.sheet([hoop(z, 0.045 - 0.02 * math.sin(PI * k * 7 / 2)) for z, k in ((z0, 0), ((z0 + z1) / 2, 0.5), (z1, 1))], LINEN, CLOTH, 0.03)
        self.own = False
        self.sheet([[(math.cos(w) * 0.7 * k, high + math.sin(w) * 1.05 * k, back - 0.02) for w in np.linspace(0, PI, 15)] for k in (1.0, 0.6, 0.05)], LINEN * 0.85)
        for side in (-1, 1):
            self.rolling("wheel.l" if side > 0 else "wheel.r", (side * 0.98, self.at, self.axle), self.at, 0.13, REDWOOD, 10, tyre=STEEL * 0.8, hub=OAK)


class VikingCart(Cart):
    """Open, of rough planks, with shields as wheels."""
    at = 0.92

    def build(self):
        self.shafts(0.6, OAK, 1.12)
        back, front, low = self.axle - 1.35, self.axle + 1.3, 1.1
        for i, z in enumerate(np.linspace(back + 0.12, front - 0.12, 11)):
            self.beam((-0.78, low + 0.09 + 0.015 * (i % 2), z), (0.78, low + 0.09 + 0.015 * (i % 3), z), 0.225, 0.08, PINE if i % 3 else OAK)
        for x in (-1, 1):
            self.beam((x * 0.55, low - 0.03, back), (x * 0.55, low - 0.03, front), 0.12, 0.14, DARKWOOD)
            for z in np.linspace(back + 0.1, front - 0.1, 5):
                self.beam((x * 0.7, low, z), (x * 0.92, low + 0.72, z), 0.1, 0.09, OAK, up=(0, 0, 1))
            for k in (0.3, 0.55):
                self.beam((x * (0.66 + 0.33 * k), low + k, back - 0.1), (x * (0.66 + 0.33 * k), low + k, front + 0.1), 0.06, 0.2, PINE)
        # A dragon at the front end, small
        for x in (-1, 1):
            k = np.linspace(0, 1, 9)
            self.tube([(x * 0.86, low + 0.2 + 1.0 * t, front + 0.05 + 0.22 * math.sin(t * 4)) for t in k], 0.085 * (1 - 0.5 * k), REDWOOD, WOOD, 8)
            self.ball((x * 0.86, low + 1.22, front - 0.03), (0.11, 0.09), REDWOOD, WOOD, 10)
        for side in (-1, 1):
            name = "wheel.l" if side > 0 else "wheel.r"
            at = V([side * 1.04, self.at, self.axle])
            self.rolling(name, at, self.at, 0.14, PINE, 8, tyre=STEEL, hub=STEEL)
            self.own = True
            self.turned(at + [side * 0.03, 0, 0], (side, 0, 0), [(0.0, self.at - 0.13), (0.07, self.at * 0.6), (0.1, 0.24)], IRON, METAL, 24)
            self.own = False
            self.turned(at + [side * 0.1, 0, 0], (side, 0, 0), [(0.0, 0.27), (0.05, 0.26), (0.14, 0.17), (0.17, 0)], STEEL, METAL, 14)
            self.nails([at + V([side * 0.09, math.cos(a) * 0.62, math.sin(a) * 0.62]) for a in np.arange(8) * PI / 4], (side, 0, 0), 0.05, STEEL)


class MayanCart(Cart):
    """As a boat on wheels, with a coloured rim."""
    at = 0.85

    def build(self):
        self.shafts(0.55, OAK, 1.12)
        n, rows = 13, []
        z = np.linspace(-1.55, 1.45, n)

        def line(k, inner=0.0):
            """Half around its hull at one height: 0 is the keel."""
            wide = (0.25 + 0.62 * k ** 0.6) * (1 - np.abs((z + 0.05) / 1.62) ** 3.2) ** 0.7 - inner
            up = 1.0 + 0.78 * k + 0.26 * k * np.abs(z / 1.5) ** 2.5
            return np.maximum(wide, 0.03), up
        for k in (0.0, 0.34, 0.67, 1.0):
            wide, up = line(k)
            rows.append((wide, up))
        for side in (-1, 1):
            for (w0, u0), (w1, u1), c in zip(rows, rows[1:], (DARKWOOD, REDWOOD, OAK)):
                self.sheet([[(side * w, u, self.axle + a) for w, u, a in zip(*r, z)] for r in ((w0, u0), ((w0 + w1) / 2 + 0.03, (u0 + u1) / 2), (w1, u1))], c, WOOD, 0.05)
        wide, up = line(1.0)
        around = [(w, u + 0.02, self.axle + a) for w, u, a in zip(wide, up, z)]
        self.own = True
        self.tube(around + [(-x, y, a) for x, y, a in reversed(around)], 0.085, GREEN, CLOTH, 8, True)
        # The rim hangs down at the back as a cloth
        self.sheet([[(x, 1.86 + 0.35 * k - 0.1 * x * x, self.axle - 1.35 - 0.28 * k + 0.04 * math.sin(9 * x)) for x in np.linspace(-0.55, 0.55, 9)] for k in np.linspace(1, 0, 4)], GREEN)
        self.own = False
        for x in np.linspace(-0.45, 0.45, 5):
            self.beam((x, 1.22, self.axle - 1.15 + abs(x) * 0.3), (x, 1.22, self.axle + 1.1 - abs(x) * 0.3), 0.21, 0.05, PINE)
        for side in (-1, 1):
            self.tube([(side * 0.5, 2.0, self.axle - 1.35), (side * 0.52, 2.5, self.axle - 1.5), (side * 0.35, 2.62, self.axle - 1.62)], [0.05, 0.045, 0.03], DARKWOOD, WOOD, 6)
            self.rolling("wheel.l" if side > 0 else "wheel.r", (side * 1.05, self.at, self.axle - 0.05), self.at, 0.14, REDWOOD, 8, tyre=REDWOOD * 0.8, hub=BRASS)


class TrojanCart(Cart):
    """High walls between posts, a roll of cloth on the side; a carrot shows the donkey the way."""
    at = 0.9

    def build(self):
        self.shafts(0.68, DARKWOOD, 1.12)
        back, front, low, high = self.axle - 1.2, self.axle + 1.15, 1.1, 2.55
        red = rgb(150, 50, 30)
        for x in np.linspace(-0.6, 0.6, 5):
            self.beam((x, low, back), (x, low, front), 0.27, 0.09, OAK)
        for side in (-1, 1):
            for i, y in enumerate(np.linspace(low + 0.16, high - 0.35, 5)):
                self.beam((side * (0.76 + 0.02 * i), y, back), (side * (0.76 + 0.02 * i), y, front), 0.06, 0.23, red * (1 + 0.12 * (i % 2)))
            for z in (back, back + 0.78, front - 0.78, front):
                self.tube([(side * 0.82, low - 0.12, z), (side * 0.87, low + 0.8, z), (side * 0.98, high + 0.15, z * 1.0 + (0.05 if z > self.axle else -0.05))], [0.08, 0.075, 0.055], OAK, WOOD, 8)
            self.rod((side * 0.96, high - 0.12, back - 0.15), (side * 0.96, high - 0.12, front + 0.15), 0.06, OAK)
            for z in (back + 0.4, front - 0.4):
                self.beam((side * 0.83, low + 0.2, z), (side * 0.88, high - 0.35, z), 0.12, 0.04, BLACK, METAL, up=(1, 0, 0))
                self.nails([(side * (0.87 + 0.02 * k), low + 0.35 + 0.3 * k, z) for k in range(4)], (side, 0, 0), 0.035, STEEL)
        for z in (back, front):
            for i, y in enumerate(np.linspace(low + 0.16, high - 0.6, 4)):
                self.beam((-0.78, y, z), (0.78, y, z), 0.06, 0.23, red * (1 + 0.12 * (i % 2)))
        self.own = True
        self.rod((-0.62, high - 0.05, back - 0.2), (0.62, high - 0.05, back - 0.2), 0.27, BRASS, CLOTH, 16)
        self.own = False
        for x in (-0.38, 0.38):
            self.ring((x, high - 0.05, back - 0.2), (1, 0, 0), 0.275, 0.03, LEATHER, CLOTH, 16, 5)
        self.tube([(0.5, high - 0.1, front), (0.35, high + 0.45, front + 1.6), (0.1, high + 0.5, front + 3.1)], [0.045, 0.035, 0.02], PINE, WOOD, 6)
        self.bone("carrot", "frame", (0.1, high + 0.5, front + 3.1))
        self.rod((0.1, high + 0.5, front + 3.1), (0.1, high - 0.35, front + 3.1), 0.012, ROPE, CLOTH, 4)
        self.turned((0.1, high - 0.3, front + 3.1), (0, -1, 0), [(0, 0), (0.02, 0.07), (0.12, 0.075), (0.4, 0.0)], rgb(240, 116, 20), STONE, 8)
        for a in range(4):
            self.rod((0.1, high - 0.3, front + 3.1), (0.1 + 0.09 * math.cos(a * 1.57), high - 0.12, front + 3.1 + 0.09 * math.sin(a * 1.57)), 0.018, rgb(60, 150, 30), CLOTH, 4)
        for side in (-1, 1):
            self.rolling("wheel.l" if side > 0 else "wheel.r", (side * 1.13, self.at, self.axle), self.at, 0.15, red, 8, tyre=STEEL * 0.85, hub=STEEL, spoke=STEEL * 0.8)

    def does(self, clip, t):
        out = super().does(clip, t)
        out["carrot"] = ((0.22 * math.sin(4 * PI * t) if clip == "walk" else 0.05 * math.sin(2 * PI * t), 0, 0.12 * math.sin(2 * PI * t)), None)
        return out


class Manakopter(Machine):
    """A raft of planks that hangs under four sails that turn, with a small driver."""
    clips = {"stand": (4.0, 48), "walk": (0.6, 24)}

    def build(self):
        self.bone("frame", "all", (0, 0.6, 0))
        for i, x in enumerate(np.linspace(-0.88, 0.88, 7)):
            self.beam((x, 0.5 + 0.012 * (i % 2), -1.25 + 0.07 * (i % 3)), (x, 0.5, 1.25 - 0.09 * (i % 2)), 0.27, 0.12, PINE if i % 2 else OAK)
        for z in (-0.85, 0.85):
            self.beam((-1.15, 0.36, z), (1.15, 0.36, z), 0.2, 0.18, DARKWOOD)
        for x in (-0.95, 0.95):
            # What it stands on
            self.tube([(x, 0.28, -0.95), (x * 1.05, 0.08, -0.7), (x * 1.05, 0.08, 0.7), (x, 0.28, 1.0)], 0.07, DARKWOOD, WOOD, 7)
        self.tube([(0, 0.55, -0.35), (0, 1.8, -0.42), (0, 2.9, -0.35)], [0.17, 0.13, 0.12], OAK, WOOD, 10)
        for y in (0.75, 1.75, 2.75):
            self.ring((0, y, -0.38), UP, 0.17, 0.05, BLACK, METAL, 14, 5)
        self.own = True
        self.sheet([[(0.13 + 0.7 * u, 1.72 - 0.55 * v - 0.12 * u, -0.42 + 0.1 * math.sin(4 * u + v)) for u in np.linspace(0, 1, 7)] for v in np.linspace(0, 1, 4)], LINEN)
        self.own = False
        # The driver: short, with a beard and a cap
        coat, skin, beard = rgb(92, 70, 120), rgb(226, 160, 120), rgb(196, 190, 180)
        at = V([0, 0.56, 0.42])
        for x in (-0.13, 0.13):
            self.tube([at + [x, 0.05, 0.04], at + [x, 0.35, 0.0]], [0.1, 0.12], BLACK * 1.3, CLOTH, 8)
            self.ball(at + V([x, 0.06, 0.1]), (0.11, 0.07), DARKWOOD, CLOTH, 8)
            self.tube([at + V([x * 1.7, 0.88, 0]), at + V([x * 2.7, 0.7, 0.18]), at + V([x * 2.0, 0.72, 0.46])], [0.095, 0.085, 0.06], coat, CLOTH, 8)
            self.ball(at + V([x * 2.0, 0.72, 0.5]), 0.07, skin, STONE, 8)
        self.turned(at + V([0, 0.28, 0]), UP, [(0, 0), (0, 0.27), (0.25, 0.29), (0.55, 0.24), (0.72, 0.12), (0.74, 0)], coat, CLOTH, 14)
        self.ring(at + V([0, 0.5, 0]), UP, 0.28, 0.035, BRASS, METAL, 14, 5)
        self.ball(at + V([0, 1.12, 0.02]), 0.2, skin, STONE, 14)
        self.ball(at + V([0, 1.1, 0.23]), 0.055, skin * 0.9, STONE, 8)
        self.turned(at + V([0, 1.08, 0.12]), (0, -1, 0.25), [(-0.05, 0.05), (0.02, 0.19), (0.2, 0.16), (0.42, 0.02)], beard, CLOTH, 10)
        for x in (-0.075, 0.075):
            self.ball(at + V([x, 1.17, 0.17]), 0.03, BLACK, METAL, 6)
        self.turned(at + V([0, 1.2, 0.0]), (0, 1, -0.15), [(0, 0.215), (0.1, 0.2), (0.28, 0.1), (0.42, 0.03), (0.43, 0)], rgb(150, 34, 30), CLOTH, 12)
        # The levers in his hands
        for x in (-0.26, 0.26):
            self.rod((x, 0.55, 1.05), (x, 1.32, 0.9), 0.035, IRON, METAL, 6)
            self.ball((x, 1.34, 0.9), 0.06, BRASS, METAL, 8)
        # Four arms out from the top, at each end a screw
        for i, (x, z) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
            top = V([0, 2.85, -0.36])
            end = top + V([x * 1.25, 0.12, z * 1.2])
            self.hang("frame")
            self.tube([top, mix(top, end, 0.5) + [0, 0.1, 0], end], [0.09, 0.075, 0.07], OAK, WOOD, 7)
            self.tube([(x * 0.95, 0.5, z * 0.95), mix(V([x * 0.95, 0.5, z * 0.95]), end, 0.6), end], 0.022, ROPE, CLOTH, 5)
            self.rod(end - UP * 0.12, end + UP * 0.28, 0.055, IRON, METAL, 8)
            self.bone(f"screw.{i}", "frame", end + UP * 0.24)
            hub = end + UP * 0.24
            self.ball(hub, 0.1, BRASS, METAL, 10)
            for k in range(3):
                a = k * 2 * PI / 3 + i * 0.5
                way, side = V([math.cos(a), 0, math.sin(a)]), V([-math.sin(a), 0, math.cos(a)])
                self.rod(hub, hub + way * 1.05, 0.025, DARKWOOD, sides=5)
                twist = 1 if i % 2 else -1
                self.sheet([[hub + way * r + side * s * (0.12 + 0.1 * r) + UP * s * twist * 0.07 for r in np.linspace(0.18, 1.1, 5)] for s in (-1, 0, 1)], LINEN, CLOTH, 0.02)

    def does(self, clip, t):
        out = {f"screw.{i}": ((0, (1 if i % 2 else -1) * 2 * PI * t * (1 if clip == "stand" else 2), 0), None) for i in range(4)}
        if clip == "walk":
            out["frame"] = ((0.03 * math.sin(2 * PI * t), 0, 0.02 * math.sin(2 * PI * t + 1)), V([0, 0.03 * math.sin(4 * PI * t), 0]))
        return out


MACHINES = {"catapult": Catapult, "hammer-machine": HammerMachine, "stone-machine": StoneMachine, "ballista": Ballista,
            "roman-cart": RomanCart, "viking-cart": VikingCart, "mayan-cart": MayanCart, "trojan-cart": TrojanCart, "manakopter": Manakopter}

if __name__ == "__main__":
    folder, *wanted = sys.argv[sys.argv.index("--") + 1:]
    PICTURES = {"grain": glb.png(grain()), "dress": glb.png(dress())}
    for name in wanted or MACHINES:
        MACHINES[name]().save(name, folder)
