// SPDX-License-Identifier: GPL-3.0-or-later

//! People: who looks like what, which colours their clothes may have, how they move while they
//! do what, and what they hold. The game tells that in lists next to the models.

use roxmltree::Node;
use wusel_model::{Affine, Alpha, Bone, Clip, Map, Material, Model, Suit};

use crate::lists::{all, file, name, parse, text};
use crate::{Data, Error, Result};

/// A people. The numbers are those of the game's files, where they are added up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tribe {
    Roman = 1,
    African = 2,
    Chinese = 4,
}

impl Tribe {
    pub const ALL: [Tribe; 3] = [Tribe::Roman, Tribe::African, Tribe::Chinese];

    pub fn name(self) -> &'static str {
        match self {
            Tribe::Roman => "Roman",
            Tribe::African => "African",
            Tribe::Chinese => "Chinese",
        }
    }

    /// Its letter in the names of houses and ships.
    pub fn letter(self) -> char {
        match self {
            Tribe::Roman => 'r',
            Tribe::African => 'n',
            Tribe::Chinese => 'c',
        }
    }
}

/// How somebody of a people looks who has this job.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub tribe: Tribe,
    /// `Carrier`, `Pig Farmer`, `Soldier4` …
    pub name: String,
    /// Files, from fine to coarse
    pub meshes: Vec<String>,
    /// The picture that says what is where: see [`Material::dyed`]
    pub kinds: String,
    /// Which stuff each kind may be of
    pub colours: String,
}

/// A movement for something that somebody does.
#[derive(Clone, Debug, PartialEq)]
struct Move {
    name: String,
    /// Sum of [`Tribe`]s, 0 for all
    tribes: u8,
    file: String,
    /// When what is to be heard
    sounds: Vec<(f32, String)>,
    /// When what flies up at the feet
    dust: Vec<(f32, String)>,
}

/// All of it.
pub struct People {
    /// They are drawn that much larger than their files
    pub scale: f32,
    pub jobs: Vec<Job>,
    moves: Vec<Move>,
    /// Kinds of stuff, and the rows of colours one may choose from; from dark to bright
    stuffs: Vec<(String, Vec<[[u8; 4]; 16]>)>,
    /// For each [`Job::colours`] the stuff of each kind
    dyes: Vec<(String, [Option<usize>; 16])>,
    /// Wares and tools: names and files
    items: Vec<(String, String)>,
    /// What somebody does who has to wait for something: files, and how likely each one is
    pub idles: Vec<(String, f32)>,
}

/// What people do; in the game's files the beginning of a movement's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Doing {
    Stand,
    Walk,
    Pickup,
    PutDown,
    /// Up to three kinds of it, mostly only the first
    Work(u8),
    SwimIdle,
    Swim,
    /// Is hit by a sword
    Hit,
}

impl Doing {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Doing::Stand => "Stand",
            Doing::Walk => "Walk",
            Doing::Pickup => "Pickup",
            Doing::PutDown => "PutDown",
            Doing::Work(0) => "WorkLoop0",
            Doing::Work(1) => "WorkLoop1",
            Doing::Work(_) => "WorkLoop2",
            Doing::SwimIdle => "SwimIdle",
            Doing::Swim => "SwimFwd",
            Doing::Hit => "Hit",
        }
    }

    /// Is it done over and over? What is worked is not: it begins somewhere and ends elsewhere.
    pub fn round(self) -> bool {
        matches!(self, Doing::Stand | Doing::Walk | Doing::SwimIdle | Doing::Swim)
    }
}

/// The game's clock for all that moves is faster than that of its files.
pub const FASTER: f32 = 1.8;
/// The bone in the right hand that wares and tools hang on.
pub const HAND: &str = "SLOT_HandR";
/// And the one on a donkey's back.
pub const BACK: &str = "SLOT_Goods";
/// All people have the bones of this file.
const BONES: &str = "character/models/settler_model.gr2";

