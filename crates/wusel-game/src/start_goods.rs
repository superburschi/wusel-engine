// SPDX-License-Identifier: GPL-3.0-or-later

//! What everybody begins with: the script `StartResources` of the game says it, for three amounts
//! and for each tribe, a line for every heap of goods and for every kind of people. Here its
//! sums are read, and written into the copy that a match with other numbers runs.
//!
//! Two smaller amounts are the engine's own ([`Least`]).

use crate::game::Game;
use crate::ids::{building, good, settler};
use crate::military::bt;

/// The functions of the script: few, medium, many.
const AMOUNTS: [&str; 3] = ["CreateStartResourcesFew", "CreateStartResourcesMedium", "CreateStartResourcesMany"];
/// Pieces in a heap.
const HEAP: i32 = 8;

/// What a line gives: boards, or bowmen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Goods,
    Settlers,
}

impl Kind {
    fn line(self, name: &str, count: i32) -> String {
        match self {
            Kind::Goods => format!("Goods.AddPileEx(_X, _Y, Goods.{name}, {count})"),
            Kind::Settlers => format!("Settlers.AddSettlers(_X, _Y, _Player, Settlers.{name}, {count})"),
        }
    }
}

/// A place in the script: which amount (0 to 2), for which tribe.
type Part = (usize, u8);

struct Entry {
    line: usize,
    part: Part,
    kind: Kind,
    name: String,
    count: i32,
}

/// The script, line by line, with what they give.
pub struct Starts {
    lines: Vec<Vec<u8>>,
    entries: Vec<Entry>,
    /// Where the part for a tribe begins.
    begins: Vec<(Part, usize)>,
}

/// The number behind `==`, `>=`.
fn number(line: &str, sign: &str) -> Option<u8> {
    line.split_once(sign)?.1.split_whitespace().next()?.parse().ok()
}

/// `Goods.AddPileEx(_X, _Y, Goods.BOARD, 5)`: what, and how many.
fn gift(line: &str) -> Option<(Kind, &str, i32)> {
    let (kind, more) = [(Kind::Goods, "Goods.AddPileEx("), (Kind::Settlers, "Settlers.AddSettlers(")]
        .into_iter()
        .find_map(|(kind, call)| Some((kind, line.strip_prefix(call)?)))?;
    let mut args = more.split_once(')')?.0.rsplit(',').map(str::trim);
    let count = args.next()?.parse().ok()?;
    Some((kind, args.next()?.split_once('.')?.1, count))
}

impl Starts {
    pub fn read(script: &[u8]) -> Starts {
        let lines: Vec<Vec<u8>> = script.split(|b| *b == b'\n').map(<[u8]>::to_vec).collect();
        let (mut entries, mut begins) = (Vec::new(), Vec::new());
        let (mut amount, mut tribe) = (None, None);
        for (i, line) in lines.iter().enumerate() {
            let line = String::from_utf8_lossy(line);
            let line = line.trim();
            if let Some(name) = line.strip_prefix("function ") {
                (amount, tribe) = (AMOUNTS.iter().position(|f| name.trim_start().starts_with(&format!("{f}("))), None);
            } else if line.starts_with("if ") {
                // (what computer players get beside is nobody's number)
                tribe = number(line, "==").filter(|_| line.contains("PlayerRace"));
                begins.extend(amount.zip(tribe).map(|part| (part, i)));
            } else if line == "end" {
                tribe = None;
            } else if let (Some(part), Some((kind, name, count))) = (amount.zip(tribe), gift(line)) {
                entries.push(Entry { line: i, part, kind, name: name.to_owned(), count });
            }
        }
        Starts { lines, entries, begins }
    }

    fn of<'a>(&'a self, part: Part, kind: Kind, name: &'a str) -> impl Iterator<Item = &'a Entry> {
        self.entries.iter().filter(move |e| e.part == part && e.kind == kind && e.name == name)
    }

