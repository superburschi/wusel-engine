// SPDX-License-Identifier: GPL-3.0-or-later

//! The page with the matches of others: the service for matches over the internet waits until
//! somebody has said yes, and can be switched off; those in the local network never wait for it.

use crate::desk::Desk;
use wusel_input::device::PadButton;
use wusel_menu::{Out, sample, world::*};
use wusel_ui::{
    page::Body,
    screen::Screen,
    ui::{Event, What},
};

const HD: Screen = Screen { w: 1920.0, h: 1080.0, safe: wusel_ui::geom::Sides { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 }, mm: 0.0, touch: false, zoom: 1.0, near: false, desk: 0.0 };
const ABOUT: &str = "Runs on play.example, which learns your name.";

fn new(name: Option<&str>) -> Service {
    Service::New { about: ABOUT.into(), name: name.map(Into::into) }
}

/// Nobody has been asked yet; the matches are those of the local network.
fn first_day(mut w: World, name: Option<&str>) -> Desk {
    w.online.service = new(name);
    w.online.rooms.retain(|r| r.lan);
    w.can.lan = true;
    let o = Opt { key: "online_service".into(), category: "optcat-general".into(), kind: OptKind::Switch, presets: None, value: 1, off: None, ..w.options[0].clone() };
    w.options.push(o);
    Desk::new("paper", "en", HD, w)
}

fn told(d: &mut Desk) {
    d.menu.refresh(&mut d.ui);
    d.wait(0.3);
}

fn goes(d: &Desk, name: &str) -> usize {
    d.asked(|o| *o == Out::GoOnline(name.into()))
}

fn part(d: &Desk, name: &str) -> bool {
    d.menu.shown().part(name).is_some()
}

#[test]
fn nobody_is_there_before_they_said_yes() {
    let mut d = first_day(sample::full(), Some("Anna"));
    d.show("online");
    // who runs it and what goes there is read before anything happens; friends are its business
    assert!(d.ui.is_open("message") && d.reads("play.example") && !part(&d, "tabs") && d.at("ranked").is_none());
    d.click("answer:0");
    assert_eq!(d.asked(|o| matches!(o, Out::GoOnline(_))), 0);
    // the matches in the network are there all the same, and the question comes only when it is wanted
    assert!(!d.ui.is_open("message") && d.at("host").is_some());
    d.push(1, PadButton::East);
    d.show("online");
    assert!(!d.ui.is_open("message"));
    d.click("go-online");
    d.click("answer:1");
    assert_eq!(goes(&d, "Anna"), 1, "the name that was there");
    assert!(part(&d, "tabs") && d.at("go-online").is_none());
}

#[test]
fn a_name_of_ones_own() {
    let mut d = first_day(sample::full(), Some("Anna"));
    d.show("online");
    d.menu.event(&mut d.ui, &Event { seat: 0, page: "message".into(), id: "text".into(), index: 0, what: What::Text("Kim".into()) });
    d.click("answer:1");
    assert_eq!((goes(&d, "Kim"), goes(&d, "Anna")), (1, 0));
    // known there already: nothing to type
    let mut d = first_day(sample::full(), None);
    d.show("online");
    assert!(d.reads("play.example") && !d.reads("Your name there"));
    d.click("answer:1");
    assert_eq!(goes(&d, ""), 1);
}

/// Opening a match for everybody asks first, and then does it; one for the local network never asks.
#[test]
fn a_door_to_the_internet() {
    let mut d = first_day(sample::full(), None);
    d.show("online");
    d.click("answer:0");
    d.click("host");
    assert_eq!((d.menu.page(), d.menu.world.lobby.door, d.ui.is_open("message")), ("free", Door::Lan, false));
    let everybody = match d.menu.shown().part("open") {
        Some(Body::Pick(p)) => p.names.iter().position(|n| **n == *"Everybody").unwrap(),
        _ => panic!("no way to open it"),
    };
    d.say("open", What::Choose(everybody));
    assert!(d.ui.is_open("message") && d.menu.world.lobby.door == Door::Lan, "nothing opens yet");
    d.click("answer:1");
    assert_eq!((goes(&d, ""), d.asked(|o| *o == Out::Door(Door::Public)), d.menu.world.lobby.door), (1, 1, Door::Public));
}

/// Switched off, the page says so and offers to switch it on again; the matches in the network stay.
#[test]
fn switched_off() {
    let mut d = first_day(sample::full(), None);
    d.menu.world.online.service = Service::Off;
    let o = d.menu.world.options.last_mut().unwrap();
    o.value = 0;
    d.menu.world.online.rooms.clear();
    d.show("online");
    assert!(!d.ui.is_open("message") && d.reads("switched off in the options") && d.at("code").is_some());
    d.click("online-on");
    assert_eq!(d.asked(|o| *o == Out::Set { key: "online_service".into(), value: 1 }), 1);
    d.menu.world.online.service = Service::On;
    told(&mut d);
    assert!(d.at("online-on").is_none() && !d.reads("switched off in the options"));
}

/// One list for all: a word says where each match is, where there are two places.
#[test]
fn where_a_match_is() {
    let mut w = sample::full();
    w.can.lan = true;
    let r = Room { lan: false, friends: false, needs: None, ..w.online.rooms[0].clone() };
    w.online.rooms = vec![Room { id: "a".into(), ..r.clone() }, Room { id: "b".into(), lan: true, ..r }];
    let mut d = Desk::new("paper", "en", HD, w);
    let notes = |d: &Desk| match d.menu.shown().part("list") {
        Some(Body::Items(l)) => l.items.iter().map(|i| i.note.to_string()).collect::<Vec<_>>(),
        _ => panic!("no list"),
    };
    d.menu.world.online.service = Service::On;
    d.show("online");
    let both = notes(&d);
    assert!(both[0].contains("internet") && !both[1].contains("internet"), "{both:?}");
    d.menu.world.online.service = Service::New { about: String::new(), name: None };
    told(&mut d);
    assert!(notes(&d).iter().all(|n| !n.contains("internet")), "there is only one place");
}