impl People {
    pub fn read(data: &Data) -> Result<People> {
        let config = text(data, "character/settler_config.xml")?;
        let config = parse(&config)?;
        let scale = all(config.root(), "Characters").find_map(|c| c.attribute("scale")?.trim().parse().ok());
        let job = |node: Node| -> Option<Job> {
            let name = name(node);
            let (tribe, job) = name.split_once('_')?;
            Some(Job {
                tribe: Tribe::ALL.into_iter().find(|t| t.name() == tribe)?,
                name: job.to_owned(),
                meshes: ["mesh", "mesh1", "mesh2", "mesh3"].iter().filter_map(|m| file(node, m)).collect(),
                kinds: file(node, "color")?,
                colours: node.attribute("slotMap").unwrap_or("default").to_owned(),
            })
        };
        let jobs = all(config.root(), "Character").filter_map(job).filter(|j| !j.meshes.is_empty()).collect();
        let moves = text(data, "character/settler_animations.xml")?;
        let moves = parse(&moves)?;
        let event = |node: Node| Some((node.attribute("start")?.trim().parse().ok()?, name(node)));
        let one = |node: Node| {
            Some(Move {
                name: name(node),
                tribes: node.attribute("tribes").and_then(|t| t.trim().parse().ok()).unwrap_or(0),
                file: file(node, "filename")?,
                sounds: all(node, "Sound").filter_map(event).collect(),
                dust: all(node, "Particle").filter_map(event).collect(),
            })
        };
        let idle = |node: Node| Some((file(node, "src")?, node.attribute("probability")?.trim().parse().ok()?));
        let idles = all(moves.root(), "RandomAnimations").flat_map(|r| all(r, "Animation")).filter_map(idle).collect();
        let moves = all(moves.root(), "Animation").filter_map(one).collect();
        let items = text(data, "settings/items.xml")?;
        let items = parse(&items)?;
        let items = all(items.root(), "ItemDefinitions").flat_map(|d| all(d, "Item")).filter_map(|i| Some((name(i), file(i, "mesh")?)));
        let (stuffs, dyes) = colours(data)?;
        Ok(People { scale: scale.unwrap_or(1.0), jobs, moves, stuffs, dyes, items: items.collect(), idles })
    }

    pub fn job(&self, tribe: Tribe, name: &str) -> Option<&Job> {
        self.jobs.iter().find(|j| j.tribe == tribe && j.name.eq_ignore_ascii_case(name))
    }

    /// The file with the movement: what is special for the job counts first, then what is so for the
    /// ware or tool in the hand.
    pub fn moves(&self, doing: Doing, job: &Job, holds: Option<&str>) -> Option<&str> {
        self.movement(doing, job, holds).map(|m| &m.file[..])
    }

    /// When which sound begins, in the movement's own seconds.
    pub fn sounds(&self, doing: Doing, job: &Job, holds: Option<&str>) -> &[(f32, String)] {
        self.movement(doing, job, holds).map_or(&[], |m| &m.sounds)
    }

    /// When which effect ([`Data::effect`]) begins at the feet, where it stays; one cloud each time.
    pub fn dust(&self, doing: Doing, job: &Job, holds: Option<&str>) -> &[(f32, String)] {
        self.movement(doing, job, holds).map_or(&[], |m| &m.dust)
    }

    /// What somebody does who has to wait, `which` from 0 to 1: the likely ones for more of that.
    pub fn idle(&self, which: f32) -> Option<&str> {
        let all: f32 = self.idles.iter().map(|i| i.1).sum();
        let mut left = which * all;
        let found = self.idles.iter().find(|(_, likely)| {
            left -= likely;
            left < 0.0
        });
        found.or(self.idles.last()).map(|i| &i.0[..])
    }

    fn movement(&self, doing: Doing, job: &Job, holds: Option<&str>) -> Option<&Move> {
        let find = |end: &str| {
            let fits = |m: &&Move| m.tribes == 0 || m.tribes & job.tribe as u8 != 0;
            let name = format!("{}{end}", doing.name());
            self.moves.iter().filter(fits).find(|m| m.name.eq_ignore_ascii_case(&name))
        };
        find(&job.name).or_else(|| find(holds?)).or_else(|| find(""))
    }

    /// The clothes of somebody. For every kind of stuff there are some colours: `choose` gets how
    /// many and tells which one.
    pub fn suit(&self, colours: &str, mut choose: impl FnMut(usize) -> usize) -> Suit {
        let (_, kinds) = self.dyes.iter().find(|d| d.0 == colours).or(self.dyes.first()).expect("one was read");
        Suit(kinds.map(|stuff| {
            let rows = stuff.map_or(&[][..], |s| &self.stuffs[s].1);
            rows.get(if rows.len() > 1 { choose(rows.len()) } else { 0 }).copied().unwrap_or([[0, 0, 0, 255]; 16])
        }))
    }

