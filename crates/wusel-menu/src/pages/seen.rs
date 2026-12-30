//! The random maps somebody has looked at: back to the one before, and on again.

/// More are not kept.
const MOST: usize = 100;

pub struct Seen<T> {
    before: Vec<T>,
    after: Vec<T>,
}

impl<T> Default for Seen<T> {
    fn default() -> Seen<T> {
        Seen { before: Vec::new(), after: Vec::new() }
    }
}

impl<T: Clone> Seen<T> {
    /// Another map than `now` is wished for.
    pub fn leave(&mut self, now: T) {
        self.after.clear();
        self.keep(now);
    }

    fn keep(&mut self, now: T) {
        if self.before.len() == MOST {
            self.before.remove(0);
        }
        self.before.push(now);
    }

    pub fn is_first(&self) -> bool {
        self.before.is_empty()
    }

    /// Somebody has gone back, and may go on again.
    pub fn goes_on(&self) -> bool {
        !self.after.is_empty()
    }

    pub fn back(&mut self, now: T) -> Option<T> {
        let old = self.before.pop()?;
        self.after.push(now);
        Some(old)
    }

    /// The map somebody went back from, if it is such a one.
    pub fn on(&mut self, now: &T, such: impl Fn(&T) -> bool) -> Option<T> {
        let next = self.after.pop_if(|n| such(n))?;
        self.keep(now.clone());
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let mut s = Seen::default();
        assert!(s.is_first() && s.back(1).is_none());
        s.leave(1);
        s.leave(2);
        assert_eq!((s.back(3), s.back(2), s.back(1)), (Some(2), Some(1), None));
        assert_eq!((s.on(&1, |_| true), s.on(&2, |n| *n < 3)), (Some(2), None));
        s.leave(2);
        assert_eq!((s.on(&9, |_| true), s.back(9)), (None, Some(2)));
        (0..500).for_each(|n| s.leave(n));
        assert_eq!((s.before.len(), s.before.last()), (MOST, Some(&499)));
    }
}
