// SPDX-License-Identifier: GPL-3.0-or-later

//! What is wrong with a script, in the language of whoever reads it. Scripts, states and logs have
//! it in English, the same on every machine; where people read it, it is looked up here. What a
//! script says itself, and the messages of Lua's own library that everybody knows by their words,
//! stay as they are.

use std::sync::LazyLock;

/// The languages of the blocks in `mistakes.txt`, after English.
const LANGUAGES: [&str; 6] = ["de", "es", "fr", "ru", "zh-Hans", "pl"];

/// `{}` is what differs, `{2}` the second of them.
struct Mistake {
    english: Vec<&'static str>,
    others: Vec<&'static str>,
}

/// The one with the most words of its own is the first.
static ALL: LazyLock<Vec<Mistake>> = LazyLock::new(|| {
    let read = |block: &'static str| {
        let mut lines = block.lines();
        Some(Mistake { english: lines.next()?.split("{}").collect(), others: lines.collect() })
    };
    let mut all: Vec<Mistake> = include_str!("mistakes.txt").trim().split("\n\n").filter_map(read).collect();
    all.sort_by_key(|m| std::cmp::Reverse(m.english.iter().map(|p| p.len()).sum::<usize>()));
    all
});

/// Things that a script has where something else is wanted.
const THINGS: [(&str, [&str; 6]); 23] = [
    ("nil", ["nichts (nil)", "nada (nil)", "rien (nil)", "ничего (nil)", "空 (nil)", "nic (nil)"]),
    ("boolean", ["ja oder nein", "sí o no", "oui ou non", "да или нет", "真或假", "tak lub nie"]),
    ("number", ["Zahl", "número", "nombre", "число", "数字", "liczba"]),
    ("string", ["Text", "texto", "texte", "текст", "文字", "tekst"]),
    ("table", ["Tabelle", "tabla", "table", "таблица", "表", "tabela"]),
    ("function", ["Funktion", "función", "fonction", "функция", "函数", "funkcja"]),
    ("thread", ["Koroutine", "corrutina", "coroutine", "сопрограмма", "协程", "współprogram"]),
    ("userdata", ["Ding", "cosa", "chose", "вещь", "东西", "rzecz"]),
    ("thing", ["Ding", "cosa", "chose", "вещь", "东西", "rzecz"]),
    ("script", ["Skript", "guion", "script", "сценарий", "脚本", "skrypt"]),
    ("match", ["Partie", "partida", "partie", "партия", "对局", "rozgrywka"]),
    ("player", ["Spieler", "jugador", "joueur", "игрок", "玩家", "gracz"]),
    ("team", ["Team", "equipo", "équipe", "команда", "队伍", "drużyna"]),
    ("list", ["Liste", "lista", "liste", "список", "列表", "lista"]),
    ("place", ["Ort", "lugar", "lieu", "место", "地点", "miejsce"]),
    ("area", ["Gebiet", "zona", "zone", "область", "区域", "obszar"]),
    ("building", ["Gebäude", "edificio", "bâtiment", "здание", "建筑", "budynek"]),
    ("unit", ["Einheit", "unidad", "unité", "юнит", "单位", "jednostka"]),
    ("clock", ["Uhr", "reloj", "horloge", "часы", "时钟", "zegar"]),
    ("goal", ["Ziel", "objetivo", "objectif", "цель", "目标", "cel"]),
    ("score", ["Punktestand", "marcador", "score", "счёт", "计分", "punktacja"]),
    ("handler", ["Ereignis", "suceso", "évènement", "событие", "事件", "zdarzenie"]),
    ("end of the file", ["Ende des Textes", "fin del texto", "fin du texte", "конец текста", "文本结尾", "koniec tekstu"]),
];
/// Words before a gap in which such a thing stands, and no name out of the script.
const BEFORE: [&str; 8] = ["a ", "not ", "got ", "is ", "be ", "with ", "of ", "("];