    /// Wares and tools by name, with their files.
    pub fn items(&self) -> &[(String, String)] {
        &self.items
    }

    pub fn item(&self, name: &str) -> Option<&str> {
        self.items.iter().find(|i| i.0.eq_ignore_ascii_case(name)).map(|i| &i.1[..])
    }
}

type Stuffs = Vec<(String, Vec<[[u8; 4]; 16]>)>;
type Dyes = Vec<(String, [Option<usize>; 16])>;

fn colours(data: &Data) -> Result<(Stuffs, Dyes)> {
    let slots = text(data, "character/color_slots.xml")?;
    let slots = parse(&slots)?;
    let mut stuffs = Stuffs::new();
    for node in all(slots.root(), "ColorRamp") {
        let Some(name) = node.attribute("slot") else { continue };
        let rows = if let Some(picture) = file(node, "texture") {
            let picture = data.picture(&picture)?;
            let (width, height, rgba) = (picture.width, picture.height, &picture.rgba);
            if width == 0 {
                return Err(Error::Damaged("no colours"));
            }
            let many = node.attribute("rows").and_then(|r| r.trim().parse().ok()).unwrap_or(height).min(height);
            // (the files have the bright end first)
            let row = |y: u32| {
                std::array::from_fn(|shade| {
                    let x = (15 - shade as u32) * width / 16;
                    let at = (y * width + x) as usize * 4;
                    [rgba[at], rgba[at + 1], rgba[at + 2], 255]
                })
            };
            (0..many).map(row).collect()
        } else {
            let solid = node.attribute("solid").unwrap_or_default().split_whitespace();
            let mut solid = solid.map(|n| (n.parse::<f32>().unwrap_or(0.0) * 255.0).round() as u8);
            let mut next = || solid.next().unwrap_or(0);
            vec![[[next(), next(), next(), 255]; 16]]
        };
        stuffs.push((name.to_owned(), rows));
    }
    let dyes = all(slots.root(), "ColorMap").map(|map| {
        let mut kinds = [None; 16];
        for node in all(map, "Material") {
            let index: Option<usize> = node.attribute("index").and_then(|i| i.trim().parse().ok());
            let stuff = node.attribute("slot").and_then(|slot| stuffs.iter().position(|s| s.0 == slot));
            if let Some(kind) = index.and_then(|i| kinds.get_mut(i.wrapping_sub(1))) {
                *kind = stuff;
            }
        }
        (name(map), kinds)
    });
    let dyes: Dyes = dyes.collect();
    if dyes.is_empty() { Err(Error::Damaged("no clothes")) } else { Ok((stuffs, dyes)) }
}

/// What somebody with this job has in the hand while there is no ware in it.
pub fn tool(job: &str) -> Option<&'static str> {
    Some(match job {
        "Woodcutter" => "Axe",
        "Stonecutter" | "Miner" => "Pickaxe",
        "Forester" | "Bulldozer" => "Shovel",
        "Fisher" => "Fishing Rod",
        "Hunter" | "Explorer" => "Spear",
        "Farmer" => "Scythe",
        "Baker" => "Rolling Pin",
        "Cabinetmaker" => "Saw",
        "Locksmith" => "Gripper",
        "Slaughter" => "Hatchet",
        "Smith" | "ShipBuilder" | "Scholar" | "Constructor" => "Hammer",
        "Coiner" | "Smelter" => "Pot",
        "Soldier" | "Soldier1" | "Soldier2" | "Soldier3" | "Soldier4" => "Sword",
        _ => return None,
    })
}

/// The bones of people, animals or ships as they are drawn: as large as there, and looking to the
/// south like all models. (In the files people and animals look to the north, ships to the west.)
#[derive(Clone, Debug)]
pub struct Skeleton {
    /// As in the file, only larger
    own: Vec<Bone>,
    pub bones: Vec<Bone>,
    scale: f32,
    turn: Affine,
}

/// Half a turn.
const ABOUT: Affine = Affine([[-1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0]]);
/// From the west to the south.
pub(crate) const LEFT: Affine = Affine([[0.0, 0.0, 1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]]);

