//! What the page of a workshop says about its work, above the line to its goods: why it stands still
//! (`wusel_game::idle`), or how much it brings where it is (`wusel_game::expected`): pieces a minute, how much
//! is left, and the bar the original has for mines. Where nothing depends on the place it says how much was worked lately.

use super::plate::Look;
use std::collections::HashMap;
use super::{Extra, Ui, panels};
use crate::text::{COMES, GOES};
use wusel_formats::guidat::{Container, Control};
use wusel_game::entity::{Id, Pile, PileRole};
use wusel_game::expected::Expected;
use wusel_game::game::Game;
use wusel_game::idle::Idle;
use wusel_game::ids::{building, house};
use wusel_game::production::has_worker_role;

/// The bar of those who gather something. (The mines' is `panels::MINES_BAR`.)
const GATHERERS_BAR: u16 = 1096;
/// From the top of the page: below the house, above the line. Both lines are so high.
const TOP: f32 = 124.0;
const LINE: f32 = 16.0;
/// It is worked out anew after so many ticks: about two seconds.
const AGAIN: u32 = 28;

/// What was worked out last: of which house with the middle of its work where, and when.
pub(super) type Known = (Id, (i32, i32), u32, Option<Expected>);

/// Every five seconds somebody looks whether there is work in a house, and the last so many looks count: five minutes.
const LOOK: u32 = 70;
const LOOKS: u32 = 60;

/// In which of the player's houses there was work lately. Only for who looks at the panel: the match knows nothing of it, and it
/// begins anew with every match and every savegame.
#[derive(Default)]
pub(super) struct Worked {
    player: u8,
    at: u32,
    of: HashMap<Id, (u64, u32)>,
}

impl Worked {
    pub(super) fn look(&mut self, g: &Game, player: u8) {
        let at = g.tick / LOOK;
        if (self.player, self.at) == (player, at) && !self.of.is_empty() || !names_the_way() {
            return;
        }
        // (another match, or a jump to another time of a recording)
        if self.player != player || !(self.at..=self.at + LOOKS).contains(&at) {
            self.of.clear();
        }
        (self.player, self.at) = (player, at);
        let mut now = HashMap::new();
        for e in g.entities.of(player).filter(|e| e.alive) {
            let Some(b) = g.entities.building(e.id).filter(|b| b.site.is_none() && b.btype != building::HEALERHUT) else { continue };
            let kind = g.building_info(e.tribe, b.btype).map_or(-1, |i| i.house_kind);
            // (what mines and gatherers bring depends on their place: `wusel_game::expected`, but for the hunter)
            if !has_worker_role(kind) || matches!(kind, house::MINE | house::SMALLTEMPLE) || kind == house::GATHER && b.btype != building::HUNTERHUT {
                continue;
            }
            let (before, looks) = self.of.get(&e.id).copied().unwrap_or_default();
            now.insert(e.id, (before << 1 | u64::from(g.why_idle(e.id).is_none()), (looks + 1).min(LOOKS)));
        }
        self.of = now;
    }

    /// So much of the time, in percent.
    fn percent(&self, id: Id) -> Option<u32> {
        let (all, looks) = *self.of.get(&id)?;
        Some((all & ((1 << looks) - 1)).count_ones() * 100 / looks)
    }
}

/// Goods of a pile that carriers have in hand or go for.
#[derive(Clone, Copy, Default)]
pub(super) struct OnTheWay {
    comes: u8,
    goes: u8,
}

impl OnTheWay {
    /// What the people of the house itself bring and take does not count.
    pub(super) fn of(p: &Pile) -> Self {
        let (comes, goes) = (p.coming, p.leaving.min(p.amount));
        match p.role {
            PileRole::Production => OnTheWay { comes: 0, goes },
            PileRole::Trade => OnTheWay { comes, goes },
            _ => OnTheWay { comes, goes: 0 },
        }
    }
}

/// Whether the numbers of goods say how many more are on their way.
pub(super) fn names_the_way() -> bool {
    crate::options::on("workshop_reasons")
}

impl Ui {
    /// Beside the number `shown` of a pile on the page: how many more are coming, and how many are being fetched.
    /// Both at once (in a storage) stand on both sides of it.
    pub(super) fn show_on_the_way(&mut self, page: &Container, label: &Control, shown: &str, way: OnTheWay) {
        if way.comes == 0 && way.goes == 0 || !names_the_way() {
            return;
        }
        let half = self.text.line_width(shown, label.font) / 2.0;
        let middle = f32::from(page.x + label.x) + f32::from(label.width) / 2.0;
        let (y, h) = (f32::from(page.y + label.y), f32::from(label.height));
        let mut put = |text: String, font: u8, tip: String, left: bool| {
            let wide = self.text.line_width(&text, font) + 6.0;
            let x = if left { middle - half - wide + 1.0 } else { middle + half - 1.0 };
            self.extras.push(Extra { font, tip: Some(tip), ..Extra::label([x.round(), y, wide, h], text) });
        };
        if way.comes > 0 {
            put(format!("+{}", way.comes), COMES, tr!("ui-goods-come", n = u32::from(way.comes)), false);
        }
        if way.goes > 0 {
            put(format!("\u{2212}{}", way.goes), GOES, tr!("ui-goods-go", n = u32::from(way.goes)), way.comes > 0);
        }
    }

