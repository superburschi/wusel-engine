// SPDX-License-Identifier: GPL-3.0-or-later

//! The same for many at once.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Does it for all of them, on some of the processor's cores: others need theirs, too. What comes out is in
/// the same order, and the first error among it is that of the first one that has any.
pub fn many<T: Sync, R: Send, E: Send>(all: &[T], one: impl Fn(&T) -> Result<R, E> + Sync) -> Result<Vec<R>, E> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() * 3 / 4).clamp(1, 6).min(all.len());
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        while let Some((i, item)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, all.get(i)?))) {
            let what = one(item);
            if what.is_err() {
                // (nobody begins another one)
                next.store(all.len(), Ordering::Relaxed);
            }
            done.push((i, what));
        }
        done
    };
    let mut done = std::thread::scope(|scope| {
        let others: Vec<_> = (1..cores).map(|_| scope.spawn(work)).collect();
        let mut done = work();
        for other in others {
            done.extend(other.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)));
        }
        done
    });
    done.sort_unstable_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, what)| what).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_order() {
        let all: Vec<u32> = (0..1000).collect();
        assert_eq!(many(&all, |n| Ok::<_, ()>(n * 2)).unwrap(), all.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert_eq!(many(&all, |n| if *n == 500 { Err(*n) } else { Ok(()) }), Err(500));
        assert_eq!(many(&[], |n: &u32| Err::<(), u32>(*n)), Ok(Vec::new()));
    }
}
