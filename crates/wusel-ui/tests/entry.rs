// SPDX-License-Identifier: GPL-3.0-or-later

//! Writing with the keyboard that a phone or tablet has itself: who gets it, what it says, and that
//! it covers nothing somebody needs.

use crate::desk::{Desk, SKINS, screens};
use wusel_input::{
    device::{EventKind, KEYBOARD, PadButton as B, TouchPhase},
    entry::{Entry, Kind},
    key::Key,
};
use wusel_ui::{
    node::{Id, Len, Node, button, column, field, head, id, label, row, space},
    page,
    screen::Screen,
    theme::Plate,
    ui::{Event, Place, What},
};

fn phone() -> Screen {
    screens().into_iter().find(|s| s.0 == "phone").unwrap().1
}

/// The same phone, held upright.
fn upright() -> Screen {
    Screen::new(1080.0, 2400.0).touched(15.7)
}

fn desk(skin: &str, screen: Screen) -> Desk {
    let mut d = Desk::new(skin, "en", screen);
    d.ui.system_keyboard = true;
    d
}

fn tap(d: &mut Desk, what: impl Into<Id>) -> Vec<Event> {
    let (x, y) = d.at(what);
    let mut out = d.finger(TouchPhase::Down, x, y);
    out.extend(d.finger(TouchPhase::Up, x, y));
    out.extend(d.wait(0.4));
    out
}

/// What the system's keyboard writes.
fn write(d: &mut Desk, all: &str) -> Vec<Event> {
    for e in wusel_input::entry::pieces(all) {
        d.input.devices.window(KEYBOARD, e);
    }
    d.frame()
}

fn say(d: &mut Desk, what: Entry) -> Vec<Event> {
    d.input.devices.window(KEYBOARD, EventKind::Entry(what));
    d.frame()
}

fn whats(events: &[Event]) -> Vec<What> {
    events.iter().filter(|e| e.what != What::Focus).map(|e| e.what.clone()).collect()
}

fn board(d: &Desk) -> bool {
    d.ui.is_open(id("keyboard").at(0))
}

/// A dialog with a field, as high as it is wanted.
fn ask(above: f32) -> Node {
    let buttons = row(vec![button("no", "Cancel"), button("yes", "OK").plate(Plate::Main)]).gap(16.0);
    column(vec![head("A new name"), space().height(Len::Units(above)), label("Name"), field("Winter", "Name", 40).id("name").wide(), buttons]).gap(12.0)
}

#[test]
fn a_finger_gets_the_keyboard_of_the_system() {
    let mut d = desk("night", phone());
    d.show("options");
    tap(&mut d, "search");
    assert!(!board(&d));
    let f = d.ui.wanted_entry().expect("somebody writes");
    assert_eq!((&*f.text, f.kind), ("", Kind::Words));
    // words as they come, and a correction of what was written before
    write(&mut d, "Musk");
    let back = [Entry::End, Entry::Erase, Entry::Erase].map(Entry::mark);
    write(&mut d, &format!("{}ßik", back.iter().collect::<String>()));
    assert_eq!(d.ui.typing(0).as_deref(), Some("Mußik"));
    assert_eq!(d.app.search, "Mußik");
    assert_eq!(d.ui.wanted_entry().unwrap().text, "Mußik");
    // the same field all the time, for the keyboard, and another one the next time
    assert_eq!(d.ui.wanted_entry().unwrap().id, f.id);
    assert!(whats(&say(&mut d, Entry::Done)).contains(&What::Done));
    assert!(d.ui.wanted_entry().is_none() && d.ui.typing(0).is_none());
    tap(&mut d, "search");
    assert_ne!(d.ui.wanted_entry().unwrap().id, f.id);
}

#[test]
fn a_mouse_gets_it_as_well() {
    let mut d = desk("paper", phone());
    d.show("options");
    let (x, y) = d.at("search");
    d.click(x, y);
    assert!(d.ui.wanted_entry().is_some() && !board(&d));
}

