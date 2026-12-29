# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Makes the charburner's pile for `wild.rs`: logs, their cover of earth, the coal, and what is left in the end.
All its stages are variants of one thing, in the order in which they come (STAGES). A person beside it is 2.5 high.
PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python pile.py -- FOLDER"""
import os
import sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from plants import plant, rgb  # noqa: E402
from trees import UP, mix, turned, unit, write  # noqa: E402

# The wood in four steps, the cover in three, smouldering, uncovered in five, the coal in six, ashes
STAGES = [("wood", k / 4) for k in range(1, 5)] + [("cover", k / 3) for k in range(1, 4)] + [("smoulder", 1.0)] \
    + [("open", k / 6) for k in range(1, 6)] + [("coal", 1 - k / 6) for k in range(6)] + [("ashes", 0.0)]
WIDE, HIGH = 2.75, 2.6
EARTH = [rgb(150, 112, 62), rgb(126, 90, 50), rgb(166, 130, 78)]
COAL = [rgb(34, 34, 40), rgb(22, 22, 27), rgb(52, 53, 62)]
WOOD = [rgb(150, 88, 42), rgb(126, 70, 32), rgb(172, 108, 56)]


TABLE = np.random.default_rng(5).uniform(-1, 1, (16, 16, 16))


def noise(places, fine):
    """The same bumps at the same place for every distance and every stage."""
    at = np.asarray(places) * fine + 100
    low = np.floor(at).astype(int)
    t = at - low
    t = t * t * (3 - 2 * t)
    out = 0
    for corner in np.ndindex(2, 2, 2):
        share = np.prod(np.where(np.array(corner) == 1, t, 1 - t), -1)
        i = (low + corner) % 16
        out = out + share * TABLE[i[..., 0], i[..., 1], i[..., 2]]
    return out


def dome(k):
    """How far out and how high at the part `k` of the way from its foot to its top: steep below, round above."""
    w = k * np.pi / 2
    return np.cos(w) ** 0.8, np.sin(w) ** 0.92


def fields(rows, columns):
    n = columns + 1
    i = (np.arange(rows)[:, None] * n + np.arange(columns)).reshape(-1)
    return np.concatenate([np.stack([i, i + n, i + 1], 1), np.stack([i + 1, i + n, i + n + 1], 1)])


def sheet(t, places, normals, colours, triangles):
    count = len(places)
    t.hard.add(places, normals, np.zeros((count, 2)), np.zeros((count, 2)), np.concatenate([np.clip(colours, 0, 1), np.ones((count, 1))], 1), triangles)


def net(high, wide, rows, columns, bump, fine):
    """Corners of a round thing, their normals, and where on it they are."""
    k, a = np.meshgrid(np.linspace(0, 1, rows + 1), np.linspace(0, 2 * np.pi, columns + 1), indexing="ij")
    out, up = dome(k)
    places = np.stack([np.cos(a) * (out * wide + 0.02), up * high, np.sin(a) * (out * wide + 0.02)], -1)
    places *= 1 + bump * noise(places, fine)[..., None]
    along, over = np.gradient(places, axis=1), np.gradient(places, axis=0)
    along[:, 0] = along[:, -1] = places[:, 1] - places[:, -2]
    normals = np.cross(along, over)
    normals *= np.sign((normals * places).sum(-1, keepdims=True) + 1e-9)
    normals[-1] = UP
    return places.reshape(-1, 3), unit(normals.reshape(-1, 3)), k.reshape(-1), a.reshape(-1)


def cut(places, normals, colours, triangles, there):
    """What of a net is left where `there` is more than nothing: its edge is dark and bends inwards."""
    rows = np.concatenate([places, normals, colours], 1).tolist()
    left, known = [], {}

    def edge(a, b):
        if (a, b) not in known:
            part = there[a] / (there[a] - there[b])
            row = mix(np.array(rows[a]), np.array(rows[b]), part)
            row[:3] *= 0.955
            row[6:] *= 0.5
            known[a, b] = len(rows)
            rows.append(row.tolist())
        return known[a, b]

    for three in triangles.tolist():
        round_ = []
        for a, b in zip(three, three[1:] + three[:1]):
            if there[a] > 0:
                round_.append(a)
            if (there[a] > 0) != (there[b] > 0):
                round_.append(edge(a, b) if there[a] > 0 else edge(b, a))
        left += [[round_[0], round_[i], round_[i + 1]] for i in range(1, len(round_) - 1)]
    rows = np.array(rows)
    return rows[:, :3], rows[:, 3:6], rows[:, 6:], np.array(left)


def soot(t, part, wide):
    """Where it burned the earth is black, with a ragged edge. (The view makes the ground level and trodden there.)"""
    rows, columns = (10, 60) if part > 0.6 else (6, 22) if part > 0.3 else (4, 12)
    k, a = np.meshgrid(np.linspace(0, 1, rows + 1), np.linspace(0, 2 * np.pi, columns + 1), indexing="ij")
    k, a = k.reshape(-1), a.reshape(-1)
    places = np.stack([np.cos(a) * k * wide * 1.3, 0.12 - 0.09 * k, np.sin(a) * k * wide * 1.3], 1)
    grey = mix(rgb(38, 34, 33), rgb(92, 78, 66), np.clip(0.75 * k + 0.5 * noise(places, 1.6), 0, 1)[:, None])
    there = 1 / 1.3 - k + 0.16 * noise(places, 1.3) + 0.16 * noise(places, 3.7)
    sheet(t, *cut(places, np.repeat([UP], len(places), 0), grey, fields(rows, columns)[:, ::-1], there))


def log(t, a, b, thick, colour, sides):
    way = b - a
    long = np.linalg.norm(way)
    end = rgb(232, 196, 132)
    t.round(t.hard, a, [(0, thick, 0.8), (long, thick * 0.92, 1.08), (long, thick * 0.9, 1.0), (long + 0.01, 0.0, 0.95)],
            np.array([colour, colour, end, end]), sides, way)


def wood(t, r, part, much):
    """Two rounds of logs, the second on the first, so that they fill the cover; first there are few."""
    sides = 7 if part > 0.6 else 4
    lower, upper = ((2.6, 0.05), (1.9, 1.62)), ((1.98, 1.5), (0.22, 2.42))
    for (foot, low), (top, high) in (lower, upper):
        count = int(foot * 17 * (1 if part > 0.6 else 0.7 if part > 0.3 else 0.4))
        thick = 2 * np.pi * foot / count * 0.52
        # (few thick ones don't come through the cover either)
        less = max(thick - 0.2, 0)
        foot, top, high = foot - less, max(top - less, 0.1), high - less
        for i in range(count):
            colour = WOOD[r.integers(3)] * r.uniform(0.8, 1.15)
            a, up = i * 2 * np.pi / count + r.normal(0, 0.02), r.normal(0, 0.05)
            turn = r.normal(0, 0.05)
            if i / count < much:
                log(t, np.array([np.cos(a) * foot, low, np.sin(a) * foot]), np.array([np.cos(a + turn) * top, high + up, np.sin(a + turn) * top]),
                    thick * r.uniform(0.88, 1.08), colour, sides)


def earth(t, part, there, glows=False):
    """The cover: `there(k, places)` says where it lies, `k` from its foot to its top."""
    rows, columns = (18, 52) if part > 0.6 else (9, 24) if part > 0.3 else (6, 14)
    places, normals, k, a = net(HIGH, WIDE, rows, columns, 0.035, 2.4)
    spots = (noise(places, 1.6) + 0.8 * noise(places, 4.1))[:, None]
    colours = mix(mix(EARTH[0], EARTH[1], np.clip(spots, 0, 1)), EARTH[2], np.clip(-spots, 0, 1))
    colours *= (0.7 + 0.4 * k)[:, None]
    # The hole at its top through which it was lit, and small ones around its foot
    hole = np.clip((k - 0.93) / 0.05, 0, 1)
    for i in range(6):
        off = np.abs((a - i * np.pi / 3 - 0.5 + np.pi) % (2 * np.pi) - np.pi)
        hole = np.maximum(hole, np.clip(1.5 - off / 0.07, 0, 1) * np.clip(1.6 - np.abs(k - 0.16) / 0.06, 0, 1))
    colours = mix(colours, rgb(255, 96, 14) if glows else rgb(30, 22, 18), hole[:, None])
    sheet(t, *cut(places, normals, colours, fields(rows, columns), there(k, places)))


CORNERS = np.array([[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]], float)
SIDES = np.array([[2, 4, 0], [2, 0, 5], [2, 5, 1], [2, 1, 4], [3, 0, 4], [3, 5, 0], [3, 1, 5], [3, 4, 1]])


def lump(t, r, at, size, light):
    """A charred piece of wood with sharp edges."""
    x = turned(r.uniform(0, 6.3), r.uniform(-0.5, 0.5))
    y = unit(np.cross(x, r.normal(0, 1, 3)))
    corners = CORNERS * size * r.uniform(0.7, 1.0, (6, 1)) * [1.25, 1, 1]
    places = (at + corners @ np.array([x, y, np.cross(x, y)]))[SIDES]
    normals = unit(np.cross(places[:, 1] - places[:, 0], places[:, 2] - places[:, 0]))
    normals *= np.sign(((places.mean(1) - at) * normals).sum(1, keepdims=True))
    colours = COAL[r.integers(3)] * light * r.uniform(0.7, 1.5, (8, 1))
    sheet(t, places.reshape(-1, 3), np.repeat(normals, 3, 0), np.repeat(colours, 3, 0), np.arange(24).reshape(-1, 3))


def coal(t, r, part, much):
    """A heap of charred pieces; what is taken away is missing at one side first."""
    rows, columns = (9, 26) if part > 0.6 else (6, 16) if part > 0.3 else (4, 10)
    high, wide = HIGH * mix(0.14, 0.84, much), WIDE * mix(0.42, 0.86, much)
    places, normals, k, a = net(high, wide, rows, columns, 0.12, 1.9)

    def lean(places):
        """The side it is taken from."""
        side = np.clip(places[:, 0] / wide * 0.8 + places[:, 2] / wide * 0.6, 0, 1)
        return places * np.stack([np.ones_like(side), 1 - side * 0.9 * np.sin(np.pi * much), np.ones_like(side)], 1)

    sheet(t, lean(places), normals, COAL[1] * (0.7 + 0.5 * noise(places, 5)[:, None]), fields(rows, columns))
    count = int((50 + 270 * much ** 1.5) * (1 if part > 0.6 else 0.45 if part > 0.3 else 0.18))
    for i in range(count):
        up, w = (i + 0.5) / count, i * 2.399 + r.normal(0, 0.2)
        out, rise = dome(np.arcsin(up) * 2 / np.pi)
        at = np.array([np.cos(w) * out * wide, rise * high, np.sin(w) * out * wide])
        size = r.uniform(0.14, 0.24)
        larger = size / (1 if part > 0.6 else 0.72 if part > 0.3 else 0.5)
        at = lean((at * (1 + 0.12 * noise(at, 1.9) - (larger - size) / wide))[None])[0]
        lump(t, r, at, larger, 1.0)


def ashes(t, r, part):
    for i in range(int(26 * part) + 4):
        a, far = r.uniform(0, 6.3), np.sqrt(r.random()) * 1.7
        lump(t, r, np.array([np.cos(a) * far, 0.18, np.sin(a) * far]), r.uniform(0.08, 0.16), 1.0)


def pile(t, r, part, v):
    stage, much = STAGES[v]
    # (the same wood and coal in every stage)
    r = np.random.default_rng(77)
    if stage in ("open", "coal", "ashes"):
        soot(t, part, 2.3)
    if stage == "wood":
        wood(t, r, part, much)
    elif stage == "cover":
        if much < 1:
            wood(t, r, part, 1.0)
        earth(t, part, lambda k, at: much * 1.02 - k + 0.1 * noise(at, 1.8) * (much < 1))
    elif stage == "smoulder":
        earth(t, part, lambda k, at: k + 1, glows=True)
    elif stage == "open":
        coal(t, r, part, 1.0)
        # It is taken off from one side to the other, above first
        earth(t, part, lambda k, at: 1 - 1.9 * much - at[:, 0] / WIDE * 0.75 - k * 0.55 + 0.35 * noise(at, 1.8))
    elif stage == "coal":
        coal(t, r, part, much)
    else:
        ashes(t, r, part)


if __name__ == "__main__":
    write([plant("pile", 19, len(STAGES), pile)])