impl Skeleton {
    pub fn read(data: &Data, file: &str, scale: f32) -> Result<Skeleton> {
        Skeleton::turned(data, file, scale, ABOUT)
    }

    /// That of a ship, which has its bow elsewhere.
    pub fn of_ship(data: &Data, file: &str, scale: f32) -> Result<Skeleton> {
        Skeleton::turned(data, file, scale, LEFT)
    }

    fn turned(data: &Data, file: &str, scale: f32, turn: Affine) -> Result<Skeleton> {
        let mut own = data.bones(file)?;
        for bone in &mut own {
            [bone.rest, bone.unbind] = [bone.rest, bone.unbind].map(|a| a.larger(scale));
        }
        let mut model = Model { bones: own.clone(), ..Model::default() };
        model.moved(&turn);
        Ok(Skeleton { own, bones: model.bones, scale, turn })
    }

    /// That of all people.
    pub fn of_people(data: &Data, people: &People) -> Result<Skeleton> {
        Skeleton::read(data, BONES, people.scale)
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name.eq_ignore_ascii_case(name))
    }

    /// A movement of it, with so many poses a second. With `round` it is done over and over.
    pub fn clip(&self, data: &Data, file: &str, rate: f32, round: bool) -> Result<Clip> {
        let mut clip = data.clip(file, &self.own, self.scale, rate, round)?;
        clip.moved(&self.turn);
        Ok(clip)
    }

    /// A model that hangs on it; with another picture than those the file names, if there is one.
    pub fn model(&self, data: &Data, file: &str, picture: Option<&str>) -> Result<Model> {
        let mut model = data.look_on(file, &self.own, picture)?;
        for vertex in model.meshes.iter_mut().flat_map(|m| &mut m.vertices) {
            vertex.place = vertex.place.map(|x| x * self.scale);
        }
        model.moved(&self.turn);
        Ok(model)
    }

    /// How somebody with this job looks, from fine to coarse. The colours are for a [`Suit`].
    pub fn person(&self, data: &Data, job: &Job) -> Result<Vec<Model>> {
        let kinds = data.picture(&job.kinds)?;
        let look = |file: &String| {
            let mut model = self.model(data, file, None)?;
            let map = Some(Map { picture: 0, second: false });
            model.pictures = vec![kinds.clone()];
            model.materials = vec![Material { name: job.colours.clone(), colour_map: map, dyed: true, alpha: Alpha::Solid, rough: 0.7, ..Material::default() }];
            model.meshes.iter_mut().flat_map(|m| &mut m.parts).for_each(|p| p.material = 0);
            model.join();
            Ok(model)
        };
        job.meshes.iter().map(look).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_special_counts_first() {
        let one = |name: &str, tribes, file: &str| Move { name: name.into(), tribes, file: file.into(), sounds: Vec::new(), dust: Vec::new() };
        let people = People {
            scale: 1.0,
            jobs: Vec::new(),
            moves: vec![one("Walk", 0, "a"), one("WalkWood", 0, "b"), one("WalkSmith", 5, "c"), one("WorkLoop0", 0, "d")],
            stuffs: Vec::new(),
            dyes: Vec::new(),
            items: Vec::new(),
            idles: vec![("yawns".into(), 0.1), ("looks".into(), 0.3)],
        };
        let job = |tribe, name: &str| Job { tribe, name: name.into(), meshes: Vec::new(), kinds: String::new(), colours: String::new() };
        let (carrier, smith, other) = (job(Tribe::Roman, "Carrier"), job(Tribe::Chinese, "Smith"), job(Tribe::African, "Smith"));
        assert_eq!(people.moves(Doing::Walk, &carrier, None), Some("a"));
        assert_eq!(people.moves(Doing::Walk, &carrier, Some("Wood")), Some("b"));
        assert_eq!(people.moves(Doing::Walk, &carrier, Some("Fish")), Some("a"));
        assert_eq!(people.moves(Doing::Walk, &smith, Some("Wood")), Some("c"));
        assert_eq!(people.moves(Doing::Walk, &other, Some("Wood")), Some("b"));
        assert_eq!(people.moves(Doing::Hit, &other, None), None);
        assert_eq!([0.0, 0.2, 0.3, 1.0].map(|w| people.idle(w)), ["yawns", "yawns", "looks", "looks"].map(Some));
    }
}