    /// What the house brings where it is. Its worker's ways are walked for it, so not in every picture.
    fn expected(&mut self, g: &Game, id: Id) -> Option<Expected> {
        let center = g.entities.building(id)?.work_center;
        match self.expected {
            Some((of, at, when, known)) if (of, at) == (id, center) && (when..when + AGAIN).contains(&g.tick) => known,
            _ => {
                let new = g.expected_of(id);
                self.expected = Some((id, center, g.tick, new));
                new
            }
        }
    }

    /// Where both lines have room on the page `c`, beside the buttons there.
    fn above_the_line(&self, c: usize) -> Option<[f32; 4]> {
        let page = self.container(c)?;
        let (top, end) = (TOP as u16, (TOP + 2.0 * LINE) as u16);
        let (mut left, mut right) = (14, 192);
        for k in page.controls.iter().filter(|k| matches!(k.kind, 0..=3) && k.y + k.height > top && k.y < end) {
            if self.ctl_ref(c, k.id).is_some_and(|s| s.hidden) {
                continue;
            }
            if k.x < 100 { left = left.max(k.x + k.width + 3) } else { right = right.min(k.x - 3) }
        }
        Some([f32::from(page.x + left), f32::from(page.y) + TOP, f32::from(right - left), 2.0 * LINE])
    }

    /// The picture of the worker stands a little higher, away from the first line, if there are lines, and so does
    /// how many of these buildings are not finished, above it.
    fn lift_worker(&mut self, c: usize, up: bool) {
        // (each with its kind and size; in the files they are below the end of these heights, and go up into them)
        const PARTS: [(u8, [u16; 2], std::ops::RangeInclusive<u16>, u16); 2] = [(6, [20, 45], 77..=82, 6), (4, [30, 20], 60..=64, 5)];
        let page = self.dat.containers.get_mut(c).and_then(Option::as_mut);
        for k in page.into_iter().flat_map(|p| &mut p.controls).filter(|k| k.x == 20) {
            let part = PARTS.iter().find(|p| (p.0, p.1) == (k.kind, [k.width, k.height]) && (*p.2.start()..=p.2.end() + p.3).contains(&k.y));
            let Some((.., high, by)) = part else { continue };
            match (up, high.contains(&k.y)) {
                (true, false) => k.y -= by,
                (false, true) => k.y += by,
                _ => {}
            }
        }
    }

