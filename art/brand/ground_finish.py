# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The air over the picture of ground.py: sky, clouds, the sea, haze and mist, and the light of the whole picture.
python3 ground_finish.py paint IN.png OUT.png               # IN.npy (distances) and IN-sea.npy lie beside it
python3 ground_finish.py pack IN.png OUT.webp WIDTHxHEIGHT [quality]   # the file for the page
python3 ground_finish.py tiny IN.png OUT.webp WIDTHxHEIGHT             # what stands there first, and stretched behind other pages"""
import sys

import numpy as np

F = 2059                                                    # a unit at the distance F is a pixel wide: the page sees 50 degrees
HIGH, LINE = 1000, 262                                      # the eye is so many units above the sea; the page's row of the horizon
SKY = [(-40, (38, 54, 82)), (90, (66, 86, 116)), (180, (116, 130, 148)), (LINE, (190, 180, 168))]   # row and colour
CLOUD, SHADE = (214, 196, 180), (62, 76, 100)
AIR = (150, 156, 168)
DEEP = (28, 52, 70)
SMOKE = [(1003, 716, 80, 44), (446, 700, 70, 34)]           # from where, how high, how far the wind takes it


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def fractal(X, Y, scale, seed=0, octaves=5):
    rng = np.random.RandomState(seed)
    out, amp, total = np.zeros(X.shape), 1.0, 0
    for _ in range(octaves):
        g = rng.rand(64, 64)
        x, y = X / scale % 64, Y / scale % 64
        i, j = x.astype(int) % 64, y.astype(int) % 64
        fx, fy = x - np.floor(x), y - np.floor(y)
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        a = g[i, j] * (1 - fx) + g[(i + 1) % 64, j] * fx
        b = g[i, (j + 1) % 64] * (1 - fx) + g[(i + 1) % 64, (j + 1) % 64] * fx
        out += amp * (a * (1 - fy) + b * fy)
        total += amp
        amp, scale = amp * .5, scale / 2.03
    return out / total


def track(d, *pairs):
    """A line over the land: at these distances it is in these columns of the page."""
    return np.interp(np.log(np.maximum(d, 1)), [np.log(p[0]) for p in pairs], [p[1] for p in pairs])


def dark(u, d, X):
    """How much of the ground belongs to the Dark Tribe."""
    return smooth(-80, 80, u - track(d, (2400, 1500), (4000, 1478), (6000, 1490), (12000, 1530), (30000, 1560)) + 420 * (fractal(X, d, 700, 71, 5) - .5))


def heaven(X, Y):
    s = np.stack([np.interp(Y, [r[0] for r in SKY], [r[1][i] for r in SKY]) for i in range(3)], -1)
    up = np.clip(LINE - Y, 0, None)                         # clouds lie flatter towards the horizon
    c = smooth(.46, .74, fractal(X * .9 + 4000 + up * 2, 900 + 46800 / (up + 60) + Y * 2, 330, 5, 6)) * smooth(0, 60, up) * .7
    t = (1 - smooth(20, 190, up))[..., None]
    return s + (np.array(SHADE) * (1 - t) + np.array(CLOUD) * t - s) * c[..., None]


