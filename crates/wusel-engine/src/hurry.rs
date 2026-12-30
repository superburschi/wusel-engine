// SPDX-License-Identifier: GPL-3.0-or-later

//! A phone's processor runs as slowly as the work on the last pictures allows, and then the next one is late.
//! Android (from 13 on) can be told how long the work on each picture took and how long it may take: it lets the
//! processor run just fast enough.

use std::time::Duration;

/// The processor has worked on a picture for so long. `wanted`: it has much to do, as with the land in 3D.
pub fn told(work: Duration, wanted: bool) {
    #[cfg(target_os = "android")]
    session::told(work, wanted);
    #[cfg(not(target_os = "android"))]
    let _ = (work, wanted);
}

#[cfg(target_os = "android")]
mod session {
    use std::cell::RefCell;
    use std::ffi::{CStr, c_int, c_void};
    use std::ptr::NonNull;
    use std::time::Duration;

    /// So long may the work on a picture take: the card and the screen need some of its time, too.
    const GOAL: Duration = Duration::from_millis(9);
    /// Pictures between two looks at what threads there are.
    const LOOK: u32 = 150;
    /// Threads that work for the same picture, besides the caller.
    const HELPERS: [&str; 1] = ["3d hand"];

    type Create = unsafe extern "C" fn(NonNull<c_void>, *const i32, usize, i64) -> Option<NonNull<c_void>>;
    type Report = unsafe extern "C" fn(NonNull<c_void>, i64) -> c_int;
    type Close = unsafe extern "C" fn(NonNull<c_void>);

    /// Older systems have none of these: they are asked for by name.
    struct Calls {
        manager: NonNull<c_void>,
        create: Create,
        report: Report,
        close: Close,
    }

    impl Calls {
        fn new() -> Option<Calls> {
            // SAFETY: a system library that is there already, and the types are those of the system's header
            // `android/performance_hint.h`.
            unsafe {
                let library = NonNull::new(libc::dlopen(c"libandroid.so".as_ptr(), libc::RTLD_NOW))?;
                let find = |name: &CStr| NonNull::new(libc::dlsym(library.as_ptr(), name.as_ptr())).map(NonNull::as_ptr);
                let manager = find(c"APerformanceHint_getManager")?;
                let manager = std::mem::transmute::<*mut c_void, unsafe extern "C" fn() -> Option<NonNull<c_void>>>(manager);
                Some(Calls {
                    create: std::mem::transmute::<*mut c_void, Create>(find(c"APerformanceHint_createSession")?),
                    report: std::mem::transmute::<*mut c_void, Report>(find(c"APerformanceHint_reportActualWorkDuration")?),
                    close: std::mem::transmute::<*mut c_void, Close>(find(c"APerformanceHint_closeSession")?),
                    manager: manager()?,
                })
            }
        }
    }

    struct Session {
        calls: Calls,
        /// What the system knows it by, and the threads it is about
        open: Option<(NonNull<c_void>, Vec<i32>)>,
        left: u32,
    }

    impl Session {
        fn close(&mut self) {
            if let Some((session, _)) = self.open.take() {
                // SAFETY: it is open, and nobody has it any more.
                unsafe { (self.calls.close)(session) };
            }
            self.left = 0;
        }

        fn told(&mut self, work: Duration) {
            if self.left == 0 {
                self.left = LOOK;
                let threads = threads();
                if self.open.as_ref().is_none_or(|(_, known)| *known != threads) {
                    self.close();
                    self.left = LOOK;
                    // SAFETY: the list is as long as is said, and its threads are this program's.
                    let session = unsafe { (self.calls.create)(self.calls.manager, threads.as_ptr(), threads.len(), GOAL.as_nanos() as i64) };
                    log::info!("the system {} how fast the processor has to be for {} threads", if session.is_some() { "is told" } else { "does not want to know" }, threads.len());
                    self.open = session.map(|session| (session, threads));
                    // (whoever does not want to know is not asked again and again)
                    if self.open.is_none() {
                        self.left = u32::MAX;
                    }
                }
            }
            self.left -= 1;
            if let Some((session, _)) = &self.open {
                // SAFETY: it is open, and only this thread uses it.
                let done = unsafe { (self.calls.report)(*session, work.as_nanos().max(1) as i64) };
                if done != 0 {
                    // (tried again at the next look)
                    let left = self.left;
                    self.close();
                    self.left = left;
                }
            }
        }
    }

    /// The caller and its helpers.
    fn threads() -> Vec<i32> {
        // SAFETY: it only tells a number.
        let own = unsafe { libc::gettid() };
        let all = std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten();
        let helps = |entry: &std::fs::DirEntry| std::fs::read_to_string(entry.path().join("comm")).is_ok_and(|name| HELPERS.contains(&name.trim_end()));
        let mut threads: Vec<i32> = all.filter(helps).filter_map(|entry| entry.file_name().to_str()?.parse().ok()).collect();
        threads.sort_unstable();
        threads.insert(0, own);
        threads
    }

    thread_local! {
        /// `None` in it: this system cannot be told.
        static SESSION: RefCell<Option<Option<Session>>> = const { RefCell::new(None) };
    }

    pub fn told(work: Duration, wanted: bool) {
        SESSION.with_borrow_mut(|session| {
            if !wanted {
                return session.iter_mut().flatten().for_each(Session::close);
            }
            let new = || Calls::new().map(|calls| Session { calls, open: None, left: 0 });
            if let Some(session) = session.get_or_insert_with(new) {
                session.told(work);
            }
        });
    }
}