/// A mouse marks what is there, and what is typed then takes its place: all of it with the first press or two quick ones, or
/// from one letter to another. Another press only goes there.
#[test]
fn a_mouse_marks_letters() {
    let screen = Screen::new(1920.0, 1080.0);
    let begin = || {
        let mut d = Desk::new("night", "en", screen);
        d.show("options");
        d.ui.open_sheet("ask", ask(20.0), None, Place::Center);
        d.wait(0.5);
        let r = d.ui.rect(id("name")).unwrap();
        d.click(r.center().0, r.center().1);
        d.wait(0.6);
        assert_eq!(d.ui.typing(0).as_deref(), Some("Winter"));
        (d, r)
    };
    let typed = |d: &mut Desk, all: &str| {
        d.input.devices.window(KEYBOARD, EventKind::Text(all.into()));
        d.frame();
        d.ui.typing(0).unwrap()
    };
    let (mut d, r) = begin();
    assert_eq!(typed(&mut d, "Summer"), "Summer");
    assert_eq!(typed(&mut d, "s"), "Summers", "nothing is marked any more");
    let (left, right, y) = (r.x + 4.0, r.right() - 70.0, r.center().1);
    // the keys for the beginning and the end
    let (mut d, _) = begin();
    d.key(Key::End);
    assert_eq!(typed(&mut d, "!"), "Winter!");
    d.key(Key::Home);
    assert_eq!(typed(&mut d, "A "), "A Winter!");
    // behind the last letter, and before the first one
    let (mut d, _) = begin();
    d.click(right, y);
    d.wait(0.6);
    assert_eq!(typed(&mut d, "!"), "Winter!");
    d.click(left, y);
    d.wait(0.6);
    assert_eq!(typed(&mut d, "A "), "A Winter!");
    // twice in one place
    d.click(right, y);
    d.click(right, y);
    d.wait(0.1);
    assert_eq!(typed(&mut d, "B"), "B");
    // along the letters, to the end and only over some of them
    for (to, whole) in [(right, true), (left + 40.0, false)] {
        let (mut d, _) = begin();
        d.cursor(left, y);
        d.button(true);
        d.cursor(to, y);
        d.button(false);
        d.wait(0.6);
        let now = typed(&mut d, "-");
        assert!(if whole { now == "-" } else { now.starts_with('-') && now.ends_with('r') && now.len() < 7 }, "{now}");
    }
}

/// A long text stays when somebody clicks on it and writes on.
#[test]
fn a_long_text_is_not_marked() {
    let long = "A quiet island with two rivers, and nobody knows who came here first.";
    let mut d = Desk::new("night", "en", Screen::new(1920.0, 1080.0));
    d.show("options");
    d.ui.open_sheet("ask", column(vec![head("Words"), field(long, "Words", 900).id("name").wide()]), None, Place::Center);
    d.wait(0.5);
    let (x, y) = d.at("name");
    d.click(x, y);
    d.wait(0.6);
    d.input.devices.window(KEYBOARD, EventKind::Text("!".into()));
    d.frame();
    assert_eq!(d.ui.typing(0).unwrap().len(), long.len() + 1);
}

/// A text longer than its field: the first click marks nothing, and whoever clicks in it and moves by a hair marks no part of it.
/// What is under the pointer stays there.
#[test]
fn a_click_in_a_long_text_marks_nothing() {
    let long: String = (0..60).map(|n| format!("word{n:02} ")).collect();
    let long = long.trim_end();
    for high in [60.0, 160.0] {
        let mut d = Desk::new("night", "en", Screen::new(1920.0, 1080.0));
        d.show("options");
        let page = column(vec![head("A text"), field(long, "Text", 2000).id("name").least(200.0, high).wide(), button("yes", "OK")]).gap(12.0);
        d.ui.open_sheet("ask", page, None, Place::Center);
        d.wait(0.5);
        let r = d.ui.rect(id("name")).unwrap();
        d.click(r.center().0, r.center().1);
        d.wait(0.6);
        d.input.devices.window(KEYBOARD, EventKind::Text("!".into()));
        d.frame();
        // (a name would be marked, a text goes on)
        let before = format!("{long}!");
        assert_eq!(d.ui.typing(0).as_deref(), Some(&*before), "{high}");
        d.wait(0.6);
        let (x, y) = (r.center().0, r.y + 24.0);
        d.cursor(x, y);
        d.button(true);
        for n in 1..=3 {
            d.cursor(x + n as f32, y);
        }
        d.button(false);
        d.wait(0.6);
        d.input.devices.window(KEYBOARD, EventKind::Text("#".into()));
        d.frame();
        let now = d.ui.typing(0).unwrap();
        let lost = before.chars().count() + 1 - now.chars().count();
        assert!(lost <= 1, "{high}: a click took {lost} letters away: {now}");
    }
}

