#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Makes general.sf3, the recorded instruments of the program, from MuseScore General 0.2.

usage: make.py MuseScore_General.sf2 general.sf3

The source is https://ftp.osuosl.org/pub/musescore/soundfont/MuseScore_General/ (215,614,036
bytes, SHA-256 in SOURCE below), its licence stands in LICENSE.md beside this file. Kept is what
the pieces of Settlers I and II play: these programs, within these keys and velocities. The
recordings become Ogg Vorbis (needs ffmpeg with libvorbis), cut off behind the part that repeats;
the piano loses its loud recordings and one of its two sides."""

import concurrent.futures, hashlib, os, struct, subprocess, sys, tempfile

SOURCE = "ee51d2c4b1525e70f19a45909c4fd7a2e26d91d115fa89dbf5a6bc413d8b9bf3"
QUALITY = float(os.environ.get("QUALITY", "3"))
PIANO = 1
# seconds that are left of the longest recordings, with a fade at the end
LONGEST = 6.0
NOTICE = """MuseScore General 0.2, a selection of its instruments made for Wusel Engine: fewer of \
them, compressed again. Copyright (c) 2018-2019 S. Christian Collins (MuseScore General), 2014-2017 \
Michael Cowgill (FluidR3Mono), 2000-2002, 2008 Frank Wen (Fluid R3). Temple Blocks by Ethan Winer \
(2002), Drumline Cymbals by Michael Schorsch (2016). MIT licence: see LICENSE.md."""

# program: lowest and highest key, softest and hardest stroke
PROGRAMS = {
    1: (55, 91, 46, 120), 9: (77, 93, 21, 59), 10: (84, 91, 75, 75), 12: (84, 92, 37, 60),
    14: (40, 93, 51, 109), 25: (43, 74, 28, 127), 39: (29, 50, 71, 127), 40: (48, 72, 55, 94),
    44: (31, 84, 26, 110), 45: (26, 86, 15, 127), 46: (60, 96, 40, 64), 48: (27, 87, 21, 127),
    49: (36, 85, 32, 127), 51: (36, 50, 54, 78), 52: (45, 72, 24, 119), 60: (48, 79, 9, 127),
    69: (53, 79, 38, 88), 70: (49, 72, 41, 95), 71: (61, 77, 53, 87), 72: (60, 72, 80, 100),
    73: (55, 86, 8, 127), 75: (69, 88, 53, 102), 77: (70, 84, 48, 112), 82: (61, 80, 67, 119),
    88: (29, 94, 10, 113), 89: (69, 88, 54, 91), 95: (86, 86, 72, 72), 97: (62, 62, 69, 69),
    98: (72, 86, 40, 84), 100: (60, 91, 10, 85), 103: (50, 62, 81, 83), 107: (42, 80, 60, 108),
    116: (38, 75, 19, 127), 119: (58, 75, 84, 127),
}
DRUMS = [36, 37, *range(38, 56), 57, *range(59, 65), 81, 83, 84, 86, 87]

PAN, INSTRUMENT, KEYS, VELOCITIES, SAMPLE, MODE = 17, 41, 43, 44, 53, 54
HEAD, INST, SHDR = "<20sHHHIII", "<20sH", "<20sIIIIIBbHH"


def chunks(data, at, end):
    while at + 8 <= end:
        size = struct.unpack_from("<I", data, at + 4)[0]
        yield data[at:at + 4], at + 8, size
        at += 8 + size + (size & 1)


def chunk(name, body):
    return name + struct.pack("<I", len(body)) + body + b"\0" * (len(body) & 1)


class Zones:
    """Zones of presets or instruments: lists of generators and modulators."""

    def __init__(self, bags, generators, modulators):
        self.bags, self.generators, self.modulators = bags, generators, modulators

    def of(self, first, last):
        for n in range(first, last):
            (g, m), (g2, m2) = self.bags[n], self.bags[n + 1]
            yield self.generators[g:g2], self.modulators[m:m2]


def meets(zone, keys, strokes):
    values = dict(zone)
    ranges = ((values.get(KEYS, 0x7F00), keys), (values.get(VELOCITIES, 0x7F00), strokes))
    return all((r & 255) <= high and low <= r >> 8 for r, (low, high) in ranges)


def oggs(jobs):
    """Packs many recordings with one program: starting it takes longer than the work."""
    with tempfile.TemporaryDirectory() as folder:
        sources, targets = [], []
        for n, (pcm, rate, fade) in enumerate(jobs):
            with open(f"{folder}/{n}.raw", "wb") as f:
                f.write(pcm)
            sources += ["-f", "s16le", "-ar", str(rate), "-ac", "1", "-i", f"{folder}/{n}.raw"]
            filters = ["-af", f"afade=t=out:st={fade}:d={LONGEST - fade}"] if fade else []
            targets += ["-map", f"{n}:a", *filters, "-c:a", "libvorbis", "-q:a", str(QUALITY), "-map_metadata", "-1",
                        "-fflags", "+bitexact", "-flags:a", "+bitexact", "-f", "ogg", f"{folder}/{n}.ogg"]
        subprocess.run(["ffmpeg", "-v", "error", *sources, *targets], stdin=subprocess.DEVNULL, check=True)
        return [open(f"{folder}/{n}.ogg", "rb").read() for n in range(len(jobs))]


def main(source, target):
    data = open(source, "rb").read()
    if hashlib.sha256(data).hexdigest() != SOURCE:
        sys.exit("another version of the file")
    parts = {}
    for name, at, size in chunks(data, 12, len(data)):
        if name == b"LIST":
            parts.update({n: (a, s) for n, a, s in chunks(data, at + 4, at + size)})

    def records(name, form):
        at, size = parts[name]
        return list(struct.iter_unpack(form, data[at:at + size]))

    presets, instruments, samples = records(b"phdr", HEAD), records(b"inst", INST), records(b"shdr", SHDR)
    outer = Zones(records(b"pbag", "<HH"), records(b"pgen", "<HH"), records(b"pmod", "<HHhHH"))
    inner = Zones(records(b"ibag", "<HH"), records(b"igen", "<HH"), records(b"imod", "<HHhHH"))
    wanted = [(0, p, [(r[:2], r[2:])]) for p, r in PROGRAMS.items()]
    wanted.append((128, 0, [((k, k), (0, 127)) for k in DRUMS]))

    # which instruments the presets keep, and which of their zones
    kept, used = [], {}
    for bank, program, ranges in wanted:
        n = next(i for i, p in enumerate(presets) if (p[2], p[1]) == (bank, program))
        zones = []
        for generators, modulators in outer.of(presets[n][3], presets[n + 1][3]):
            number = dict(generators).get(INSTRUMENT)
            if number is None:
                zones.append((generators, modulators))
                continue
            here = [r for r in ranges if meets(generators, *r)]
            name = instruments[number][0]
            if (bank, program) == (0, PIANO):
                if b" FF" in name:
                    continue
                # (with the soft ones for every stroke)
                generators = [g for g in generators if g[0] != VELOCITIES]
                here = ranges
            if not here:
                continue
            found = used.setdefault(number, {})
            some = False
            for z, (g, m) in enumerate(inner.of(instruments[number][1], instruments[number + 1][1])):
                sample = dict(g).get(SAMPLE)
                if sample is None:
                    found[z] = (g, m)
                elif any(meets(g, *r) for r in here) and not (program == PIANO and bank == 0 and samples[sample][9] == 2):
                    if program == PIANO and bank == 0:
                        g = [v for v in g if v[0] != PAN]
                    found[z] = (g, m)
                    some = True
            if some:
                zones.append((generators, modulators))
        # two halves of the piano's velocities have the same instruments now
        unique = []
        for z in zones:
            if z not in unique:
                unique.append(z)
        kept.append((presets[n], unique))

    order = sorted(used)
    modes = {}
    for zones in used.values():
        common = {}
        for z, (g, _) in sorted(zones.items()):
            v = dict(g)
            if SAMPLE in v:
                modes.setdefault(v[SAMPLE], set()).add(v.get(MODE, common.get(MODE, 0)))
            elif z == 0:
                common = v
    numbers = sorted(modes)

    start = parts[b"smpl"][0]
    jobs, ends = [], []
    for n in numbers:
        _, first, last, _, repeat, rate, *_ = samples[n]
        if modes[n] == {1}:
            last = min(last, repeat + 64)
        fade = None
        if last - first > LONGEST * rate:
            if modes[n] & {1, 3}:
                # what repeats has to stay
                last = max(first + int(LONGEST * rate), min(last, repeat + 64))
            else:
                last, fade = first + int(LONGEST * rate), LONGEST - 1.5
        jobs.append((data[start + 2 * first:start + 2 * last], rate, fade))
        ends.append(last - first)
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        batches = [jobs[i:i + 40] for i in range(0, len(jobs), 40)]
        packed = [body for batch in pool.map(oggs, batches) for body in batch]

    sound, heads = bytearray(), []
    for n, body in zip(numbers, packed):
        name, first, _, a, b, rate, root, correction, _, _ = samples[n]
        repeat = (max(a - first, 0), max(b - first, 0))
        heads.append(struct.pack(SHDR, name, len(sound), len(sound) + len(body), *repeat, rate, root, correction, 0, 0x11))
        sound += body
    heads.append(struct.pack(SHDR, b"EOS", *[0] * 9))

    def lists(entries):
        """Bags, generators and modulators, and the first bag of each entry."""
        bags, generators, modulators, firsts = [], [], [], []
        for zones in entries:
            firsts.append(len(bags))
            for g, m in zones:
                bags.append((len(generators), len(modulators)))
                generators += g
                modulators += m
        firsts.append(len(bags))
        bags.append((len(generators), len(modulators)))
        pack = lambda form, rows, last: b"".join(struct.pack(form, *r) for r in [*rows, *last])
        return (firsts, pack("<HH", bags, []), pack("<HH", generators, [(0, 0)]), pack("<HHhHH", modulators, [(0,) * 5]))

    def renumber(zones, what, new):
        return [([(g, new.index(v) if g == what else v) for g, v in gens], mods) for gens, mods in zones]

    first, bags, gens, mods = lists([renumber(z, INSTRUMENT, order) for _, z in kept])
    heads_p = [struct.pack(HEAD, p[0], p[1], p[2], f, 0, 0, 0) for (p, _), f in zip(kept, first)]
    heads_p.append(struct.pack(HEAD, b"EOP", 0, 0, first[-1], 0, 0, 0))
    first, ibags, igens, imods = lists([renumber([z for _, z in sorted(used[i].items())], SAMPLE, numbers) for i in order])
    heads_i = [struct.pack(INST, instruments[i][0], f) for i, f in zip(order, first)]
    heads_i.append(struct.pack(INST, b"EOI", first[-1]))
    text = lambda t: t.encode() + b"\0"
    info = [(b"ifil", struct.pack("<HH", 3, 1)), (b"isng", text("EMU8000")), (b"INAM", text("MuseScore General, selection")),
            (b"ICOP", text("MIT licence: S. Christian Collins, Michael Cowgill, Frank Wen")), (b"ICMT", text(NOTICE))]
    tables = [(b"phdr", b"".join(heads_p)), (b"pbag", bags), (b"pmod", mods), (b"pgen", gens), (b"inst", b"".join(heads_i)),
              (b"ibag", ibags), (b"imod", imods), (b"igen", igens), (b"shdr", b"".join(heads))]
    out = b"sfbk" + b"".join(chunk(b"LIST", kind + b"".join(chunk(n, b) for n, b in rows)) for kind, rows in
                             [(b"INFO", info), (b"sdta", [(b"smpl", bytes(sound))]), (b"pdta", tables)])
    with open(target, "wb") as f:
        f.write(chunk(b"RIFF", out))
    seconds = sum(e / samples[n][5] for n, e in zip(numbers, ends))
    print(f"{len(kept)} presets, {len(order)} instruments, {len(numbers)} recordings, {seconds:.0f} s, {len(out) + 8} bytes")


main(*sys.argv[1:])
