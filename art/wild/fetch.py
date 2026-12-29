#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Fetches the free pictures of ground and bark and puts each into two: python3 -I fetch.py FOLDER

Everything is CC0 (no rights reserved), from Poly Haven and ambientCG; `LICENCES.md` says whose it is. Needs ImageMagick
(`convert`). What is there is not fetched again.

    ground/<name>.colour.png   colour, alpha: height of the bumps
    ground/<name>.bumps.png    slope to the right and up, roughness, openness to the sky
    bark/<name>.{colour,normal}.png
"""
import io
import json
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

AGENT = {"User-Agent": "asset-fetch/1.0"}

POLY = ["brown_mud_leaves_01", "coast_sand_01", "rock_face_03", "aerial_rocks_02", "snow_02", "burned_ground_01", "forest_leaves_02"]
AMBIENT = ["Grass004", "Ground037", "Ground080"]
BARK = ["bark_brown_02", "pine_bark", "bark_platanus"]


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=120) as answer:
        return answer.read()


def convert(*args):
    subprocess.run(["convert", *map(str, args)], check=True)


def poly_files(name):
    return json.loads(get(f"https://api.polyhaven.com/files/{name}"))


def poly_maps(name, wanted, into):
    files = poly_files(name)
    out = {}
    for ours, theirs in wanted.items():
        kinds = files[theirs]["1k"]
        kind = "png" if ours == "height" and "png" in kinds else "jpg"
        out[ours] = into / f"{ours}.{kind}"
        out[ours].write_bytes(get(kinds[kind]["url"]))
    return out


def ambient_maps(name, wanted, into):
    pack = zipfile.ZipFile(io.BytesIO(get(f"https://ambientcg.com/get?file={name}_1K-JPG.zip")))
    out = {}
    for ours, theirs in wanted.items():
        entry = next((n for n in pack.namelist() if n.endswith(f"_{theirs}.jpg")), None)
        if entry:
            out[ours] = into / f"{ours}.jpg"
            out[ours].write_bytes(pack.read(entry))
    return out


def ground(name, folder):
    done = folder / f"{name}.bumps.png"
    if done.exists():
        return
    raw = folder.parent / "raw" / name
    raw.mkdir(parents=True, exist_ok=True)
    if name in POLY:
        maps = poly_maps(name, {"colour": "Diffuse", "normal": "nor_gl", "surface": "arm", "height": "Displacement"}, raw)
        rough, open_ = [maps["surface"], "-channel", "G", "-separate"], [maps["surface"], "-channel", "R", "-separate"]
    else:
        maps = ambient_maps(name, {"colour": "Color", "normal": "NormalGL", "rough": "Roughness", "open": "AmbientOcclusion", "height": "Displacement"}, raw)
        rough = [maps["rough"], "-colorspace", "Gray"]
        open_ = [maps["open"], "-colorspace", "Gray"] if "open" in maps else ["-size", "1024x1024", "xc:white"]
    size = ["-resize", "1024x1024!"]
    convert("(", maps["colour"], *size, "-alpha", "off", ")",
            "(", maps["height"], "-colorspace", "Gray", *size, "-contrast-stretch", "1%x1%", "-depth", "8", ")",
            "-compose", "CopyOpacity", "-composite", "-depth", "8", f"PNG32:{folder / name}.colour.png")
    convert("(", maps["normal"], *size, "-channel", "R", "-separate", ")",
            "(", maps["normal"], *size, "-channel", "G", "-separate", ")",
            "(", *rough, *size, ")", "(", *open_, *size, ")",
            "-set", "colorspace", "sRGB", "-channel", "RGBA", "-combine", "-depth", "8", f"PNG32:{done}")


def bark(name, folder):
    done = folder / f"{name}.normal.png"
    if done.exists():
        return
    raw = folder.parent / "raw" / name
    raw.mkdir(parents=True, exist_ok=True)
    maps = poly_maps(name, {"colour": "Diffuse", "normal": "nor_gl"}, raw)
    for kind in ("colour", "normal"):
        convert(maps[kind], "-resize", "512x512!", "-depth", "8", f"PNG32:{folder / name}.{kind}.png")


def main():
    folder = Path(sys.argv[1])
    for part in ("ground", "bark"):
        (folder / part).mkdir(parents=True, exist_ok=True)
    for name in POLY + AMBIENT:
        ground(name, folder / "ground")
    for name in BARK:
        bark(name, folder / "bark")


main()