/// The sign for the keyboard opens it for whoever touches it, also when a mouse began.
#[test]
fn the_sign_opens_the_keyboard_by_touch() {
    let mut d = Desk::new("night", "en", Screen::new(1920.0, 1080.0));
    d.show("options");
    d.ui.open_sheet("ask", ask(20.0), None, Place::Center);
    d.wait(0.5);
    let r = d.ui.rect(id("name")).unwrap();
    d.click(r.center().0, r.center().1);
    d.wait(0.6);
    assert!(d.ui.typing(0).is_some() && !board(&d));
    let (x, y) = (r.right() - 20.0, r.center().1);
    d.finger(TouchPhase::Down, x, y);
    d.finger(TouchPhase::Up, x, y);
    d.wait(0.6);
    assert!(board(&d));
    assert_eq!(d.ui.typing(0).as_deref(), Some("Winter"));
}

/// Our letters on the screen are for whoever has no keys: somebody with a controller. There is no sign for them else.
#[test]
fn only_a_controller_has_letters_on_the_screen() {
    for pad in [false, true] {
        let mut d = Desk::new("night", "en", Screen::new(1920.0, 1080.0));
        if pad {
            d.plug_pad(1, 0x045e, 0x0b12);
        }
        d.show("options");
        d.ui.open_sheet("ask", ask(20.0), None, Place::Center);
        d.wait(0.5);
        let r = d.ui.rect(id("name")).unwrap();
        for _ in 0..2 {
            d.click(r.right() - 12.0, r.center().1);
            d.wait(0.6);
        }
        assert_eq!((d.ui.typing(0).is_some(), board(&d)), (true, pad));
    }
}

/// Our digits are larger than those above its letters.
#[test]
fn a_number_has_our_digits() {
    let mut d = desk("night", phone());
    d.show("options");
    tap(&mut d, "search");
    d.ui.type_in(0, "opt-music-volume");
    d.wait(0.4);
    assert!(board(&d) && d.ui.wanted_entry().is_none());
    assert_eq!(d.ui.typing(0).as_deref(), Some("70"));
}

/// The button that takes a change back is large enough for a finger, beside what it belongs to also
/// where that stands below its name, and its place is there before: nothing moves away under it.
#[test]
fn a_change_is_taken_back_with_a_finger() {
    for (skin, screen) in SKINS.into_iter().flat_map(|s| [(s, phone()), (s, upright())]) {
        let mut d = desk(skin, screen);
        d.show("options");
        let mut slider = |changed: bool| {
            let value = page::Value::Slider { v: 4.0, from: 0.0, to: 9.0, step: 1.0, unit: "%".into() };
            let mut e = page::Entry::new("speed", "How fast everybody is at their work", "", value);
            (e.changed, e.undo) = (changed, Some((id("back"), "It was 3".into())));
            d.ui.set("options", column(vec![wusel_ui::skin::entry(&e)]).wide());
            d.wait(0.5);
            assert_eq!(d.ui.problems(), Vec::<String>::new(), "{skin}");
            let words: Vec<_> = d.ui.texts().iter().map(|t| (t.text.clone(), t.at)).collect();
            (words, d.ui.rect(id("back")))
        };
        let (before, none) = slider(false);
        let (after, back) = slider(true);
        let on = format!("{skin} {} x {}", screen.w, screen.h);
        assert!(before.len() == 2 && none.is_none(), "{on}: {before:?}");
        assert_eq!(before, after, "{on}");
        let (back, number) = (back.unwrap(), after[1].1);
        assert!(back.w >= 9.0 * 15.7 && back.h >= 9.0 * 15.7, "{on}: {back:?}");
        assert!(back.x >= number.right() && back.y < number.y && back.bottom() > number.bottom(), "{on}: {back:?}, {number:?}");
        let below = number.y > after[0].1.bottom();
        assert_eq!(below, screen.w < screen.h, "{on}: {after:?}");
    }
}