    /// The tribes there are for an amount.
    pub fn has(&self, part: Part) -> bool {
        self.begins.iter().any(|b| b.0 == part)
    }

    pub fn sum(&self, part: Part, kind: Kind, name: &str) -> i32 {
        self.of(part, kind, name).map(|e| e.count).sum()
    }

    /// So many of it from now on. Heaps stay as they are as far as that goes.
    pub fn set(&mut self, part: Part, kind: Kind, name: &str, sum: i32) {
        let at: Vec<usize> = self.of(part, kind, name).map(|e| e.line).collect();
        let mut heaps: Vec<i32> = self.of(part, kind, name).map(|e| e.count).collect();
        let more = sum.max(0) - heaps.iter().sum::<i32>();
        if more == 0 {
            return;
        }
        if kind == Kind::Settlers {
            heaps = vec![sum.max(0)];
        } else if more > 0 {
            let mut more = more;
            for h in &mut heaps {
                let n = more.min((HEAP - *h).max(0));
                *h += n;
                more -= n;
            }
            heaps.extend((0..more).step_by(HEAP as usize).map(|n| (more - n).min(HEAP)));
        } else {
            let mut less = -more;
            for h in heaps.iter_mut().rev() {
                let n = less.min(*h);
                *h -= n;
                less -= n;
            }
        }
        let text: Vec<String> = heaps.iter().filter(|n| **n > 0).map(|n| kind.line(name, *n)).collect();
        let first = at.first().copied().or_else(|| self.begins.iter().find(|b| b.0 == part).map(|b| b.1));
        let Some(first) = first else { return };
        for i in &at {
            self.lines[*i].clear();
        }
        self.lines[first].extend(format!("\n{}", text.join("\n")).bytes());
        *self = Starts::read(&self.script());
    }

    pub fn script(&self) -> Vec<u8> {
        self.lines.join(&b'\n')
    }
}

/// The two starts that are smaller than those of the game: hardly more than the first houses need.
/// Computer players do not know how to get by with that: they put their only boards into the wrong
/// houses. So they have few goods then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Least {
    /// A woodcutter, a sawmill and a stonecutter.
    Minimal,
    /// A forester and a small residence as well, and a small reserve.
    MinimalPlus,
}

const SWORDSMAN: u16 = 29;
const BOWMAN: u16 = 32;

impl Least {
    /// By the number of the amount ([`GameSetup::start_resources`](crate::script::GameSetup)).
    pub fn of(amount: u8) -> Option<Least> {
        match amount {
            4 => Some(Least::Minimal),
            5 => Some(Least::MinimalPlus),
            _ => None,
        }
    }

    /// The houses whose boards and stones are there.
    pub fn houses(self) -> &'static [u16] {
        const HOUSES: [u16; 5] =
            [building::WOODCUTTERHUT, building::SAWMILL, building::STONECUTTERHUT, building::FORESTERHUT, building::RESIDENCESMALL];
        match self {
            Least::Minimal => &HOUSES[..3],
            Least::MinimalPlus => &HOUSES,
        }
    }

    /// Tools for these houses and a toolsmith, and iron for those of two mines and a fisher, with
    /// some to choose.
    pub fn goods(self) -> &'static [(u8, u8)] {
        match self {
            Least::Minimal => {
                &[(good::AXE, 1), (good::SAW, 1), (good::PICKAXE, 1), (good::HAMMER, 1), (good::IRONBAR, 5), (good::COAL, 5)]
            }
            Least::MinimalPlus => &[
                (good::AXE, 1),
                (good::SAW, 1),
                (good::PICKAXE, 1),
                (good::HAMMER, 2),
                (good::SHOVEL, 1),
                (good::IRONBAR, 10),
                (good::COAL, 10),
            ],
        }
    }

    pub fn people(self) -> &'static [(u16, u32)] {
        match self {
            Least::Minimal => &[(settler::BUILDER, 1), (settler::DIGGER, 1), (settler::CARRIER, 8), (SWORDSMAN, 2)],
            Least::MinimalPlus => {
                &[(settler::BUILDER, 1), (settler::DIGGER, 1), (settler::CARRIER, 10), (SWORDSMAN, 5), (BOWMAN, 2)]
            }
        }
    }
}