def paint(source, out):
    from PIL import Image
    a = np.asarray(Image.open(source).convert("RGBA"), np.float32)
    far, sea = np.load(source[:-4] + ".npy"), np.load(source[:-4] + "-sea.npy")
    h, w = far.shape
    Y, X = np.mgrid[0:h, 0:w].astype(np.float32)
    E = np.hypot((X + .5) / w - .5, ((Y + .5) / h - .5) * .9) * 2       # how near the edge
    Y, X = (Y + .5) * 1080 / h, (X + .5 - w / 2) * 1080 / h + 960       # pixels of the page
    d = far / np.sqrt(1 + ((X - 960) ** 2 + (Y - LINE) ** 2) / F ** 2)
    z = HIGH - (Y - LINE) * d / F                            # how high the place is that one sees
    x_, d_ = (X - 960) * d / F + 9e4, d + 9e4
    t = a[..., 3:] / 255
    see = sea.clip(0, 1) * smooth(.3, 1, t[..., 0])
    # the land in calmer colours, no two meadows alike
    land = a[..., :3]
    grey = land.mean(-1, keepdims=True)
    land = (grey + (land - grey) * .74) * np.array((1.18, 1.10, 1.0))
    green = np.clip(land[..., 1] - np.maximum(land[..., 0] * 1.05, land[..., 2]), 0, None)
    land = land + (green * smooth(8, 40, green))[..., None] * np.array((.10, -.62, -.10))
    land *= 1 + (fractal(x_, d_, 1400, 61) - .5)[..., None] * np.array((.7, .5, .3))
    # the Dark Tribe's: ash; mushrooms and witches' light keep their colour
    violet = smooth(.25, .8, np.clip((land[..., 2] + land[..., 0]) * .5 - land[..., 1], 0, 40) / 40)[..., None]
    ash = land.mean(-1, keepdims=True) * .62 * np.array((1.02, .90, 1.06)) * (1 + .5 * (fractal(x_, d_, 160, 63, 4) - .5))[..., None]
    k = dark(X, d, x_ - 9e4)[..., None] * (1 - see[..., None])
    land += (ash + (land - ash) * violet - land) * k
    # the sea is the sky upside down, and darker where one looks down at it
    low = Y - LINE
    wave = (fractal(x_ * .8 + 1.8e4, d * .55 + 9e4, 60, 12) - .5) * (1 - smooth(5000, 26000, d)) * .9
    mirror = heaven(X + wave * 60, LINE - low * .55 - 3 - np.abs(wave) * 40)
    much = np.interp(low, [0, 60, 200, 500, 820], [.96, .82, .56, .34, .22]) + wave * .35 + (fractal(x_, d * .35 + 9e4, 900, 13, 4) - .5) * .18
    much = np.clip(much, .05, 1)[..., None]
    land += (np.array(DEEP) * (1 - much) + mirror * much - land) * (see * .94)[..., None]
    # haze, and mist in the low places
    rim = np.array(AIR) + (np.array(SKY[-1][1]) - np.array(AIR)) * smooth(6000, 40000, d)[..., None]
    fog = np.clip(1 - np.exp(-(d / 22000) ** 1.25), 0, .90)
    mist = .55 * smooth(2700, 6500, d) * (1 - smooth(15000, 30000, d) * .5) * np.exp(-np.clip(z, 0, None) / 110)
    mist = mist * smooth(.36, .62, fractal(x_, d * 1.4 + 9e4, 1500, 9)) * (1 - see * .72)
    fog = 1 - (1 - fog) * (1 - mist)
    land += (rim - land) * fog[..., None]
    p = heaven(X, Y) * (1 - t) + land * t
    for x, y, high, wind in SMOKE:
        up = np.clip((y - Y) / high, 0, 1)
        s = np.exp(-((X - x - wind * up ** 1.4 - 9 * np.sin(up * 7 + x) * up) / (1.6 + 13 * up)) ** 2) * (1 - up) ** .8 * ((Y < y) & (Y > y - high))
        s = s * (.35 + .9 * fractal(X * 3 + 9000 + x * 9, Y * 2, 40, 19, 4)) * .5
        p += (np.array(AIR) * 1.2 - p) * s[..., None]
    p *= ((1 - .34 * smooth(.6, 1.3, E)) * (1 - .10 * smooth(250, 400, Y)))[..., None]
    p += (np.random.RandomState(1).rand(h, w, 1) - .5) * 1.8  # no steps in the sky
    Image.fromarray(np.clip(p, 0, 255).astype(np.uint8)).save(out)


def pack(source, out, size, quality=84):
    from PIL import Image
    w, h = (int(n) for n in size.split("x"))
    p = Image.open(source).convert("RGB")
    if p.size != (w, h):
        p = p.resize((w, h), Image.LANCZOS)
    p.save(out, quality=int(quality), method=6)
    a = np.asarray(Image.open(out).convert("RGB"), np.float32)[:h // 6].mean((0, 2))
    print(out, p.size, "brightest column above:", round(float(a.max())))   # (the test of the page wants less than 140)


def tiny(source, out, size):
    """Soft, and nowhere so bright that light letters could not be read on it."""
    from PIL import Image, ImageFilter
    w, h = (int(n) for n in size.split("x"))
    p = Image.open(source).convert("RGB")
    p = p.filter(ImageFilter.GaussianBlur(p.width / w * .9)).resize((w, h), Image.LANCZOS)
    a = np.asarray(p, np.float32)
    light = a.mean(-1, keepdims=True)
    a = a * (104 * (1 - np.exp(-light / 104))) / np.maximum(light, 1)
    p = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))
    p.save(out, lossless=True, method=6)
    print(out, p.size, "mean", round(float(a.mean())), "brightest", round(float(a.mean(-1).max())))


if __name__ == "__main__":
    dict(paint=paint, pack=pack, tiny=tiny)[sys.argv[1]](*sys.argv[2:])
