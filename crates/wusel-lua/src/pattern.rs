// SPDX-License-Identifier: GPL-3.0-or-later

//! What a pattern has found, as values. (`wusel_script::pattern` does the looking.)

use crate::value::{Text, Value};

pub struct Match {
    pub from: usize,
    pub to: usize,
    parts: Vec<(usize, Option<usize>)>,
}

impl Match {
    /// The parts in brackets, or else all of it.
    pub fn parts(&self, s: &[u8]) -> Vec<Value> {
        if self.parts.is_empty() {
            return vec![Value::Text(self.whole(s))];
        }
        let part = |&(from, to): &(usize, Option<usize>)| to.map_or(Value::Int(from as i64 + 1), |to| Value::Text(s[from..to].into()));
        self.parts.iter().map(part).collect()
    }

    /// None if it had no brackets.
    pub fn captures(&self, s: &[u8]) -> Vec<Value> {
        if self.parts.is_empty() { Vec::new() } else { self.parts(s) }
    }

    pub fn whole(&self, s: &[u8]) -> Text {
        s[self.from..self.to].into()
    }
}

/// The first place from `at` on where `p` fits. `work`: about how many more
/// steps it may take.
pub fn find(s: &[u8], p: &[u8], at: usize, work: &mut usize) -> Result<Option<Match>, String> {
    let found = wusel_script::pattern::find(s, p, at, false, work)?;
    Ok(found.map(|m| Match { from: m.from, to: m.to, parts: m.parts }))
}
