# SPDX-License-Identifier: GPL-3.0-or-later OR CC-BY-SA-4.0
"""Where paint for our houses lies in the pictures of The Settlers II - 10th Anniversary.

Nothing of these pictures is here or in what is made here: a house only says "from this place of that picture", and
whoever looks at it has the game. All pictures are 512 pixels wide and high; places are counted from the left upper corner."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Area:
    picture: str
    left: float
    top: float
    right: float
    bottom: float
    # The grain runs across the picture, but up the wall (or the other way round)
    turned: bool = False
    # Pixels for each unit of the house
    fine: float = 56
    tint: tuple = (1, 1, 1)
    # Beside itself it goes on as it is, not mirrored: for tiles, whose upper rows lie on the lower ones
    plain: bool = False

    @property
    def wide(self):
        """In units, as it lies on the house."""
        return abs(self.bottom - self.top if self.turned else self.right - self.left) / self.fine

    @property
    def high(self):
        return abs(self.right - self.left if self.turned else self.bottom - self.top) / self.fine

    def at(self, x, y):
        """The pixel for a place in it: 0 to 1 to the right and up, as seen on the house."""
        if self.turned:
            return self.left + y * (self.right - self.left), self.top + x * (self.bottom - self.top)
        return self.left + x * (self.right - self.left), self.bottom + y * (self.top - self.bottom)

    def of(self, **new):
        from dataclasses import replace
        return replace(self, **new)

    def dyed(self, r, g, b):
        return self.of(tint=(self.tint[0] * r, self.tint[1] * g, self.tint[2] * b))


def area(picture, left, top, right, bottom, **more):
    """A little less than told, or the neighbours would shine through from afar."""
    return Area(picture, left + 1, top + 1, right - 1, bottom - 1, **more)


FISHER, LOCKSMITH, CUTTER = "pb_c_fisherhut01", "pb_r_locksmith01", "pb_r_woodcutterhut01"
DONKEYS, MINE, TOWER = "pb_r_donkeybreeding01", "pb_n_stonemine01", "pb_n_spytower01"
GUARDS, MILL, YARD, SMITHY = "pb_r_guardhouse01", "pb_r_mill01", "pb_r_shipyard01", "pb_n_smithy01"
FARM, STORE, BUTCHER, QUARRY = "pb_c_farm01", "pb_n_warehouse01", "pb_r_slaughterhouse01", "pb_n_stonemason01"

# Roofs. The ragged edge below the straw belongs to it, see `FRINGE`
STRAW = area(FISHER, 256, 2, 512, 122)
FRINGE = area(FISHER, 256, 104, 512, 146)
SHAKES = area(CUTTER, 266, 66, 502, 258)
RAGGED = area(CUTTER, 280, 228, 488, 296)

# Wood: `UP` with the grain up the wall, `ALONG` with the grain along it
ALONG = area(CUTTER, 0, 0, 256, 128)
UP = area(CUTTER, 0, 0, 256, 128, turned=True)
DARK_ALONG = area(FISHER, 0, 0, 256, 128)
DARK_UP = area(FISHER, 0, 0, 256, 128, turned=True)
STAVES = area(FISHER, 256, 161, 414, 254)
BOARDS = area(TOWER, 2, 260, 254, 508)
BRIGHT = area(MILL, 2, 160, 176, 332)
BEAM = area(CUTTER, 0, 192, 256, 224, tint=(.8, .74, .66))
DARK_BEAM = area(CUTTER, 0, 262, 128, 300)
GREY_BEAM = area(YARD, 128, 176, 390, 214)
PLANK_ENDS = area(CUTTER, 132, 260, 252, 380)
LOG_END = area(FISHER, 418, 162, 477, 221)
BARK = area(TOWER, 304, 292, 510, 508)
RED_WOOD = area(SMITHY, 370, 50, 498, 122)

# Short planks beside and above each other, as bricks
PLANK_WALL = ALONG.of(tint=(.82, .6, .5))

# Stone
STONES = area(LOCKSMITH, 0, 130, 128, 382)
BOULDERS = area(GUARDS, 2, 172, 174, 340)
PALE = area(DONKEYS, 338, 118, 508, 284)
FLAGS = area(FARM, 354, 338, 510, 508)
ROCK = area(MINE, 4, 260, 252, 420)
MOSSY = area(MINE, 386, 2, 510, 190)
LIME = area(MILL, 4, 342, 128, 470, tint=(.84, .8, .74))

# Doors, windows and what is behind them
DOOR = area(YARD, 2, 144, 88, 300)
ROUND_DOOR = area(DONKEYS, 10, 40, 102, 200)
GATE = area(BUTCHER, 136, 272, 240, 336)
WINDOW = area(CUTTER, 386, 386, 510, 510)
GRATE = area(LOCKSMITH, 424, 326, 500, 380)
SHUTTER = area(LOCKSMITH, 418, 258, 510, 318)
HOLLOW = area(LOCKSMITH, 130, 290, 160, 380)
GLIMMER = area(LOCKSMITH, 130, 290, 254, 380)
FIRE = area(LOCKSMITH, 258, 2, 318, 220)

# Things
IRON = area(GUARDS, 456, 206, 510, 252)
ROPE = area(TOWER, 362, 260, 494, 282, tint=(1, .95, .8))
SHEAF = area(FARM, 258, 322, 350, 414)
GRAIN = area(FARM, 258, 418, 350, 476)
IVY = area(MINE, 312, 378, 504, 508)
WATER = area(DONKEYS, 180, 2, 320, 20)
SAIL = (MILL, [(418, 116), (331, 274), (497, 274)])
HIDE = area(SMITHY, 312, 146, 482, 200)
FISH = area(FISHER, 418, 226, 511, 254)
SACK = area(STORE, 100, 114, 130, 164)
MEAT = area(BUTCHER, 274, 306, 306, 366)

# The Romans' trades that build with stone
SMELTER, DEPOT, BREWERY, MINT = "pb_r_smelter01", "pb_r_warehouse01", "pb_r_brewery01", "pb_r_mint01"
PIGS, GOLD, ORE, FORT, REEDS = "pb_r_piggerey01", "pb_r_goldmine01", "pb_r_ironmine01", "pb_r_fortress01", "pb_r_farm01"
TILES = Area(BUTCHER, 312, 335, 504, 501, plain=True)
RED_TILES = Area(BREWERY, 320, 44, 511, 210, plain=True)
BLACK_TILES = Area(FORT, 176, 212, 308, 335, plain=True)
# The row on the ridge, ragged above and below
RIDGE = Area(BREWERY, 321, 1, 510, 28)
PLASTER = area(MILL, 4, 342, 128, 470, tint=(.93, .9, .85))
CLAY_WALL = area(PIGS, 2, 158, 126, 382)
# A red band with its stripe above and its foot of stone below; all of its height belongs together
BAND = area(MILL, 136, 382, 265, 469, fine=68)
COBBLES = area(BREWERY, 0, 128, 128, 256)
BRICKS = area(PIGS, 0, 384, 128, 512)
BLOCKS = area(FORT, 2, 226, 172, 288)
WALLING, GREY_WALL = area(FORT, 2, 292, 172, 508), area(FORT, 322, 304, 450, 410)
MARBLE = area(GOLD, 387, 258, 511, 511)
WAVES = area(ORE, 387, 209, 511, 255)
FLUTES = area(GOLD, 388, 2, 511, 204)
PILASTER = area(PIGS, 164, 132, 190, 314)
GROOVES = area(PIGS, 190, 166, 246, 312)
SCROLL = area(SMELTER, 251, 288, 309, 308)
SLAB = area(SMELTER, 2, 304, 130, 338)
ARCADE = area(DEPOT, 1, 172, 133, 332)
LATTICE = area(SMELTER, 475, 8, 505, 61)
WOOD_WINDOW = area(MINT, 288, 190, 361, 278)
PLANK_DOOR = area(BREWERY, 321, 226, 415, 351)
PLANK_GATE = area(BREWERY, 193, 258, 319, 415)
TIMBER = area(MILL, 276, 332, 309, 510, turned=True)
REED = area(REEDS, 290, 354, 510, 508)
BALE = area(DONKEYS, 352, 14, 448, 110)
BALE_END = area(DONKEYS, 450, 18, 510, 112)
LEAVES = area("pb_r_well01", 4, 342, 240, 508)
RUST = area(BREWERY, 194, 418, 318, 510)
SOOT = area("pb_r_stonemason01", 2, 194, 254, 254)
# Reliefs for gables: the corners of each, left and right below, right, top, left
VASES = (MILL, [(169, 119), (378, 119), (378, 112), (272, 36), (169, 112)])
SHIELD = (SMELTER, [(282, 135), (503, 135), (503, 103), (392, 4), (282, 103)])
LIONS = (DEPOT, [(250, 60), (472, 60), (472, 42), (360, 8), (250, 42)])
ARCH_DOOR = (MILL, 185, 153, 285, 325, 37)

# What is white, golden and blue of theirs, and their camps' boards with a red foot
HARBOUR, HEADQUARTERS, CAMP, COAL_PIT = "pb_r_harbor01", "pb_r_castle01", "pb_r_barracks01", "pb_r_coalmine01"
BLUE_BAND = area(HARBOUR, 136, 382, 265, 466, fine=68)
BLUE_PANES, ROUND_PANE = area(HARBOUR, 214, 222, 286, 298), area(HARBOUR, 298, 212, 368, 284)
WHITE_MARBLE, GREY_MARBLE = area(HEADQUARTERS, 2, 202, 128, 328), area(HEADQUARTERS, 2, 2, 134, 126)
NICHE, GREAT_GATE, GILDED = area(HEADQUARTERS, 134, 190, 208, 318), area(HEADQUARTERS, 3, 334, 139, 470), area(HEADQUARTERS, 348, 200, 424, 284)
EAGLE = area(CAMP, 262, 126, 380, 254)
CAMP_BOARDS, CAMP_WOOD = area(CAMP, 2, 258, 272, 512, fine=68), area(CAMP, 2, 2, 254, 252)
CRACKED, GREY_ROCK, GREEN_ROCK = area(ORE, 4, 260, 252, 508), area(COAL_PIT, 328, 196, 382, 380), area(COAL_PIT, 386, 260, 510, 508)
RIDER = (HEADQUARTERS, [(152, 180), (304, 180), (226, 16)])

# The Africans' houses. Of skins, masks and skulls there is one half: the other one is the same, mirrored
WARDEN, MILLER, SAWMILL, HERD, MINTER, SWINE, COALS, MASH = ("pb_n_forester01", "pb_n_mill01", "pb_n_sawmill01", "pb_n_donkeybreeding01",
                                                             "pb_n_mint01", "pb_n_piggery01", "pb_n_coalmine01", "pb_n_brewery01")
MUD = area(SAWMILL, 0, 386, 128, 512)
# All of its height belongs together, as with the Romans' band: drops and a zigzag line, a green foot, a foot of boards, one of stone
DROPS = area(SAWMILL, 256, 384, 384, 512, fine=68)
GREEN_FOOT = area(WARDEN, 384, 384, 512, 512, fine=68)
BOARD_FOOT = area(SAWMILL, 128, 384, 256, 512, fine=68)
STONE_FOOT = area(QUARRY, 384, 380, 512, 512, fine=68)
ZIGZAG = area(SAWMILL, 256, 478, 384, 508)
MUD_BRICKS = area(HERD, 0, 224, 206, 354)
STRAW_WALL = area(MILLER, 192, 277, 358, 350)
PALISADE = area(HERD, 0, 0, 146, 119)
WICKER = area(HERD, 148, 0, 207, 118)
OLD_BEAM = area(SAWMILL, 0, 353, 376, 378)
OLD_BOARDS = area(HERD, 388, 0, 512, 112)
RINGS = area(SAWMILL, 152, 313, 191, 350)
WEAVE = area(SAWMILL, 386, 350, 511, 511)
CLOTHS = (area(HERD, 209, 263, 279, 355), area(HERD, 280, 263, 351, 355), area(HERD, 352, 263, 424, 355))
MEAL = area(MASH, 332, 30, 398, 58)
CARBON = area(COALS, 392, 0, 502, 186)
EMBERS = area(SMITHY, 180, 104, 224, 166)
BONE = area(WARDEN, 120, 130, 138, 168)
LAKE = area(HERD, 426, 268, 510, 352)
# Skirts of straw, the uppermost first: left and right at its lower edge, left and right above, both heights
SKIRTS = ((WARDEN, 426, 508, 452, 478, 141, 38), (WARDEN, 408, 507, 420, 482, 256, 146), (WARDEN, 387, 510, 415, 485, 377, 262))
# Doors with a round head: left, top, right, bottom, and how high the round part is
BONE_DOOR = (QUARRY, 162, 68, 255, 226, 48)
SKULL_DOOR = (WARDEN, 72, 180, 230, 342, 80)
ROUND_SHUTTER = (WARDEN, [(323, 339), (381, 316), (403, 260), (380, 201), (323, 179), (266, 201), (242, 260), (268, 316)])
HALF_MASK = (WARDEN, [(63, 169), (41, 175), (18, 190), (6, 212), (6, 228), (11, 247), (22, 270), (36, 287), (48, 299), (63, 305)])
HALF_SKULL = area(QUARRY, 65, 121, 114, 219)
ZEBRA = area(QUARRY, 9, 102, 64, 298)
TIGER = area(QUARRY, 262, 378, 338, 510)
LEOPARD = area(MINTER, 0, 254, 50, 396)
HALF_HIDE = area(MILLER, 367, 113, 510, 348)
SEWN = area(SWINE, 161, 116, 334, 351)
SEAM = area(SMITHY, 289, 135, 501, 209)
# An oval shield with crossed bones: its middle, half of its width and height
BONE_SHIELD = (SMITHY, 318, 440, 46, 60)

# The Chinese's houses. A roof has two areas: its lowest rows with the round ends, and rows that go on above them
BREWER, PEASANT, PALACE, PORCELAIN, TRAPPER, WHARF, LOCKS, AXEMAN, COLLIER, BAKER, GARRISON, LIGHTS = (
    "pb_c_brewery01", "pb_c_farm01", "pb_c_castle01", "pb_c_warehouse01", "pb_c_hunterhut01", "pb_c_shipyard01", "pb_c_locksmith01", "pb_c_woodcutter01",
    "pb_c_coalmine01", "pb_c_bakery01", "pb_c_barracks01", "pb_c_harbor01")


def tiled(picture, y=0):
    return area(picture, 256, y + 62, 512, y + 126, plain=True), area(picture, 256, y + 30, 512, y + 94, plain=True)


ROOF_RED, ROOF_BLACK, ROOF_CRIMSON, ROOF_GREEN, ROOF_BROWN, ROOF_PLUM = (
    tiled(BREWER), tiled(GARRISON), tiled(PALACE), tiled(PALACE, 128), tiled(TRAPPER, 128), tiled(AXEMAN))
ROOF_STRAW = area(PEASANT, 256, 194, 512, 316, fine=44), area(PEASANT, 256, 194, 512, 290, fine=44)
# Round tiles for ridges, and half of their end
CREST, CREST_END = area(BREWER, 256, 128, 480, 192), (BREWER, 512, 160, 25, 32)
GILT, STRAW_CREST = area(PALACE, 256, 256, 512, 320), area(PEASANT, 256, 200, 512, 264)
DARK_WOOD, LACQUER, RED_BEAM, GREY_WOOD = area(BREWER, 0, 0, 256, 64), area(GARRISON, 0, 0, 256, 128), area(TRAPPER, 0, 96, 160, 192), area(AXEMAN, 0, 0, 256, 128)
FAIR_BOARDS, UPRIGHT, BANDED = area(BREWER, 14, 416, 256, 512), area(AXEMAN, 226, 418, 382, 512), area(BREWER, 156, 130, 254, 268)
CREAM, WARM_CREAM, PALE_BLOCKS = area(PALACE, 0, 290, 128, 512), area(TRAPPER, 0, 290, 128, 512), area(BAKER, 0, 224, 128, 352)
RUBBLE, RUBBLE_FOOT = area(BREWER, 353, 338, 511, 511), area(LOCKS, 130, 322, 256, 416, fine=88)
FRIEZE, FRIEZE_LINE = area(BREWER, 0, 64, 128, 128), area(TRAPPER, 256, 393, 512, 427)
FRET, RED_FRET = area(BREWER, 257, 194, 415, 287), area(TRAPPER, 0, 0, 160, 95)
BARS, GEMS, GREEN_GEMS = area(PEASANT, 0, 194, 256, 318), area(PALACE, 161, 161, 255, 190), area(TRAPPER, 161, 161, 255, 190)
PAPER, PAPER_TALL, PAPER_WIDE = area(BREWER, 257, 289, 349, 466), area(PALACE, 161, 2, 255, 154), area(PEASANT, 0, 322, 125, 486)
IRON_GATE, DRAGON_GATE, CARVED, PLAIN_DOOR, LATTICE_DOOR = (area(BREWER, 416, 194, 511, 335), area(PALACE, 385, 322, 511, 447), area(PALACE, 130, 290, 255, 510),
                                                            area(TRAPPER, 130, 290, 221, 446), area(COLLIER, 260, 348, 382, 511))
DRAGONS, HALL_SIGN, REPAIR_SIGN, COAL_SIGN = area(PALACE, 258, 386, 383, 503), area(PALACE, 162, 194, 254, 254), area(WHARF, 150, 442, 251, 497), area(COLLIER, 326, 238, 382, 343)
RED_POST, POST_FOOT = area(BAKER, 217, 134, 247, 310), area(BAKER, 210, 314, 254, 350)
GLOOM, ROUND_WOOD, GREEN_WOOD = area(BREWER, 130, 66, 254, 126), area(BREWER, 353, 291, 413, 334), area(AXEMAN, 322, 258, 383, 319)
BAMBOO, BAMBOO_WALL = area(AXEMAN, 385, 298, 511, 511), area(PEASANT, 257, 322, 351, 415)
LANTERN, DRAGON_CLOTH, GOLD_FRINGE = area(LIGHTS, 184, 227, 254, 286), area(GARRISON, 1, 194, 158, 255), area(GARRISON, 129, 130, 145, 191)
BLUE_VASE, RED_VASE = area(PORCELAIN, 383, 278, 445, 345), area(PORCELAIN, 450, 274, 511, 345)
LUMPS, BLAZE, COPPER = area(COLLIER, 388, 2, 510, 188), area(BREWER, 130, 354, 254, 414), area(LOCKS, 180, 130, 254, 316)
RIVETED = area(LOCKS, 66, 130, 166, 316)
# Half of a hide: its back is the upper edge
BROWN_HIDE, GREY_HIDE = area(TRAPPER, 314, 259, 511, 319), area(TRAPPER, 314, 323, 511, 385)