const MEANT: [&str; 6] = [
    ". Meintest du \"{}\"?",
    ". ¿Querías decir \"{}\"?",
    ". Voulais-tu dire \"{}\" ?",
    ". Имелось в виду \"{}\"?",
    "。你是指 \"{}\" 吗？",
    ". Czy chodziło o \"{}\"?",
];
const LINE: [&str; 6] = ["Zeile {}: ", "línea {}: ", "ligne {} : ", "строка {}: ", "第 {} 行：", "wiersz {}: "];

fn thing(word: &str, n: usize) -> Option<&'static str> {
    let word = word.strip_prefix("a ").unwrap_or(word);
    THINGS.iter().find(|t| t.0 == word).map(|t| t.1[n])
}

impl Mistake {
    /// What differs in this text, if it is this mistake.
    fn gaps<'a>(&self, text: &'a str) -> Option<Vec<&'a str>> {
        let (first, rest) = self.english.split_first()?;
        let mut left = text.strip_prefix(first)?;
        let Some((last, middle)) = rest.split_last() else {
            return left.is_empty().then(Vec::new);
        };
        let mut gaps = Vec::new();
        for part in middle {
            let (gap, after) = left.split_once(part)?;
            gaps.push(gap);
            left = after;
        }
        gaps.push(left.strip_suffix(last)?);
        // (what begins with a gap would fit much that a script says itself)
        let is_ours = !first.is_empty() || thing(gaps[0], 0).is_some() || gaps[0].parse::<f64>().is_ok() || gaps[0].starts_with('"');
        (is_ours && gaps.iter().all(|g| !g.is_empty())).then_some(gaps)
    }
}

fn filled(form: &str, gaps: &[&str]) -> String {
    let mut out = String::new();
    let (mut left, mut next) = (form, 0);
    while let Some((before, after)) = left.split_once('{') {
        out.push_str(before);
        let number = after.split_once('}').filter(|(n, _)| n.is_empty() || n.parse::<usize>().is_ok());
        if let Some((n, after)) = number {
            let at = n.parse::<usize>().map_or(next, |n| n.saturating_sub(1));
            next += usize::from(n.is_empty());
            out.push_str(gaps.get(at).copied().unwrap_or_default());
            left = after;
        } else {
            out.push('{');
            left = after;
        }
    }
    out + left
}

/// The number of the line a text begins with, and what comes after it.
fn line(text: &str) -> Option<(&str, &str)> {
    let (n, rest) = text.strip_prefix("line ")?.split_once(": ")?;
    n.bytes().all(|b| b.is_ascii_digit()).then_some((n, rest))
}