impl Game {
    /// Boards and stones of houses, as this tribe builds them in this match.
    pub fn cost_of(&self, tribe: u8, houses: &[u16]) -> [u32; 2] {
        let infos = houses.iter().filter_map(|&b| self.building_info(tribe, b));
        infos.fold([0, 0], |[boards, stones], i| [boards + i.boards.max(0) as u32, stones + i.stone.max(0) as u32])
    }

    /// A small tower with so little around it.
    pub(crate) fn least_start(&mut self, player: u8, least: Least) {
        let at = self.players[usize::from(player) - 1].start;
        self.script_add_building(at.x, at.y, player, bt::SMALL_TOWER, 24, false);
        let [boards, stones] = self.cost_of(self.tribe_of(player), least.houses());
        let goods = least.goods().iter().map(|&(good, n)| (good, u32::from(n)));
        for (good, all) in [(good::BOARD, boards), (good::STONE, stones)].into_iter().chain(goods) {
            for n in (0..all).step_by(HEAP as usize) {
                self.script_add_pile(good, at, (all - n).min(HEAP as u32) as u8);
            }
        }
        for &(kind, n) in least.people() {
            self.script_add_settlers(player, kind, at, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "function CreateStartResourcesFew(_X, _Y, _Player, _AI)\r
\tif Game.PlayerRace(_Player) == 0 then\r
\t\tGoods.AddPileEx(_X, _Y, Goods.BOARD,   5)\r
\t\tGoods.AddPileEx(_X, _Y, Goods.BOARD,   6)\r
\t\t--Goods.AddPileEx(_X, _Y, Goods.BOARD,   8)\r
\t\tSettlers.AddSettlers(_X, _Y, _Player, Settlers.BUILDER,  3)\r
\tend\r
\tif Game.PlayerRace(_Player) == 4 then\r
\t\tGoods.AddPileEx(_X, _Y, Goods.BOARD,   1)\r
\tend\r
    if _AI >= 1 then\r
\t\tGoods.AddPileEx(_X, _Y, Goods.BOARD,   7)\r
    end\r
end\r
";

    #[test]
    fn sums_are_read_and_written() {
        let mut s = Starts::read(SCRIPT.as_bytes());
        let (romans, trojans) = ((0, 0), (0, 4));
        assert_eq!(s.script(), SCRIPT.as_bytes(), "nothing changes by itself");
        assert_eq!([s.sum(romans, Kind::Goods, "BOARD"), s.sum(trojans, Kind::Goods, "BOARD"), s.sum((1, 0), Kind::Goods, "BOARD")], [11, 1, 0]);
        assert!(s.has(romans) && !s.has((0, 1)) && !s.has((1, 0)));
        for n in [30, 11, 4, 0, 9] {
            s.set(romans, Kind::Goods, "BOARD", n);
            assert_eq!(s.sum(romans, Kind::Goods, "BOARD"), n);
            assert!(s.of(romans, Kind::Goods, "BOARD").all(|e| (1..=HEAP).contains(&e.count)), "{n}");
            assert_eq!(s.sum(trojans, Kind::Goods, "BOARD"), 1);
        }
        s.set(romans, Kind::Settlers, "DONKEY", 2);
        s.set(romans, Kind::Settlers, "BUILDER", 1);
        assert_eq!([s.sum(romans, Kind::Settlers, "DONKEY"), s.sum(romans, Kind::Settlers, "BUILDER")], [2, 1]);
        assert!(String::from_utf8(s.script()).unwrap().contains("Goods.BOARD,   7)"), "a computer's are left alone");
    }
}
