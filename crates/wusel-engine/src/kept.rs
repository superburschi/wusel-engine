// SPDX-License-Identifier: GPL-3.0-or-later

//! What was worked out from the state of a match and holds until there is another one. A match of Settlers IV goes on 14
//! times a second, and there are 60 pictures or more: whoever goes through all settlers does it for those that need it.

/// `K` says what it was made for.
pub struct Kept<K, T> {
    made: Option<(Option<K>, T)>,
}

impl<K, T> Default for Kept<K, T> {
    fn default() -> Self {
        Kept { made: None }
    }
}

impl<K: PartialEq, T> Kept<K, T> {
    /// What holds for `key`, made anew if it was another one before. `None`: nobody knows, so it always is.
    pub fn get(&mut self, key: Option<K>, make: impl FnOnce() -> T) -> &T {
        if key.is_none() || self.made.as_ref().is_none_or(|(of, _)| *of != key) {
            self.made = Some((key, make()));
        }
        &self.made.as_ref().expect("just made").1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_made_once_for_every_key() {
        let mut kept = Kept::default();
        let mut made = 0;
        let mut ask = |key: Option<u32>| {
            *kept.get(key, || {
                made += 1;
                key.unwrap_or(0) * 10
            })
        };
        assert_eq!([Some(1), Some(1), Some(2), Some(2), Some(1), None, None].map(&mut ask), [10, 10, 20, 20, 10, 0, 0]);
        assert_eq!(made, 5);
    }
}
