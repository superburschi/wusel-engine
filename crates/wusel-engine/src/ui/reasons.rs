//! What the page of a workshop says about its work, above the line to its goods: why it stands still
//! (`wusel_game::idle`), or how much it brings where it is (`wusel_game::expected`): pieces a minute, how much
//! is left, and the bar the original has for mines.

use super::plate::Look;
use super::{Extra, Ui, panels};
use wusel_game::entity::{Id, PileRole};
use wusel_game::expected::Expected;
use wusel_game::game::Game;
use wusel_game::idle::Idle;

/// The bar of those who gather something. (The mines' is `panels::MINES_BAR`.)
const GATHERERS_BAR: u16 = 1096;
/// From the top of the page: below the house, above the line. Both lines are so high.
const TOP: f32 = 124.0;
const LINE: f32 = 16.0;
/// It is worked out anew after so many ticks: about two seconds.
const AGAIN: u32 = 28;

/// What was worked out last: of which house with the middle of its work where, and when.
pub(super) type Known = (Id, (i32, i32), u32, Option<Expected>);

impl Ui {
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

    /// The panel `c` of the building `id`.
    pub(super) fn update_reason(&mut self, g: &Game, id: Id, c: usize) {
        if !matches!(c, 15 | 18 | 19 | 20 | 21 | 24) || !crate::options::on("workshop_reasons") {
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
        if let Some(why) = g.why_idle(id) {
            let full = why == Idle::NoRoom && full_for(btype).is_some();
            let tip = if full { Some(tr!("ui-why-full-hint")) } else { last };
            let text = self.reason(&why);
            let [x, y, w, h] = rect;
            // (one line stands in the middle of both)
            let rect = if self.text.line_width(&text, 9) <= w - 6.0 { [x, y + LINE / 2.0, w, LINE] } else { [x, y, w, h] };
            self.extras.push(Extra { wrap: true, tip, ..Extra::label(rect, text) });
            return;
        }
        let (Some(e), Some(good)) = (expected.filter(|e| e.ticks > 0), made) else { return };
        let [x, y, w, _] = rect;
        let ten = e.in_ten_minutes();
        let mut tip = tr!("ui-expected-rate", good = &self.good_name(good));
        if let Some(last) = last {
            tip = format!("{tip} {last}");
        }
        let rate = tr!("ui-per-minute", whole = ten / 10, tenth = ten % 10);
        self.extras.push(Extra { look: Look::Good(good), tip: Some(tip), ..Extra::label([x, y, w, LINE], rate) });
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