/// A mistake for a reader of this language; as it is, if there is no other way to say it.
pub fn said(text: &str, language: &str) -> String {
    let Some(n) = LANGUAGES.iter().position(|l| *l == language) else {
        return text.into();
    };
    if let Some((number, rest)) = line(text) {
        return filled(LINE[n], &[number]) + &said(rest, language);
    }
    // ("king.lua, line 3: …")
    if let Some((at, rest)) = text.match_indices(", line ").find_map(|(at, _)| Some((at, line(&text[at + 2..]).map(|_| &text[at + 2..])?)))
    {
        return format!("{}, {}", &text[..at], said(rest, language));
    }
    let (what, meant) = match text.strip_suffix("\"?").and_then(|t| t.rsplit_once(". Did you mean \"")) {
        Some((what, meant)) => (what, filled(MEANT[n], &[meant])),
        None => (text, String::new()),
    };
    let Some((m, gaps)) = ALL.iter().find_map(|m| Some((m, m.gaps(what)?))) else {
        return text.into();
    };
    let is_thing = |before: &str| before.is_empty() || BEFORE.iter().any(|b| before.ends_with(b));
    let gaps: Vec<&str> = (m.english.iter().zip(gaps)).map(|(b, g)| thing(g, n).filter(|_| is_thing(b)).unwrap_or(g)).collect();
    m.others.get(n).map_or_else(|| text.into(), |form| filled(form, &gaps) + &meant)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mistake_is_there_in_every_language() {
        for m in ALL.iter() {
            assert_eq!(m.others.len(), LANGUAGES.len(), "{:?}", m.english);
            let gaps: Vec<String> = (1..m.english.len()).map(|n| format!("<{n}>")).collect();
            let gaps: Vec<&str> = gaps.iter().map(String::as_str).collect();
            for form in &m.others {
                let text = filled(form, &gaps);
                assert!(gaps.iter().all(|g| text.contains(g)), "{form}");
            }
        }
    }

    /// The texts as they stand in the program: whoever writes a new one writes it there, too.
    #[test]
    fn whatever_the_program_says_is_known() {
        let sources = [include_str!("desk.rs"), include_str!("api.rs"), include_str!("head.rs"), include_str!("check.rs")];
        let begins =
            ["Error::new(", "refuse(", "HOW: &str = ", "SETTINGS: &str = ", "self.error(i, ", "l.error(i + 2, ", "l.error(i + 1, "];
        // (it ends the reading of a head, nobody sees it)
        let hidden = ["that is enough"];
        let mut count = 0;
        for source in sources {
            let source = source.split("#[cfg(test)]").next().unwrap();
            for begin in begins {
                for (at, _) in source.match_indices(begin) {
                    let rest = source[at + begin.len()..].trim_start();
                    let Some(rest) = rest.strip_prefix("format!(").unwrap_or(rest).strip_prefix('"') else {
                        continue;
                    };
                    let mut end = 0;
                    while rest.as_bytes()[end] != b'"' {
                        end += if rest.as_bytes()[end] == b'\\' { 2 } else { 1 };
                    }
                    let is_form = source[at + begin.len()..].trim_start().starts_with("format!(");
                    let text = sample(&rest[..end].replace("\\\"", "\""), is_form);
                    if text.is_empty() || hidden.contains(&text.as_str()) {
                        continue;
                    }
                    count += 1;
                    assert_ne!(said(&text, "de"), text, "write it in mistakes.txt");
                }
            }
        }
        assert!(count > 80, "{count}");
    }

    /// With something in every gap.
    fn sample(form: &str, is_form: bool) -> String {
        if !is_form {
            return form.into();
        }
        let form = form
            .replace("{like}", "")
            .replace("{what} `", "nothing has a function `")
            .replace("{most} {what}", "9 goals")
            .replace("{instead}", "")
            .replace("{} has to stand", "mode{{ … }} has to stand");
        let (mut out, mut left) = (String::new(), form.replace("{{", "\u{1}").replace("}}", "\u{2}"));
        while let Some((before, after)) = left.split_once('{') {
            let after = after.split_once('}').unwrap().1;
            // (the end is for what may have been meant)
            let is_like = after.is_empty() && before.ends_with(['"', '`', 'e']) && !before.ends_with("the");
            out = out + before + if is_like { "" } else { "7" };
            left = after.to_string();
        }
        (out + &left).replace('\u{1}', "{").replace('\u{2}', "}")
    }

    #[test]
    fn people_read_them_in_their_language() {
        let de = |t: &str| said(t, "de");
        assert_eq!(de("line 12: a place is wanted, not a table"), "Zeile 12: hier gehört ein Ort hin, da ist aber: Tabelle");
        assert_eq!(
            de("king.lua, line 3: there is no \"bord\". Did you mean \"board\"?"),
            "king.lua, Zeile 3: \"bord\" gibt es nicht. Meintest du \"board\"?"
        );
        assert_eq!(
            de("expected \"end\" instead of end of the file (for line 4)"),
            "hier gehört \"end\" hin (für Zeile 4), da steht aber Ende des Textes"
        );
        assert_eq!(said("nil was asked for \"x\"", "fr"), "ceci n'a pas de parties, pas même \"x\" : rien (nil)");
        assert_eq!(de("a player has no `clock`"), "Spieler: hier gibt es kein `clock`");
        for own in ["The king has no land", "Nobody was asked for help", "line up: all of you", "bad argument #1 (index out of range)", ""]
        {
            assert_eq!(de(own), own);
        }
        assert_eq!(said("this list has no end", "en"), "this list has no end");
    }
}