    /// The panel `c` of the building `id`.
    pub(super) fn update_reason(&mut self, g: &Game, id: Id, c: usize) {
        let says = crate::options::on("workshop_reasons");
        if !matches!(c, 15 | 18 | 19 | 20 | 21 | 24) {
            return;
        }
        self.lift_worker(c, says);
        if !says {
            return;
        }
        let Some(rect) = self.above_the_line(c) else { return };
        let Some(b) = g.entities.building(id) else { return };
        let (btype, tribe) = (b.btype, g.entities.get(id).map_or(0, |e| e.tribe));
        let made = b.piles.iter().filter_map(|&p| g.entities.pile(p)).find(|p| p.role == PileRole::Production).map(|p| p.good);
        let expected = self.expected(g, id);
        let runs = g.last_runs(id);
        let brought = runs.iter().filter(|&&made| made).count() as u32;
        let last = (!runs.is_empty()).then(|| tr!("ui-last-runs", n = runs.len() as u32, made = brought, nothing = runs.len() as u32 - brought));
        if let Some(e) = expected {
            let bar = if c == 18 { GATHERERS_BAR } else { panels::MINES_BAR };
            self.set_hidden(c, bar, false);
            self.set_value(c, bar, e.percent() as i32);
            if let Some(s) = self.ctl(c, bar) {
                s.tip = Some(tr!("ui-expected-bar", percent = e.percent()));
            }
        }
        // (also when it stands still, and where there is nothing left)
        let worked = if expected.is_some_and(|e| e.ticks == 0) { Some(0) } else { self.worked.percent(id) };
        if let Some(percent) = worked.filter(|_| expected.is_none()) {
            let bar = if c == 18 { GATHERERS_BAR } else { panels::MINES_BAR };
            self.set_hidden(c, bar, false);
            self.set_value(c, bar, percent as i32);
            if let Some(s) = self.ctl(c, bar) {
                s.tip = Some(tr!("ui-worked-hint"));
            }
        }
        let [x, y, w, h] = rect;
        let shown = expected.filter(|e| e.ticks > 0).zip(made);
        if let Some((e, good)) = shown {
            let ten = e.in_ten_minutes();
            let mut tip = tr!("ui-expected-rate", good = &self.good_name(good));
            if let Some(last) = &last {
                tip = format!("{tip} {last}");
            }
            let rate = tr!("ui-per-minute", whole = ten / 10, tenth = ten % 10);
            let text = format!("{rate}  ·  {} %", e.percent());
            self.extras.push(Extra { look: Look::Good(good), tip: Some(tip), ..Extra::label([x, y, w, LINE], text) });
        }
        if let Some(percent) = worked.filter(|_| shown.is_none()) {
            let tip = if expected.is_none() { tr!("ui-worked-hint") } else { tr!("ui-expected-bar", percent = percent) };
            self.extras.push(Extra { tip: Some(tip), ..Extra::label([x, y, w, LINE], tr!("ui-worked", percent = percent)) });
        }
        let above = shown.is_some() || worked.is_some();
        // (why it stands still comes below what it could bring, and has both lines if there is none)
        if let Some(why) = g.why_idle(id) {
            let full = why == Idle::NoRoom && full_for(btype).is_some();
            let text = self.reason(&why);
            let fits = self.text.line_width(&text, 9) <= w - 6.0;
            let short = if above && !fits { self.shortened(&text, 9, w - 6.0) } else { text.clone() };
            let tip = match full {
                true => Some(tr!("ui-why-full-hint")),
                false if short != text => Some(text),
                false => last,
            };
            let rect = match (above, fits) {
                (true, _) => [x, y + LINE, w, LINE],
                (false, true) => [x, y + LINE / 2.0, w, LINE],
                (false, false) => [x, y, w, h],
            };
            self.extras.push(Extra { wrap: !above, tip, ..Extra::label(rect, short) });
            return;
        }
        let Some((e, _)) = shown else { return };
        if let Some(left) = left_for(g, tribe, btype) {
            let text = match left {
                Left::Trees => tr!("ui-left-trees", n = e.left),
                Left::Stones => tr!("ui-left-stones", n = e.left),
                Left::Fish => tr!("ui-left-fish", n = e.left),
                Left::Ground => tr!("ui-left-ground", n = e.left),
            };
            self.extras.push(Extra { tip: Some(tr!("ui-left-hint")), ..Extra::label([x, y + LINE, w, LINE], text) });
        }
    }

    fn reason(&self, why: &Idle) -> String {
        let key = match why {
            Idle::NoTool(tool) => {
                let name = self.good_name(*tool);
                return tr!("ui-why-no-tool", good = &name);
            }
            Idle::NoGoods(goods) => {
                let names: Vec<String> = goods.iter().map(|&g| self.good_name(g)).collect();
                return tr!("ui-why-missing", goods = &names.join(", "));
            }
            Idle::Stopped => "ui-why-stopped",
            Idle::NoWorker => "ui-why-no-worker",
            Idle::NoCarrier => "ui-why-no-carrier",
            Idle::Hungry => "ui-why-no-food",
            Idle::NoRoom => full_for(self.snap.ctx.btype).unwrap_or("ui-why-full"),
            Idle::Enough => "ui-why-target",
            Idle::NothingFound => nothing_for(self.snap.ctx.btype),
            Idle::Empty => "ui-why-empty",
            Idle::NoOrders => "ui-why-no-orders",
            Idle::NoPatients => "ui-why-no-patients",
        };
        tr!(key)
    }
}

/// Why a smith has no room for more: what he makes stays with him until somebody fetches it.
fn full_for(btype: u16) -> Option<&'static str> {
    use wusel_game::ids::building;
    match btype {
        building::TOOLSMITH => Some("ui-why-full-tools"),
        building::WEAPONSMITH => Some("ui-why-full-weapons"),
        _ => None,
    }
}

/// What is not there for whoever works in such a building.
fn nothing_for(btype: u16) -> &'static str {
    use wusel_game::ids::building;
    match btype {
        building::WOODCUTTERHUT => "ui-why-no-trees",
        building::STONECUTTERHUT => "ui-why-no-stones",
        building::WATERWORKHUT => "ui-why-no-water",
        building::FISHERHUT => "ui-why-no-fish",
        building::HUNTERHUT => "ui-why-no-game",
        _ => "ui-why-nothing",
    }
}

/// What a house uses up around it.
enum Left {
    Trees,
    Stones,
    Fish,
    Ground,
}

fn left_for(g: &Game, tribe: u8, btype: u16) -> Option<Left> {
    use wusel_game::ids::{building, house};
    match btype {
        building::WOODCUTTERHUT => Some(Left::Trees),
        building::STONECUTTERHUT => Some(Left::Stones),
        building::FISHERHUT if !g.tweaks.agreed.endless_fish => Some(Left::Fish),
        _ => g.building_info(tribe, btype).filter(|i| i.house_kind == house::MINE).map(|_| Left::Ground),
    }
}