#[test]
fn a_controller_gets_our_letters() {
    let mut d = desk("night", phone());
    d.plug_pad(1, 0x045e, 0x0b13);
    d.show("options");
    d.push(1, B::LeftStick);
    assert!(board(&d) && d.ui.wanted_entry().is_none());
    d.push(1, B::South);
    assert_eq!(d.app.search, "G");
    d.push(1, B::Menu);
    // and whoever puts it away and takes the finger gets the other one
    tap(&mut d, "search");
    assert!(!board(&d));
    assert_eq!(d.ui.wanted_entry().unwrap().text, "G");
}

/// On Windows and Linux.
#[test]
fn a_finger_gets_our_letters_where_the_system_has_none() {
    let mut d = desk("night", phone());
    d.ui.system_keyboard = false;
    d.show("options");
    tap(&mut d, "search");
    assert!(board(&d) && d.ui.wanted_entry().is_none());
}

/// Back puts the keyboard away, not the page, and nothing is lost or sent.
#[test]
fn who_puts_it_away_stays_where_they_are() {
    let mut d = desk("night", phone());
    d.show("options");
    tap(&mut d, "search");
    write(&mut d, "hd");
    let e = say(&mut d, Entry::Closed);
    assert_eq!(whats(&e), [What::Left]);
    d.wait(0.5);
    assert!(d.ui.wanted_entry().is_none());
    assert_eq!((d.ui.page(), d.app.search.as_str()), (id("options"), "hd"));
}

/// Wherever the field is, it is above the keyboard, with its name and the button that goes on; and
/// everything can be pressed where it is seen.
#[test]
fn a_dialog_goes_up() {
    for (skin, screen) in SKINS.into_iter().flat_map(|s| [(s, phone()), (s, upright())]) {
        for above in [0.0, 150.0, 300.0] {
            let mut d = desk(skin, screen);
            d.ui.open_sheet("ask", ask(above), None, Place::Center);
            d.wait(0.5);
            let was = d.ui.rect(id("name")).unwrap();
            tap(&mut d, "name");
            let free = screen.h / 2.0;
            d.ui.covered(screen.h - free);
            d.wait(0.6);
            let name = d.ui.rect(id("name")).unwrap();
            let on = format!("{skin} {} x {}, {above}: {name:?}", screen.w, screen.h);
            assert!(name.y >= 0.0 && name.bottom() <= free, "{on}");
            assert!(name.y <= was.y, "{on}: it never goes down");
            let yes = d.ui.rect(id("yes")).unwrap();
            assert!(yes.bottom() <= free, "{on}, OK at {yes:?}");
            // no further than it has to
            assert!(was.y == name.y || yes.bottom() > free - screen.h * 0.06, "{on}, OK at {yes:?}");
            let e = tap(&mut d, "yes");
            assert!(e.iter().any(|e| e.id == id("yes") && e.what == What::Press), "{on}: {e:?}");
            // and back, once the keyboard is gone
            say(&mut d, Entry::Closed);
            d.ui.covered(0.0);
            d.wait(0.6);
            assert_eq!(d.ui.rect(id("name")).map(|r| r.y), Some(was.y), "{on}");
        }
    }
}

/// A turned phone, or a keyboard of another height: the text is still there, and the field in view.
#[test]
fn the_screen_can_be_turned_meanwhile() {
    let mut d = desk("paper", phone());
    d.show("options");
    tap(&mut d, "search");
    write(&mut d, "gra");
    for (screen, part) in [(upright(), 0.4), (phone(), 0.55), (phone(), 0.3)] {
        d.ui.set_screen(screen);
        d.ui.covered(screen.h * part);
        d.wait(0.6);
        assert_eq!(d.ui.wanted_entry().unwrap().text, "gra");
        let r = d.ui.rect(id("search")).unwrap();
        assert!(r.y >= 0.0 && r.bottom() <= screen.h * (1.0 - part), "{r:?}");
    }
}
