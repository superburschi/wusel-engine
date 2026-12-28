# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""The castle with which every player of the first of these games began, built anew for the looks of the three that followed:
`first2.py`, `first3.py`, `first4.py`. Here is what they share: its plan, made up from a description in words.

The description: a round hillock of rock and grass. On it, close together and all of pale grey stone, a high narrow house whose
red roof falls to the left and whose gable looks to the front right, with a row of windows in it. Round it three round towers of
different kinds, each standing on a thicker drum that ends in a gallery, each under a pointed red roof: at the left the
strongest, with a small turret that hangs at its side under a roof of its own; behind the house the slenderest and highest; at the
right a stout one, lower, with the widest roof and a small oriel. In front a gatehouse: two short round towers with merlons and
little red caps, a low red roof between them, a dark gate, and a bridge of planks that comes down to the front right.

Lengths are pixels of a small picture, x to the right back, y to the left back, z up; the middle of the hillock is the origin."""
GROUND = 9                                        # how high the hillock is
HILL = (43, 0), (41, 4), (35, GROUND)             # radius and height
ROCKS = 39                                        # how far from the middle they lie
# smaller ones close to the walls, where there would be only lawn: direction in degrees, distance, size
INNER = [(166, 29, .7), (178, 28, .85), (190, 25, .75), (201, 29, 1), (211, 24, .7), (219, 31, .9), (229, 25, .75), (237, 33, .8), (296, 33, .7), (307, 31, .9), (320, 32, .8),
         (184, 34, .8), (209, 35, .7), (226, 35, .65)]
HALL = -12, -9, 16, 26, 50, 18                    # x0, y0, x1, y1, height of the walls, of the roof
GATE = -10, -30, 5, -8, 27, 10
BRIDGE = -7, 2, [(-29.5, GROUND + 1), (-37, GROUND + .6), (-53, 1.2)]   # x0, x1, (y, height)…
# name: x, y, [(radius, up to)…] from below, (radius, height) of the roof
TOWERS = dict(
    strong=(-13, 27, [(9, 64), (6.4, 94)], (9.2, 25)),
    slender=(14, 28, [(8, 60), (4.8, 104)], (7.6, 25)),
    stout=(21, -5, [(9.5, 58), (7.4, 77)], (10.6, 26)),
    gate_left=(-13, -27, [(6.2, 32)], (4.6, 12)),
    gate_right=(8.5, -29.5, [(6.2, 32)], (4.6, 12)))
# what hangs at a tower: x, y, radius, from, to, (radius, height) of the roof
TURRETS = dict(turret=(-20, 33.5, 4.2, 52, 78, (6.2, 17)), oriel=(28, -11.5, 3, 38, 50, (4.2, 9)))
# narrow windows of the towers: which one, direction in degrees, from which height
SLITS = [("strong", 205, 22), ("strong", 232, 42), ("strong", 215, 76), ("slender", 235, 74), ("slender", 212, 90),
         ("stout", 236, 24), ("stout", 262, 42), ("stout", 226, 66), ("gate_left", 232, 14), ("gate_right", 250, 14)]
FRONT = (.2, .48, .76), 37                        # windows in the gable: how far along, how high
SIDE = (.14, .42, .7), (22, 37)                   # and below the eaves

# On the map: which point of the ground lies on the node, the threshold, free ground for goods.
NODE, DOOR, GOODS = (-5.9, -17.7, 0), (-2.5, -30.5, GROUND + 1), (-38, -36, 0)


def radius(tower, z):
    """Of a tower at one height."""
    return next(r for r, top in TOWERS[tower][2] if z < top)


def tips():
    """Where the roofs end: there fly the flags of the player."""
    ends = [(x, y, GROUND + s[-1][1] + 2 + r[1]) for x, y, s, r in TOWERS.values()]
    return ends + [(x, y, GROUND + top + r[1]) for x, y, _, _, top, r in TURRETS.values()]
