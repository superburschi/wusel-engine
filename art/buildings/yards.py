# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The trodden yard of a camp: a flat, rounded patch of ground with a gap in its edge where the path goes to the flag. Only
numbers, for `tents3.py` and `tents4.py`: what the ground and the fence are made of is said there.

The yard is planned as it is seen, with `across` to the right and `up` in pixels of ground, since it has to fit the room a
headquarters has in the picture; `Yard` gives points of the model."""
import math
import random


def model(across, up):
    """The point of the ground which the camera (45 degrees to the side, 42 down) shows there."""
    a, b = across / .7071, up / .4731
    return (b + a) / 2, (b - a) / 2


class Yard:
    """`mid`: its middle (across, up); `wide`, `high`: half its size; `flat`: 0 an ellipse, 1 a six-sided field with flat
    front and back; `gap`: where the way out is (across, from the middle), `free`: how wide, along the ground."""

    def __init__(self, mid, wide, high, flat=.6, gap=44, free=36, seed=3):
        self.mid, self.wide, self.high, self.flat = mid, wide, high, flat
        self.rnd = random.Random(seed)
        self.wave = [(k, self.rnd.uniform(-1, 1), self.rnd.uniform(0, 6.28)) for k in (2, 3, 5, 7)]
        n = 720
        self.line = [self.edge(2 * math.pi * i / n) for i in range(n)]
        self.long = [0.0]
        for i in range(n):
            self.long.append(self.long[-1] + math.dist(self.line[i], self.line[(i + 1) % n]))
        front = [i for i in range(n) if self.seen(i)[1] < 0]
        self.way = self.long[min(front, key=lambda i: abs(self.seen(i)[0] - gap))]
        self.free = free
        self.centre = model(*mid)

    def seen(self, i):
        """Across and up from the middle."""
        x, y = self.line[i]
        return .7071 * (x - y) - self.mid[0], .4731 * (x + y) - self.mid[1]

    def edge(self, w, out=0.0):
        """The point of the edge in direction w (0 right, a quarter up), `out` further away."""
        c, s = math.cos(w), math.sin(w)
        round_ = 1.0
        six = min(1 / max(abs(s), 1e-6), 1 / (abs(c) + .52 * abs(s))) * 1.0
        q = round_ + (six - round_) * self.flat
        q *= 1 + .012 * sum(a * math.sin(k * w + b) for k, a, b in self.wave)
        return model(self.mid[0] + (self.wide * q + out) * c, self.mid[1] + (self.high * q + out * .67) * s)

    def at(self, s):
        """The point `s` along the edge, and the direction along it."""
        whole = self.long[-1]
        s %= whole
        lo, hi = 0, len(self.line)
        while hi - lo > 1:
            m = (lo + hi) // 2
            lo, hi = (m, hi) if self.long[m] <= s else (lo, m)
        a, b = self.line[lo], self.line[(lo + 1) % len(self.line)]
        d = math.dist(a, b) or 1
        t = (s - self.long[lo]) / d
        along = ((b[0] - a[0]) / d, (b[1] - a[1]) / d)
        return (a[0] + along[0] * d * t, a[1] + along[1] * d * t), along

    def posts(self, step):
        """Places along the fence from one side of the gap round to the other, about `step` apart: (point, along)."""
        span = self.long[-1] - self.free
        n = max(2, round(span / step))
        return [self.at(self.way + self.free / 2 + span * i / n) for i in range(n + 1)]

    def ground(self, rings=9, n=150, out=5.0, ragged=3.0):
        """Points and faces of the trodden ground; its edge is uneven and lies a little outside of the fence."""
        noise = [self.rnd.uniform(-1, 1) for _ in range(n)]
        rough = [(noise[i] + noise[(i + 1) % n] * .6 + noise[i - 1] * .6) * ragged * .6 for i in range(n)]
        verts = [(*model(*self.mid), 0.0)]
        for k in range(1, rings + 1):
            t = k / rings
            for i in range(n):
                x, y = self.edge(2 * math.pi * i / n, out + rough[i])
                verts.append((verts[0][0] + (x - verts[0][0]) * t, verts[0][1] + (y - verts[0][1]) * t, 0.0))
        faces = [(0, 1 + i, 1 + (i + 1) % n) for i in range(n)]
        for k in range(rings - 1):
            a, b = 1 + k * n, 1 + (k + 1) * n
            faces += [(a + i, b + i, b + (i + 1) % n, a + (i + 1) % n) for i in range(n)]
        return verts, faces

    def path(self, start, wide=13, beyond=8, n=36):
        """The way from the entrance `start` through the gap: a strip as points and faces."""
        g, along = self.at(self.way)
        o = (along[1], -along[0])                       # out of the yard: the edge runs against the clock
        end = g[0] + o[0] * beyond, g[1] + o[1] * beyond
        verts = []
        for i in range(n + 1):
            t = i / n
            mid = [(1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c for a, b, c in zip(start, g, end)]
            d = [2 * (1 - t) * (b - a) + 2 * t * (c - b) for a, b, c in zip(start, g, end)]
            q = math.hypot(*d) or 1
            h = wide * (.5 + self.rnd.uniform(-.06, .06)) * min(1, 1.7 * math.sqrt(max(0, 1 - t)))
            verts += [(mid[0] - d[1] / q * h, mid[1] + d[0] / q * h, 0.0), (mid[0] + d[1] / q * h, mid[1] - d[0] / q * h, 0.0)]
        return verts, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(n)]

    def door(self, out=6):
        """The point just outside of the gap."""
        g, along = self.at(self.way)
        return g[0] + along[1] * out, g[1] - along[0] * out

    def front(self, count, out=4):
        """Points at the foot of the fence on the side that is looked at, outside."""
        found = []
        while len(found) < count:
            p, along = self.at(self.rnd.uniform(0, self.long[-1]))
            q = p[0] + along[1] * out, p[1] - along[0] * out
            i = .4731 * (q[0] + q[1]) - self.mid[1]
            if i < -.25 * self.high and math.dist(p, self.at(self.way)[0]) > self.free * .8:
                found.append(q)
        return found
