# Trees, stones, animals and ground for the view in 3D

Programs that make what grows and lies on the land when a match is seen in 3D (`crates/wusel-view-3d`, there `wild.rs`):
trees, bushes, stones, grass, mushrooms, flowers, a charburner's pile, a snowman, and the animals that no other set of models has.
Nothing in them comes from a game: what kind of tree stands somewhere, the match says; how it looks was made up here,
large leaves in strong colours as in a picture book.

Licence: GPL-3.0-or-later or CC-BY-SA-4.0, as you like. The ground and the relief of the bark are pictures from Poly
Haven and ambientCG (CC0), which `fetch.py` gets; they are not in this repository, `LICENCES.md` names them.

| File | What |
|---|---|
| `fetch.py` | Gets the free pictures and puts each into two: colour with height, and slope with roughness and openness |
| `trees.py` | Grows the trees: a skeleton of branches, on it cards with whole twigs, painted leaf by leaf; also dead ones and cactuses |
| `rocks.py` | Makes stones and boulders: blocks that lean on each other, with cracks and rubble; heaps of granite that get smaller; a cave |
| `plants.py` | Makes grass, reeds, wheat, stubble, mushrooms, flowers, water lilies, fallen branches, vines |
| `beasts.py` | Makes a fox, a sheep, a polar bear and a duck, with bones and what they do: stand, walk, die |
| `beasts_fourth.py` | The animals of Settlers IV: a boar, a wolf, a jaguar, a bull, a chicken, a bug, a butterfly, a bird, a gull, fish, a dolphin, a shark, a sea monster |
| `craft.py` | What the next one builds with: beams, wheels, blocks of stone, cloth; it paints their grain and counts how much light comes between them |
| `machines.py` | Makes the war machines, carts and the flying machine of Settlers IV, with wheels that roll and arms that throw |
| `wares.py` | Goods of Settlers III and IV, and the weapons of its soldiers |
| `carve.py` | What `craft.py` has, and for the next two: rows of stones, columns, leaves, a face carved into stone |
| `sights.py` | What stands about on the maps of Settlers IV: wells, ruins, columns, signs, wrecks, the things of the Dark Tribe |
| `monuments.py` | The monuments people can build in Settlers IV, twelve of each people |
| `pile.py` | Makes a charburner's pile, from the first logs to the ashes: its variants are stages |
| `odds.py` | Makes what lies about on the campaign's maps: a snowman, the ribs of a large animal, a whale's skeleton, scrolls, a doll beside broken spears, a cross on a grave; and the board beside a door behind which no work is done |
| `glb.py` | Reads pictures and writes glTF files for all of these |
| `pack.py` | Makes all of it small and puts it into the archive that players load |
| `LICENCES.md` | Goes into this archive: what is in it, whose it is and what may be done with it |

Needs Blender 4.5, Python 3.11 with Pillow, and ImageMagick:

    python3 -I fetch.py FOLDER
    for f in trees rocks plants beasts beasts_fourth machines wares sights monuments pile odds; do blender -b --factory-startup --python $f.py -- FOLDER; done
    (cd ../folk; blender -b --factory-startup --python build.py -- FOLDER)
    python3 -I pack.py FOLDER OUT

The houses that go into the same archive are in `../folk`.

`WUSEL_DATA_3D=OUT` tries it without the archive (FOLDER works as well). Names behind FOLDER make only these things anew:
`blender … --python trees.py -- FOLDER birch willow`.

A person beside them is 2.5 high. Each file has some variants of one thing, and each of them for three
distances: `0.near`, `0.mid`, `0.far`, `1.near`, … What lies in a pile otherwise than somebody carries it has a second
model, `<name>-piled`. Animals are one mesh, with movements of the names `stand`, `walk`
and `die`.

The archive is `wusel-models-<version>.zip`, 61 MB, and no part of the program: it lies at a release of its own,
`models-<version>`, and its entry `s2/own-models/wild` stands in `crates/wusel-library/library/entries.toml` with size and
SHA-256. A changed archive gets a new version, a new release and a new entry under the same id. It keeps everything
the versions before it had, under the same names: the program throws those away once the new one is there.
