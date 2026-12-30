# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes the animals that only live on the maps of The Settlers IV, in the same way as `beasts.py` makes the others: on
land a boar, a wolf, a jaguar, a bull, a chicken and a beetle of the Dark Tribe; in the air a butterfly, a small bird and a
gull; in the water a fish, a dolphin, a shark and a monster. What flies has its wings at `walk`; what swims comes out of the
water once in the time of `walk` and is below it (y = 0) before and after.
PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python beasts_fourth.py -- FOLDER [boar wolf …]"""
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import beasts  # noqa: E402
from beasts import V, Beast, Fox, curls, mix, noise, step  # noqa: E402

TWO = 2 * math.pi


def bumps(p, size, seed):
    return step(0.35, 0.65, noise(p * size, seed))


def legs_of(on):
    return np.isin(np.char.partition(on, ".")[:, 0], ("upper", "lower", "shank", "foot"))


class Boar(Beast):
    high, thick = 0.78, 0.30
    fine, smooth, triangles = 0.02, 5, 2400
    pace = dict(seconds=0.72, far=0.95, duty=0.55, lift=0.10, low=0.025, order=(0.0, 0.5, 0.5, 0.0), fold=0.9)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.80, -0.42))
        joint("chest", "body", (0, 0.86, 0.05))
        joint("neck", "chest", (0, 0.88, 0.42))
        joint("head", "neck", (0, 0.86, 0.72))
        joint("tail", "body", (0, 0.88, -0.78))
        joint("tail.end", "tail", (0, 0.72, -0.86))
        lump("body", (0, 0.80, -0.48), 0.290, (0, 0.84, -0.05), 0.340, 0.86)
        lump("chest", (0, 0.84, -0.05), 0.340, (0, 0.88, 0.30), 0.370, 0.80)
        lump("chest", (0, 1.12, 0.20), 0.140, (0, 1.00, -0.45), 0.080, 0.6)
        lump("neck", (0, 0.90, 0.40), 0.310, (0, 0.88, 0.70), 0.220, 0.86)
        lump("head", (0, 0.88, 0.72), 0.215, (0, 0.78, 0.92), 0.155, 0.92)
        lump("head", (0, 0.76, 0.96), 0.125, (0, 0.62, 1.24), 0.078, 1.0)
        for side in (1, -1):
            lump("head", (side * 0.11, 1.04, 0.68), 0.060, (side * 0.17, 1.24, 0.66), 0.016, 0.8)
            lump("head", (side * 0.075, 0.62, 1.12), 0.024, (side * 0.135, 0.76, 1.18), 0.010)
        lump("tail", (0, 0.88, -0.76), 0.035, (0, 0.72, -0.86), 0.024)
        lump("tail.end", (0, 0.72, -0.86), 0.024, (0, 0.55, -0.88), 0.034)
        fore = [(0.15, 0.68, 0.32), (0.155, 0.46, 0.24), (0.15, 0.22, 0.31), (0.15, 0.055, 0.32), (0.15, 0.040, 0.38)]
        hind = [(0.15, 0.70, -0.46), (0.165, 0.47, -0.32), (0.155, 0.25, -0.55), (0.155, 0.055, -0.50), (0.155, 0.040, -0.44)]
        for name, side in (("l", 1), ("r", -1)):
            self.leg("f" + name, "chest", side, fore, (0.150, 0.080, 0.044, 0.042, 0.038))
            self.leg("h" + name, "body", side, hind, (0.190, 0.100, 0.044, 0.042, 0.038))

    def rough(self, p):
        crest = step(0.95, 1.15, p[:, 1]) * step(0.10, 0.04, np.abs(p[:, 0])) * (p[:, 2] < 0.5)
        return 0.016 * (noise(p * [14, 14, 5], 2) - 0.5) + crest * 0.05 * noise(p * [20, 9, 26], 4)

    def idle(self, t):
        down = float(step(0.08, 0.20, V(t)) - step(0.74, 0.86, V(t)))
        roots = math.sin(9 * TWO * t) * down
        return {
            "neck": (0.42 * down, 0.10 * math.sin(2 * TWO * t) * down, 0),
            "head": (0.22 * down + 0.07 * roots, 0.22 * math.sin(TWO * t) * (1 - down) + 0.06 * roots, 0),
            "tail": (0, 0.35 * math.sin(11 * TWO * t) * max(0, math.sin(TWO * t)), 0),
        }

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.33, 0.21, 0.13]), (len(p), 1))
        c = mix(c, [0.52, 0.38, 0.25], step(0.1, 0.8, -n[:, 1] + 0.3 * noise(p * 6)) * 0.7)
        c = mix(c, [0.13, 0.09, 0.07], step(0.98, 1.12, y) * step(0.16, 0.05, x) * (z < 0.62))
        c = mix(c, [0.12, 0.09, 0.08], legs_of(on) * step(0.42, 0.22, y))
        head = on == "head"
        c = mix(c, [0.60, 0.40, 0.34], head * step(1.18, 1.24, z))
        # Tusks
        return mix(c, [0.95, 0.92, 0.80], head * step(0.088, 0.100, x) * step(1.05, 1.08, z) * step(0.63, 0.65, y))

    eyes = ((0.128, 0.915, 0.865), 0.018, (0.35, 0.18, 0.08))
    nose = ((0, 0.605, 1.315), 0.045)
    fur = (50, 50, 14, 0.42)


class Wolf(Fox):
    """A fox with longer legs, a heavier neck and a thinner tail."""
    high, thick = 0.86, 0.22
    fine, triangles = 0.02, 2400
    pace = dict(seconds=0.70, far=1.45, duty=0.5, lift=0.15, low=0.045, order=(0.0, 0.5, 0.5, 0.0), fold=1.05)
    size = 1.34

    def build(self):
        super().build()
        s = self.size
        self.joints = [(name, on, tuple(s * V(at))) for name, on, at in self.joints]
        lumps = []
        for joint, a, ra, b, rb, wide in self.lumps:
            thin = 0.62 if joint.startswith("tail") else 1.12 if joint in ("chest", "neck") else 1.0
            lumps.append((joint, a * s, ra * s * thin, b * s, rb * s * thin, wide))
        self.lumps = lumps

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.47, 0.45, 0.42]), (len(p), 1))
        c = mix(c, [0.17, 0.16, 0.16], step(0.35, 0.95, n[:, 1] + 0.35 * noise(p * 7)) * step(0.8, 1.0, y) * (z < 0.75) * 0.9)
        c = mix(c, [0.80, 0.77, 0.70], step(0.1, 0.7, -n[:, 1] + 0.5 * np.clip(n[:, 2], 0, 1) * (z > 0.4) * (y < 1.3)))
        head = on == "head"
        c = mix(c, [0.82, 0.79, 0.72], head * step(1.35, 1.30, y + 0.10 * (z - 1.0)) * step(0.82, 0.92, z))
        c = mix(c, [0.58, 0.51, 0.42], legs_of(on) * step(0.62, 0.40, y))
        c = mix(c, [0.10, 0.10, 0.10], np.char.startswith(on, "tail") * step(-1.55, -1.72, z))
        ear = head & (y > 1.54)
        return mix(c, [0.16, 0.14, 0.14], ear * step(0.2, -0.1, n[:, 2]))

    eyes = ((0.0965, 1.414, 0.985), 0.024, (0.90, 0.68, 0.10))
    nose = ((0, 1.311, 1.320), 0.036)
    fur = (42, 42, 11, 0.42)


class Jaguar(Beast):
    high, thick = 0.80, 0.22
    fine, smooth, triangles = 0.019, 7, 2600
    pace = dict(seconds=0.95, far=1.45, duty=0.6, lift=0.12, low=0.05, order=(0.75, 0.25, 0.0, 0.5), fold=0.95)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.88, -0.62))
        joint("chest", "body", (0, 0.88, 0.00))
        joint("neck", "chest", (0, 0.93, 0.48))
        joint("head", "neck", (0, 1.06, 0.78))
        joint("tail", "body", (0, 0.90, -0.90))
        joint("tail.end", "tail", (0, 0.52, -1.28))
        lump("body", (0, 0.86, -0.62), 0.240, (0, 0.84, -0.10), 0.215, 0.88)
        lump("chest", (0, 0.84, -0.10), 0.215, (0, 0.84, 0.36), 0.265, 0.84)
        lump("neck", (0, 0.92, 0.46), 0.215, (0, 1.04, 0.74), 0.165, 0.95)
        lump("head", (0, 1.09, 0.80), 0.178, (0, 1.07, 0.88), 0.162, 1.05)
        lump("head", (0, 1.02, 0.96), 0.104, (0, 0.995, 1.055), 0.076, 1.1)
        for side in (1, -1):
            lump("head", (side * 0.115, 1.235, 0.78), 0.052, (side * 0.13, 1.265, 0.775), 0.038)
        lump("tail", (0, 0.90, -0.86), 0.066, (0, 0.52, -1.28), 0.046)
        lump("tail.end", (0, 0.52, -1.28), 0.046, (0, 0.46, -1.52), 0.044)
        lump("tail.end", (0, 0.46, -1.52), 0.044, (0, 0.60, -1.76), 0.046)
        fore = [(0.14, 0.76, 0.36), (0.15, 0.50, 0.24), (0.145, 0.22, 0.32), (0.145, 0.065, 0.34), (0.145, 0.050, 0.44)]
        hind = [(0.14, 0.80, -0.62), (0.16, 0.52, -0.42), (0.15, 0.27, -0.72), (0.15, 0.065, -0.68), (0.15, 0.050, -0.57)]
        for name, side in (("l", 1), ("r", -1)):
            self.leg("f" + name, "chest", side, fore, (0.155, 0.092, 0.066, 0.066, 0.060))
            self.leg("h" + name, "body", side, hind, (0.200, 0.110, 0.062, 0.064, 0.060))

    def idle(self, t):
        look = float(step(0.10, 0.20, V(t)) - step(0.42, 0.52, V(t)))
        other = float(step(0.58, 0.68, V(t)) - step(0.86, 0.96, V(t)))
        return {
            "neck": (0.05 * other, 0.30 * look - 0.30 * other, 0),
            "head": (0.03 * math.sin(3 * TWO * t), 0.40 * look - 0.40 * other, 0),
            "tail": (0.05 * math.sin(2 * TWO * t), 0.30 * math.sin(3 * TWO * t), 0),
            "tail.end": (0.10 * math.sin(3 * TWO * t), 0.45 * math.sin(3 * TWO * t - 1.0), 0),
        }

    def coat(self, p, n, on):
        y, z = p[:, 1], p[:, 2]
        c = np.tile(V([0.88, 0.55, 0.16]), (len(p), 1))
        c = mix(c, [0.76, 0.40, 0.09], step(0.2, 0.9, n[:, 1]) * 0.6)
        under = step(0.25, 0.85, -n[:, 1])
        c = mix(c, [0.95, 0.89, 0.76], under)
        # Rings on the body, spots on the rest, all from curls: dark where it is some way to the middle of one
        far = curls(p * [5.5, 5.5, 4.6], 21)
        ring = step(0.25, 0.32, far) * step(0.50, 0.43, far) * step(0.28, 0.42, noise(p * 17, 9))
        spot = step(0.36, 0.28, curls(p * 9.5, 5))
        trunk = (on == "body") | (on == "chest")
        dark = np.where(trunk, ring, spot)
        c = mix(c, [0.62, 0.31, 0.07], trunk * step(0.27, 0.2, far) * 0.7)
        c = mix(c, [0.07, 0.05, 0.04], dark * 0.95)
        head = on == "head"
        c = mix(c, [0.96, 0.92, 0.84], head * step(1.015, 0.985, y) * step(0.84, 0.90, z))
        tail = on == "tail.end"
        return mix(c, [0.07, 0.05, 0.04], tail * step(0.45, 0.55, 0.5 + 0.5 * np.sin(z * 34)))

    eyes = ((0.088, 1.118, 1.022), 0.024, (0.55, 0.75, 0.15))
    nose = ((0, 1.035, 1.130), 0.032)
    fur = (60, 60, 20, 0.16)


class Bull(Beast):
    high, thick = 1.25, 0.48
    fine, smooth, triangles = 0.032, 6, 2800
    pace = dict(seconds=1.15, far=1.55, duty=0.62, lift=0.15, low=0.04, order=(0.75, 0.25, 0.0, 0.5), fold=0.85)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 1.36, -0.72))
        joint("chest", "body", (0, 1.40, 0.05))
        joint("neck", "chest", (0, 1.46, 0.72))
        joint("head", "neck", (0, 1.50, 1.14))
        joint("tail", "body", (0, 1.60, -1.20))
        joint("tail.end", "tail", (0, 1.10, -1.32))
        lump("body", (0, 1.34, -0.80), 0.420, (0, 1.32, -0.10), 0.460, 0.88)
        lump("chest", (0, 1.32, -0.10), 0.460, (0, 1.36, 0.50), 0.490, 0.82)
        lump("chest", (0, 1.70, 0.34), 0.260, (0, 1.62, 0.02), 0.180, 0.8)
        lump("neck", (0, 1.42, 0.62), 0.400, (0, 1.48, 1.08), 0.270, 0.80)
        lump("neck", (0, 1.05, 0.72), 0.120, (0, 1.22, 1.02), 0.080, 0.6)
        lump("head", (0, 1.54, 1.16), 0.230, (0, 1.40, 1.36), 0.180, 0.95)
        lump("head", (0, 1.38, 1.38), 0.170, (0, 1.17, 1.62), 0.130, 1.0)
        for side in (1, -1):
            lump("head", (side * 0.20, 1.60, 1.14), 0.050, (side * 0.42, 1.53, 1.10), 0.034, 1.0)
            lump("head", (side * 0.14, 1.70, 1.18), 0.068, (side * 0.42, 1.76, 1.24), 0.050)
            lump("head", (side * 0.42, 1.76, 1.24), 0.050, (side * 0.52, 2.02, 1.34), 0.014)
        lump("tail", (0, 1.60, -1.18), 0.055, (0, 1.10, -1.32), 0.034)
        lump("tail.end", (0, 1.10, -1.32), 0.034, (0, 0.74, -1.32), 0.034)
        lump("tail.end", (0, 0.74, -1.32), 0.066, (0, 0.56, -1.32), 0.034)
        fore = [(0.25, 1.10, 0.50), (0.27, 0.74, 0.40), (0.26, 0.36, 0.49), (0.26, 0.09, 0.50), (0.26, 0.07, 0.59)]
        hind = [(0.25, 1.14, -0.80), (0.28, 0.74, -0.55), (0.26, 0.42, -0.88), (0.26, 0.09, -0.82), (0.26, 0.07, -0.73)]
        for name, side in (("l", 1), ("r", -1)):
            self.leg("f" + name, "chest", side, fore, (0.250, 0.135, 0.078, 0.082, 0.078))
            self.leg("h" + name, "body", side, hind, (0.310, 0.165, 0.076, 0.082, 0.078))

    def idle(self, t):
        down = float(step(0.10, 0.24, V(t)) - step(0.70, 0.84, V(t)))
        chews = math.sin(10 * TWO * t) * down
        return {
            "neck": (0.75 * down, 0.10 * math.sin(TWO * t) * down, 0),
            "head": (0.35 * down + 0.03 * chews, 0.25 * math.sin(TWO * t) * (1 - down), 0),
            "tail": (0, 0, 0.35 * math.sin(4 * TWO * t)),
            "tail.end": (0, 0, 0.40 * math.sin(4 * TWO * t - 0.9)),
        }

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.42, 0.21, 0.10]), (len(p), 1))
        c = mix(c, [0.19, 0.10, 0.06], step(0.15, 0.75, z + 0.25 * noise(p * 5)) * 0.85)
        c = mix(c, [0.62, 0.42, 0.26], step(0.45, 0.95, -n[:, 1]) * 0.6)
        head = on == "head"
        c = mix(c, [0.72, 0.62, 0.52], head * step(1.52, 1.60, z) * step(1.30, 1.22, y))
        horn = head * step(1.655, 1.675, y - 0.12 * (0.2 - x)) * step(0.17, 0.19, x)
        c = mix(c, [0.90, 0.85, 0.70], horn)
        c = mix(c, [0.16, 0.13, 0.12], horn * step(1.90, 1.97, y))
        c = mix(c, [0.10, 0.08, 0.07], np.char.startswith(on, "foot") * step(0.17, 0.12, y))
        return mix(c, [0.10, 0.07, 0.05], (on == "tail.end") * step(0.86, 0.80, y))

    eyes = ((0.178, 1.505, 1.330), 0.028, (0.20, 0.10, 0.05))
    nose = ((0, 1.150, 1.735), 0.070)
    fur = (30, 30, 14, 0.24)


class Small(Beast):
    """What has no four legs that follow its feet."""
    fine, smooth, triangles = 0.010, 4, 1300
    breaths = 2

    def web(self, joint, a, b, thick, many=6):
        """Something flat between the lines `a` and `b`, two places each."""
        a, b = V(a, float), V(b, float)
        for k in np.linspace(0, 1, many):
            self.lump(joint, a[0] * (1 - k) + a[1] * k, thick, b[0] * (1 - k) + b[1] * k, thick * 0.7)

    def stand(self, t):
        return self.walk(t)

    def die(self, t):
        over = float(step(0, 0.7, V(t)))
        return {self.names[0]: (0, 0, 1.6 * over)}, V([0, (self.thick - self.rest[0][1]) * over, 0])


class Chicken(Small):
    high, thick = 0.42, 0.14
    seconds = {"walk": 0.50, "stand": 6.0, "die": 0.9}

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.40, 0.0))
        joint("neck", "body", (0, 0.48, 0.17))
        joint("head", "neck", (0, 0.69, 0.27))
        joint("tail", "body", (0, 0.48, -0.18))
        lump("body", (0, 0.40, -0.10), 0.150, (0, 0.38, 0.10), 0.165, 0.86)
        for side in (1, -1):
            lump("body", (side * 0.125, 0.42, 0.06), 0.070, (side * 0.11, 0.42, -0.20), 0.030, 0.6)
        lump("neck", (0, 0.44, 0.15), 0.115, (0, 0.67, 0.26), 0.055)
        lump("head", (0, 0.71, 0.27), 0.064, (0, 0.70, 0.30), 0.056)
        lump("head", (0, 0.695, 0.35), 0.022, (0, 0.680, 0.41), 0.007)
        for i in range(3):
            lump("head", (0, 0.775 + 0.012 * (i == 1), 0.325 - 0.045 * i), 0.022, wide=0.6)
        lump("head", (0, 0.64, 0.345), 0.020, (0, 0.61, 0.345), 0.016, 0.7)
        for i in range(4):
            lump("tail", (0, 0.46, -0.20), 0.055, (0, 0.74 - 0.075 * i, -0.33 - 0.055 * i), 0.026, 0.6)
        for name, side in (("l", 1), ("r", -1)):
            joint(f"upper.{name}", "body", (side * 0.07, 0.30, 0.0))
            joint(f"foot.{name}", f"upper.{name}", (side * 0.07, 0.03, 0.02))
            lump(f"upper.{name}", (side * 0.07, 0.29, 0.0), 0.062, (side * 0.07, 0.20, 0.0), 0.022)
            lump(f"upper.{name}", (side * 0.07, 0.20, 0.0), 0.018, (side * 0.07, 0.03, 0.02), 0.015)
            for turn in (-0.45, 0.0, 0.45):
                lump(f"foot.{name}", (side * 0.07, 0.018, 0.02), 0.015, (side * 0.07 + 0.09 * math.sin(turn), 0.013, 0.02 + 0.10 * math.cos(turn)), 0.010)

    def walk(self, t):
        a = TWO * t
        turns = {"neck": (0.22 * math.sin(2 * a), 0, 0), "head": (-0.22 * math.sin(2 * a), 0, 0), "body": (0, 0, 0.05 * math.sin(a))}
        for name, at in (("l", a), ("r", a + math.pi)):
            turns[f"upper.{name}"] = (0.62 * math.sin(at), 0, 0)
            turns[f"foot.{name}"] = (-0.62 * math.sin(at) + 0.6 * max(0, math.cos(at)), 0, 0)
        return turns, V([0, 0.012 * abs(math.cos(a)), 0])

    def stand(self, t):
        pick = float(step(0.15, 0.22, V(t)) - step(0.62, 0.70, V(t)))
        pecks = 0.5 + 0.5 * math.sin(9 * TWO * t)
        turns = {"body": (0.55 * pick, 0, 0), "neck": ((0.65 + 0.45 * pecks) * pick, 0.5 * math.sin(2 * TWO * t) * (1 - pick), 0),
                 "head": (0.35 * pick, 0.4 * math.sin(3 * TWO * t) * (1 - pick), 0)}
        for name in "lr":
            turns[f"upper.{name}"] = (-0.55 * pick, 0, 0)
        return turns, V([0, 0, 0])

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.93, 0.89, 0.80]), (len(p), 1))
        c = mix(c, [0.70, 0.42, 0.20], step(0.45, 0.62, noise(p * [16, 20, 11], 4) + 0.2 * (y - 0.4)) * 0.8 * (on == "body"))
        c = mix(c, [0.62, 0.32, 0.12], (on == "tail") * step(-0.24, -0.34, z))
        leg = legs_of(on) & (y < 0.21)
        c = mix(c, [0.92, 0.62, 0.12], leg * 1.0)
        head = on == "head"
        c = mix(c, [0.95, 0.68, 0.14], head * step(0.350, 0.360, z) * (y > 0.655))
        red = head & ((y > 0.762) | ((y < 0.648) & (z > 0.31)))
        return mix(c, [0.86, 0.08, 0.06], red * 1.0)

    eyes = ((0.054, 0.722, 0.318), 0.012, (0.75, 0.35, 0.05))
    nose = None
    fur = (60, 60, 25, 0.14)


class Bug(Small):
    """A beetle of the Dark Tribe: as large as a dog, black and violet."""
    high, thick = 0.32, 0.16
    fine, triangles = 0.013, 1700
    seconds = {"walk": 0.55, "stand": 5.0, "die": 0.9}
    FEET = (("a", 0.30, 0.30), ("b", 0.02, 0.0), ("c", -0.26, -0.32))

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.30, -0.08))
        joint("head", "body", (0, 0.29, 0.34))
        lump("body", (0, 0.32, -0.30), 0.210, (0, 0.33, 0.02), 0.260, 1.12)
        lump("body", (0, 0.30, 0.22), 0.190, (0, 0.29, 0.28), 0.170, 1.12)
        lump("head", (0, 0.28, 0.42), 0.130, (0, 0.27, 0.48), 0.105, 1.1)
        for side in (1, -1):
            lump("head", (side * 0.06, 0.24, 0.54), 0.034, (side * 0.13, 0.22, 0.66), 0.024)
            lump("head", (side * 0.13, 0.22, 0.66), 0.024, (side * 0.04, 0.22, 0.76), 0.008)
            lump("head", (side * 0.06, 0.36, 0.50), 0.014, (side * 0.18, 0.52, 0.68), 0.009)
        for foot, z, ahead in self.FEET:
            for name, side in (("l", 1), ("r", -1)):
                joint(f"upper.{foot}{name}", "body", (side * 0.20, 0.27, z))
                knee = (side * 0.46, 0.40, z + ahead * 0.45)
                lump(f"upper.{foot}{name}", (side * 0.18, 0.27, z), 0.040, knee, 0.028)
                lump(f"upper.{foot}{name}", knee, 0.028, (side * 0.62, 0.015, z + ahead * 0.8), 0.012)

    def walk(self, t):
        turns = {"body": (0, 0.03 * math.sin(TWO * t), 0.02 * math.sin(TWO * t)), "head": (0.05 * math.sin(2 * TWO * t), 0, 0)}
        for i, (foot, *_) in enumerate(self.FEET):
            for name, side in (("l", 1), ("r", -1)):
                a = TWO * t + math.pi * ((i + (side < 0)) % 2)
                turns[f"upper.{foot}{name}"] = (0, side * 0.32 * math.sin(a), side * 0.22 * max(0, math.cos(a)))
        return turns, V([0, 0.008 * math.sin(2 * TWO * t), 0])

    def stand(self, t):
        return {"head": (0.08 * math.sin(3 * TWO * t), 0.25 * math.sin(TWO * t), 0)}, V([0, 0.006 * math.sin(2 * TWO * t), 0])

    def die(self, t):
        over = float(step(0, 0.6, V(t)))
        turns = {"body": (0, 0, math.pi * over)}
        for i, (foot, *_) in enumerate(self.FEET):
            for name, side in (("l", 1), ("r", -1)):
                turns[f"upper.{foot}{name}"] = (0, 0, side * (0.8 + 0.2 * math.sin(9 * TWO * t + i)) * over)
        return turns, V([0, 0.02 * over + 0.5 * math.sin(math.pi * over) * (1 - over), 0])

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.17, 0.10, 0.25]), (len(p), 1))
        shell = (on == "body") * step(0.27, 0.33, y)
        c = mix(c, [0.36, 0.15, 0.52], shell * (0.6 + 0.4 * noise(p * 12)))
        c = mix(c, [0.62, 0.42, 0.80], shell * step(0.82, 0.98, n[:, 1]) * 0.45)
        # Where the wings meet, and where the neck begins
        c = mix(c, [0.05, 0.03, 0.07], shell * np.maximum(step(0.016, 0.008, x) * (z < 0.19), step(0.018, 0.010, np.abs(z - 0.20))))
        spots = step(0.055, 0.045, np.hypot(x - 0.15, z + 0.08)) + step(0.045, 0.035, np.hypot(x - 0.13, z + 0.32))
        c = mix(c, [0.75, 0.86, 0.12], shell * np.clip(spots, 0, 1))
        return mix(c, [0.06, 0.05, 0.08], legs_of(on) * 0.8)

    eyes = ((0.098, 0.315, 0.520), 0.028, (0.95, 0.15, 0.05))
    nose = None
    fur = (40, 40, 20, 0.12)


class Flier(Small):
    """Its place is the middle of its body."""
    beats, glides = 1, 0.0
    seconds = {"walk": 0.5, "stand": 0.5, "die": 0.5}
    up, down = 0.9, -0.5

    def wing(self, name, root, *parts):
        """Two parts, each four corners: front and back at the body, front and back outside."""
        on = "body"
        for i, (a, b, c, d, thick) in enumerate(parts):
            for side, end in ((1, "l"), (-1, "r")):
                flip = V([side, 1, 1])
                joint = f"{name}{i}.{end}"
                at = V(root if i == 0 else (V(a) + b) / 2, float) * flip
                self.joint(joint, on if i == 0 else f"{name}{i - 1}.{end}", tuple(at))
                self.web(joint, (V(a) * flip, V(b) * flip), (V(c) * flip, V(d) * flip), thick, 9)

    def walk(self, t):
        a = TWO * t * self.beats
        middle, reach = (self.up + self.down) / 2, (self.up - self.down) / 2
        turns = {"body": (0.05 * math.sin(a), 0, 0)}
        for name in self.names:
            if name[0] != "w":
                continue
            side = 1 if name.endswith(".l") else -1
            if name[4] == "0":
                turns[name] = (0, 0, side * (middle + reach * math.sin(a)))
            else:
                turns[name] = (0, 0, side * 0.55 * reach * math.sin(a - 1.1))
        return turns, V([0, -0.10 * self.high * math.sin(a), 0])


class Butterfly(Flier):
    high, thick = 0.2, 0.03
    fine, triangles, smooth = 0.0065, 900, 2
    seconds = {"walk": 0.36, "stand": 0.36, "die": 0.5}
    up, down = 1.35, -0.45

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0, 0))
        lump("body", (0, 0, 0.09), 0.022, (0, -0.01, -0.14), 0.012)
        lump("body", (0, 0.008, 0.115), 0.022)
        for side in (1, -1):
            lump("body", (side * 0.008, 0.015, 0.13), 0.006, (side * 0.05, 0.05, 0.22), 0.007)
        self.wing("wing", (0.01, 0.01, 0.03),
                  ((0.01, 0.01, 0.07), (0.01, 0.01, -0.02), (0.24, 0.01, 0.20), (0.22, 0.01, 0.01), 0.0085))
        for side, end in ((1, "l"), (-1, "r")):
            self.web(f"wing0.{end}", ((side * 0.01, 0.01, 0.0), (side * 0.01, 0.01, -0.06)), ((side * 0.19, 0.01, -0.02), (side * 0.10, 0.01, -0.20)), 0.0085, 9)

    def coat(self, p, n, on):
        x, z = np.abs(p[:, 0]), p[:, 2]
        c = np.tile(V([0.98, 0.62, 0.08]), (len(p), 1))
        c = mix(c, [0.98, 0.86, 0.25], step(0.12, 0.03, x))
        edge = np.maximum(step(0.185, 0.205, np.hypot(x * 0.85, z - 0.02)), step(0.030, 0.022, np.abs(z + 0.012 - 0.10 * x)) * 0.0)
        c = mix(c, [0.10, 0.06, 0.08], edge)
        c = mix(c, [0.25, 0.45, 0.95], step(0.026, 0.020, np.hypot(x - 0.15, z - 0.09)))
        c = mix(c, [0.98, 0.98, 0.95], step(0.012, 0.008, np.hypot(x - 0.21, z - 0.13)))
        return mix(c, [0.12, 0.08, 0.07], (on == "body") * 1.0)

    eyes = ((0.017, 0.016, 0.126), 0.009, (0.1, 0.1, 0.1))
    nose = None
    fur = (40, 40, 40, 0.08)


class Bird(Flier):
    high, thick = 0.3, 0.06
    fine, triangles, smooth = 0.0095, 1100, 3
    seconds = {"walk": 0.32, "stand": 0.32, "die": 0.5}

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0, 0))
        lump("body", (0, 0, -0.07), 0.055, (0, 0, 0.07), 0.082)
        lump("body", (0, 0.035, 0.16), 0.060)
        lump("body", (0, 0.030, 0.21), 0.020, (0, 0.022, 0.265), 0.006)
        self.web("body", ((0.025, 0.0, -0.12), (-0.025, 0.0, -0.12)), ((0.065, 0.005, -0.31), (-0.065, 0.005, -0.31)), 0.013, 6)
        self.wing("wing", (0.05, 0.03, 0.05),
                  ((0.05, 0.03, 0.10), (0.05, 0.03, -0.06), (0.24, 0.035, 0.13), (0.22, 0.03, -0.07), 0.0135),
                  ((0.24, 0.035, 0.13), (0.22, 0.03, -0.07), (0.42, 0.035, 0.0), (0.36, 0.03, -0.12), 0.0125))

    def coat(self, p, n, on):
        x, z = np.abs(p[:, 0]), p[:, 2]
        c = np.tile(V([0.20, 0.40, 0.72]), (len(p), 1))
        c = mix(c, [0.10, 0.18, 0.36], np.maximum(step(0.28, 0.40, x), step(-0.2, -0.28, z)))
        c = mix(c, [0.94, 0.62, 0.36], step(0.1, 0.5, -n[:, 1]) * (x < 0.09) * step(-0.05, 0.03, z))
        c = mix(c, [0.93, 0.92, 0.88], step(0.3, 0.7, -n[:, 1]) * (x >= 0.09) * 0.7)
        return mix(c, [0.93, 0.66, 0.15], (x < 0.03) * step(0.212, 0.218, z))

    eyes = ((0.050, 0.052, 0.187), 0.012, (0.03, 0.02, 0.02))
    nose = None
    fur = (50, 50, 22, 0.14)


class Gull(Flier):
    high, thick = 0.4, 0.09
    fine, triangles, smooth = 0.013, 1300, 3
    seconds = {"walk": 0.8, "stand": 0.8, "die": 0.6}
    up, down = 0.62, -0.32

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0, 0))
        lump("body", (0, 0, -0.15), 0.070, (0, 0, 0.10), 0.115)
        lump("body", (0, 0.03, 0.22), 0.082, (0, 0.035, 0.27), 0.076)
        lump("body", (0, 0.025, 0.34), 0.026, (0, 0.010, 0.43), 0.011)
        self.web("body", ((0.035, 0.0, -0.18), (-0.035, 0.0, -0.18)), ((0.11, 0.0, -0.44), (-0.11, 0.0, -0.44)), 0.017, 7)
        self.wing("wing", (0.07, 0.04, 0.05),
                  ((0.07, 0.04, 0.14), (0.07, 0.04, -0.08), (0.44, 0.07, 0.22), (0.42, 0.06, -0.02), 0.018),
                  ((0.44, 0.07, 0.22), (0.42, 0.06, -0.02), (0.92, 0.05, -0.02), (0.84, 0.05, -0.08), 0.0165))

    def coat(self, p, n, on):
        x, z = np.abs(p[:, 0]), p[:, 2]
        c = np.tile(V([0.95, 0.95, 0.93]), (len(p), 1))
        c = mix(c, [0.62, 0.67, 0.72], step(0.1, 0.5, n[:, 1]) * step(0.08, 0.13, x))
        c = mix(c, [0.08, 0.08, 0.09], step(0.70, 0.78, x))
        c = mix(c, [0.95, 0.95, 0.93], step(0.032, 0.022, np.abs(x - 0.85)) * step(-0.05, -0.03, z))
        return mix(c, [0.96, 0.72, 0.12], (x < 0.04) * step(0.335, 0.345, z))

    eyes = ((0.066, 0.062, 0.290), 0.014, (0.85, 0.70, 0.15))
    nose = None
    fur = (50, 50, 22, 0.06)


class Swimmer(Small):
    """`leap`: how high, how far, and how steep it comes out of the water and goes back."""
    seconds = {"walk": 1.6, "stand": 1.6, "die": 1.0}
    leap = (1.2, 2.4, 0.9)
    clips = {"walk": (16, False), "stand": (10, False), "die": (16, False)}

    def walk(self, t):
        high, far, steep = self.leap
        up = -self.deep + (high + self.deep) * math.sin(math.pi * t)
        bend = 0.30 * math.cos(math.pi * t)
        turns = {"body": (-steep * math.cos(math.pi * t), 0, 0)}
        for i, name in enumerate(self.names[1:]):
            turns[name] = (bend + 0.10 * math.sin(2 * TWO * t - 0.9 * i), 0, 0)
        return turns, V([0, up, far * (t - 0.5)])


class Fish(Swimmer):
    high, thick, deep = 0.2, 0.06, 0.35
    fine, triangles, smooth = 0.0095, 800, 3
    seconds = {"walk": 0.9, "stand": 0.9, "die": 0.9}
    leap = (0.62, 0.95, 1.0)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0, 0.02))
        joint("tail", "body", (0, 0, -0.14))
        lump("body", (0, 0, 0.09), 0.088, (0, 0, -0.08), 0.080, 0.55)
        lump("body", (0, -0.005, 0.18), 0.052, wide=0.6)
        lump("tail", (0, 0, -0.10), 0.072, (0, 0, -0.24), 0.030, 0.5)
        self.web("tail", ((0, 0.02, -0.24), (0, -0.02, -0.24)), ((0, 0.12, -0.38), (0, -0.12, -0.38)), 0.0125, 6)
        self.web("body", ((0, 0.07, 0.08), (0, 0.06, -0.08)), ((0, 0.15, 0.0), (0, 0.10, -0.12)), 0.0125, 5)
        for side in (1, -1):
            self.lump("body", (side * 0.04, -0.03, 0.10), 0.018, (side * 0.12, -0.08, 0.02), 0.010)

    def coat(self, p, n, on):
        c = np.tile(V([0.62, 0.72, 0.80]), (len(p), 1))
        c = mix(c, [0.16, 0.34, 0.50], step(-0.02, 0.05, p[:, 1]))
        c = mix(c, [0.94, 0.95, 0.94], step(-0.02, -0.06, p[:, 1]) * (on == "body"))
        c *= (0.93 + 0.12 * curls(p * 32, 3))[:, None]
        return mix(c, [0.86, 0.38, 0.18], step(-0.25, -0.29, p[:, 2]))

    eyes = ((0.042, 0.018, 0.168), 0.013, (0.95, 0.85, 0.30))
    nose = None
    fur = (60, 60, 60, 0.05)


class Dolphin(Swimmer):
    high, thick, deep = 0.6, 0.24, 1.1
    fine, triangles, smooth = 0.022, 1800, 6
    leap = (1.35, 3.4, 0.95)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0, 0.1))
        joint("tail", "body", (0, 0, -0.55))
        joint("tail.end", "tail", (0, 0, -1.10))
        lump("body", (0, 0, 0.42), 0.255, (0, 0, -0.25), 0.270, 0.92)
        lump("body", (0, 0.02, 0.76), 0.175, (0, 0, 0.42), 0.255, 0.95)
        lump("body", (0, -0.03, 0.92), 0.075, (0, -0.05, 1.16), 0.044, 1.15)
        lump("tail", (0, 0, -0.25), 0.270, (0, 0, -0.95), 0.105, 0.85)
        lump("tail.end", (0, 0, -0.95), 0.105, (0, 0, -1.28), 0.050, 0.8)
        self.web("body", ((0, 0.22, 0.14), (0, 0.22, -0.22)), ((0, 0.56, -0.24), (0, 0.50, -0.30)), 0.030, 7)
        for side in (1, -1):
            self.web("tail.end", ((side * 0.02, 0, -1.20), (side * 0.02, 0, -1.34)), ((side * 0.40, 0, -1.46), (side * 0.36, 0, -1.52)), 0.028, 6)
            self.web("body", ((side * 0.18, -0.12, 0.46), (side * 0.18, -0.12, 0.26)), ((side * 0.46, -0.32, 0.16), (side * 0.42, -0.32, 0.08)), 0.028, 6)

    def coat(self, p, n, on):
        y, z = p[:, 1], p[:, 2]
        c = np.tile(V([0.44, 0.55, 0.66]), (len(p), 1))
        c = mix(c, [0.24, 0.33, 0.44], step(0.02, 0.16, y))
        belly = step(-0.05, -0.12, y + 0.10 * np.sin(z * 2.2)) * (np.abs(p[:, 0]) < 0.24)
        return mix(c, [0.93, 0.94, 0.94], belly)

    eyes = ((0.152, 0.030, 0.800), 0.022, (0.05, 0.05, 0.06))
    nose = None
    fur = (12, 12, 5, 0.06)


class Shark(Swimmer):
    """Little more than its back and its fin comes out of the water; then it lifts its head."""
    high, thick, deep = 0.7, 0.28, 0.95
    fine, triangles, smooth = 0.026, 1800, 5
    seconds = {"walk": 2.4, "stand": 2.4, "die": 1.0}
    leap = (0.12, 3.4, 0.28)

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0, 0.1))
        joint("tail", "body", (0, 0, -0.65))
        joint("tail.end", "tail", (0, 0, -1.25))
        lump("body", (0, 0, 0.55), 0.300, (0, 0, -0.25), 0.310, 0.92)
        lump("body", (0, 0, 0.55), 0.300, (0, 0.03, 1.22), 0.090, 1.05)
        lump("tail", (0, 0, -0.25), 0.310, (0, 0.02, -1.05), 0.115, 0.85)
        lump("tail.end", (0, 0.02, -1.05), 0.115, (0, 0.03, -1.40), 0.060, 0.7)
        self.web("body", ((0, 0.26, 0.24), (0, 0.26, -0.22)), ((0, 0.78, -0.24), (0, 0.70, -0.30)), 0.036, 8)
        self.web("tail.end", ((0, 0.06, -1.32), (0, -0.02, -1.40)), ((0, 0.56, -1.74), (0, 0.46, -1.76)), 0.032, 6)
        self.web("tail.end", ((0, 0.03, -1.32), (0, -0.02, -1.40)), ((0, -0.32, -1.56), (0, -0.28, -1.60)), 0.032, 5)
        for side in (1, -1):
            self.web("body", ((side * 0.22, -0.10, 0.44), (side * 0.22, -0.10, 0.12)), ((side * 0.74, -0.26, -0.04), (side * 0.66, -0.26, -0.14)), 0.032, 8)

    def coat(self, p, n, on):
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]
        c = np.tile(V([0.36, 0.43, 0.49]), (len(p), 1))
        c = mix(c, [0.26, 0.32, 0.38], step(0.1, 0.3, y))
        c = mix(c, [0.92, 0.92, 0.90], step(-0.03, -0.09, y + 0.03 * noise(p * 8)))
        gills = step(0.35, 0.6, np.sin(z * 85)) * step(0.018, 0.010, np.abs(z - 0.60) - 0.10) * step(0.10, 0.06, np.abs(y - 0.0)) * (x > 0.15)
        return mix(c, [0.12, 0.13, 0.15], gills)

    eyes = ((0.165, 0.055, 0.960), 0.024, (0.02, 0.02, 0.02))
    nose = None
    fur = (12, 12, 5, 0.08)


class Monster(Swimmer):
    """A long neck comes out of the lake, looks about and goes down again; behind it two humps."""
    high, thick, deep = 1.4, 0.4, 2.9
    fine, triangles, smooth = 0.036, 3000, 6
    seconds = {"walk": 5.0, "stand": 5.0, "die": 1.2}

    def build(self):
        joint, lump = self.joint, self.lump
        joint("body", None, (0, 0.0, 0.0))
        joint("neck", "body", (0, 0.45, 0.35))
        joint("neck.end", "neck", (0, 1.50, 0.72))
        joint("head", "neck.end", (0, 2.45, 0.72))
        lump("body", (0, -0.10, 0.10), 0.480, (0, -0.15, -0.60), 0.500, 0.9)
        lump("body", (0, -0.25, -1.45), 0.420, (0, -0.35, -1.75), 0.380, 0.8)
        lump("body", (0, -0.40, -2.50), 0.330, (0, -0.55, -2.80), 0.250, 0.8)
        lump("neck", (0, 0.20, 0.25), 0.380, (0, 0.90, 0.62), 0.260)
        lump("neck", (0, 0.90, 0.62), 0.260, (0, 1.50, 0.72), 0.205)
        lump("neck.end", (0, 1.50, 0.72), 0.205, (0, 2.45, 0.70), 0.165)
        lump("head", (0, 2.66, 0.66), 0.360, (0, 2.60, 0.98), 0.300, 1.08)
        lump("head", (0, 2.54, 1.20), 0.215, (0, 2.48, 1.62), 0.190, 1.25)
        lump("head", (0, 2.22, 0.98), 0.130, (0, 2.14, 1.50), 0.120, 1.35)
        for side in (1, -1):
            lump("head", (side * 0.17, 2.90, 0.98), 0.130)
            lump("head", (side * 0.10, 2.64, 1.70), 0.055)
            # ears like fans, each with four rays
            tips = [(side * 0.62, 3.62, 0.42), (side * 1.06, 3.20, 0.30), (side * 1.10, 2.68, 0.28), (side * 0.80, 2.30, 0.36)]
            root = [(side * 0.28, 2.90, 0.62), (side * 0.32, 2.76, 0.60), (side * 0.32, 2.62, 0.60), (side * 0.28, 2.48, 0.62)]
            for a in range(3):
                self.web("head", (root[a], root[a + 1]), (tips[a], tips[a + 1]), 0.036, 8)
            for r, t in zip(root, tips):
                lump("head", r, 0.055, t, 0.030)
        for i in range(6):
            y = 0.75 + 0.30 * i
            z = float(np.interp(y, [0.2, 0.9, 1.5, 2.45], [-0.10, 0.36, 0.52, 0.55]))
            lump("neck" if y < 1.5 else "neck.end", (0, y, z + 0.05), 0.070, (0, y + 0.10, z - 0.10), 0.018, 0.5)
        for i in range(4):
            lump("body", (0, 0.32 - 0.05 * abs(i - 1), -0.10 - 0.24 * i), 0.080, (0, 0.52 - 0.06 * abs(i - 1), -0.20 - 0.24 * i), 0.020, 0.5)

    def walk(self, t):
        there = float(step(0, 0.18, V(t)) - step(0.82, 1.0, V(t)))
        look = math.sin(1.5 * TWO * t)
        turns = {
            "neck": (0.35 * (1 - there) + 0.06 * math.sin(2 * TWO * t), 0.12 * look, 0),
            "neck.end": (0.15 * (1 - there) - 0.08 * math.sin(2 * TWO * t), 0.25 * look, 0.05 * look),
            "head": (-0.25 * (1 - there) + 0.10 * math.sin(3 * TWO * t), 0.55 * look, 0),
        }
        return turns, V([0, -self.deep * (1 - there) - 0.05 * math.sin(2 * TWO * t), 0.9 * (t - 0.5)])

    def coat(self, p, n, on):
        y = p[:, 1]
        c = np.tile(V([0.20, 0.46, 0.30]), (len(p), 1))
        c = mix(c, [0.10, 0.28, 0.22], bumps(p, 5.0, 3) * 0.8)
        front = step(0.45, 0.8, n[:, 2]) * (on != "body")
        c = mix(c, [0.78, 0.78, 0.48], front * (0.75 + 0.25 * np.sign(np.sin(y * 42))))
        x, z = np.abs(p[:, 0]), p[:, 2]
        head = on == "head"
        c = mix(c, [0.10, 0.42, 0.20], head * 0.7)
        c = mix(c, [0.04, 0.22, 0.10], head * step(0.42, 0.60, x) * (0.5 + 0.5 * np.sin(np.arctan2(y - 2.7, x - 0.25) * 16)))
        # the mouth is red inside: the top of the lower jaw and what is above it
        return mix(c, [0.80, 0.08, 0.07], head * step(1.02, 1.10, z) * step(2.19, 2.23, y) * step(2.44, 2.38, y))

    eyes = ((0.185, 2.935, 1.055), 0.095, (0.96, 0.96, 0.92))
    nose = None
    fur = (9, 9, 9, 0.14)


KINDS = {"boar": Boar, "wolf": Wolf, "jaguar": Jaguar, "bull": Bull, "chicken": Chicken, "bug": Bug, "butterfly": Butterfly,
         "bird": Bird, "gull": Gull, "fish": Fish, "dolphin": Dolphin, "shark": Shark, "monster": Monster}


if __name__ == "__main__":
    beasts.KINDS = KINDS
    folder, *wanted = sys.argv[sys.argv.index("--") + 1:]
    for name in wanted or KINDS:
        beasts.make(name, folder)
