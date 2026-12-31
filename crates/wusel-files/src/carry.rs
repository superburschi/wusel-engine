//! Copies of folders that are not ours, in one of our own: only what is needed of them, so that it
//! can be stopped and goes on later, and so that half a copy is never taken for a whole one. What
//! is copied is only read.
//!
//! In the folder for copies lies one folder for each ([`Plan::carry`]), with a note that says where
//! it is from ([`origin`]); [`remove`] takes away only what has such a note. What is not complete
//! yet lies in [`UNFINISHED`] there.
//!
//! A copy is locked: its files are read-only, and a list in it has the sum (SHA-256) of each. [`look`] says which of them
//! somebody has changed or taken away, [`mend`] puts the right ones back. What somebody has put there besides is theirs: it is
//! not in the list, and nobody touches it.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const UNFINISHED: &str = "unfinished";
/// In a copy: a few words for people who find it, and where it is from.
const NOTE: &str = "wusel-copy.txt";
/// In a copy: its files, each with its sum.
const LIST: &str = "wusel-copy.list";
const LIST_BEGINS: &str = "wusel-copy 1";
/// Between two looks at whether somebody has stopped it.
const BLOCK: usize = 1 << 20;
/// Folders in folders; more of them are a link to itself.
const DEEP: usize = 16;

struct Part {
    /// As seen from the folder.
    path: PathBuf,
    /// Where it lies, if it is from another one ([`Plan::and`]).
    from: Option<PathBuf>,
    bytes: u64,
    when: Option<SystemTime>,
}

/// Files of a folder.
#[derive(Default)]
pub struct Plan {
    from: PathBuf,
    parts: Vec<Part>,
    /// Folders with nothing in them: that they are there may be how a game is recognised.
    empty: Vec<PathBuf>,
}

/// How far it is, for others to see, and whether it is to stop.
#[derive(Default)]
pub struct Watch {
    pub done: AtomicU64,
    pub stop: AtomicBool,
}

impl Watch {
    /// [`ErrorKind::Interrupted`]: somebody has stopped it.
    fn go_on(&self) -> Result<()> {
        if self.stop.load(Ordering::Relaxed) { Err(ErrorKind::Interrupted.into()) } else { Ok(()) }
    }
}

impl Plan {
    /// These files and folders of `from`, with everything in them.
    pub fn new(from: &Path, places: &[PathBuf]) -> Plan {
        let mut plan = Plan { from: from.into(), ..Plan::default() };
        places.iter().for_each(|p| plan.gather(p, 0));
        plan.parts.sort_by(|a, b| a.path.cmp(&b.path));
        plan.parts.dedup_by(|a, b| a.path == b.path);
        plan
    }

    /// With these files of another folder in `to`, where they are not there already.
    pub fn and(mut self, other: Plan, to: &Path) -> Plan {
        let Plan { from, parts, empty } = other;
        for p in parts {
            let path = to.join(&p.path);
            if let Err(at) = self.parts.binary_search_by(|o| o.path.cmp(&path)) {
                let from = p.from.unwrap_or_else(|| from.join(&p.path));
                self.parts.insert(at, Part { path, from: Some(from), ..p });
            }
        }
        self.empty.extend(empty.iter().map(|e| to.join(e)));
        self
    }

    fn gather(&mut self, path: &Path, deep: usize) {
        let Ok(about) = std::fs::metadata(self.from.join(path)) else { return };
        if about.is_dir() {
            let Some(inside) = std::fs::read_dir(self.from.join(path)).ok().filter(|_| deep < DEEP) else { return };
            let inside: Vec<_> = inside.flatten().collect();
            if inside.is_empty() {
                self.empty.push(path.into());
            }
            inside.iter().for_each(|e| self.gather(&path.join(e.file_name()), deep + 1));
        } else if about.is_file() && path.file_name().is_some_and(|n| n != NOTE && n != LIST) {
            self.parts.push(Part { path: path.into(), from: None, bytes: about.len(), when: about.modified().ok() });
        }
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    pub fn bytes(&self) -> u64 {
        self.parts.iter().map(|p| p.bytes).sum()
    }

    /// The folder it is from.
    pub fn from(&self) -> &Path {
        &self.from
    }

    /// Its files: where they are, and as seen from the folder.
    pub fn files(&self) -> impl Iterator<Item = (PathBuf, &Path)> {
        self.parts.iter().map(|p| (self.source(p), p.path.as_path()))
    }

    fn source(&self, part: &Part) -> PathBuf {
        part.from.clone().unwrap_or_else(|| self.from.join(&part.path))
    }

    /// Folders in it with nothing in them.
    pub fn empty(&self) -> impl Iterator<Item = &Path> {
        self.empty.iter().map(|p| p.as_path())
    }

    /// The note for a copy of it: its name, and what it says.
    pub fn note(&self) -> (&'static str, String) {
        (NOTE, self.words(self.bytes()))
    }

    fn words(&self, bytes: u64) -> String {
        let text = "Wusel Engine has made this copy for you alone. It can be deleted: the program does it, or you.\r\n\
            What is in it belongs to its makers: please do not pass it on.";
        format!("{text}\r\n\r\nfrom = {}\r\nbytes = {bytes}\r\n", self.from.display())
    }

    /// Bytes of it that were copied before somebody stopped it.
    pub fn begun(&self, copies: &Path, name: &str) -> u64 {
        let to = copies.join(UNFINISHED).join(name);
        if !to.is_dir() {
            return 0;
        }
        self.parts.iter().filter(|p| p.is_at(&to)).map(|p| p.bytes).sum()
    }

    /// Copies everything that is not there yet, and gives it its place when it is complete:
    /// `place`, a folder that is not there yet. `copies`: the folder for all copies.
    pub fn carry(&self, copies: &Path, name: &str, place: &Path, watch: &Watch) -> Result<()> {
        let to = copies.join(UNFINISHED).join(name);
        std::fs::create_dir_all(&to)?;
        self.empty.iter().try_for_each(|e| std::fs::create_dir_all(to.join(e)))?;
        let mut list = List::default();
        for p in &self.parts {
            watch.go_on()?;
            let file = to.join(&p.path);
            // (from an earlier time)
            let sum = if p.is(&file) { sum_of(&file, watch)? } else { self.one(p, &file, watch)? };
            list.note(&to, &p.path, sum);
        }
        list.write(&to)?;
        crate::replace(&to.join(NOTE), self.note().1.as_bytes())?;
        place.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        if place.exists() {
            return Err(ErrorKind::AlreadyExists.into());
        }
        crate::rename(&to, place)?;
        // (if it ends right here, the next look at it does the rest)
        list.lock(place);
        _ = std::fs::remove_dir(copies.join(UNFINISHED));
        Ok(())
    }

    /// Brings into a folder that is in use what it does not have yet. Of two files with the same
    /// name the newer one keeps it; the other one stays only with `both`, with a number behind its
    /// name. Nothing else that is there is touched.
    pub fn bring(&self, to: &Path, both: bool, watch: &Watch) -> Result<()> {
        self.bring_and(to, both, watch, &mut |_, _| {})
    }

    /// `came`: hears of each file that has come, and its sum.
    fn bring_and(&self, to: &Path, both: bool, watch: &Watch, came: &mut dyn FnMut(&Path, String)) -> Result<()> {
        std::fs::create_dir_all(to)?;
        self.empty.iter().try_for_each(|e| std::fs::create_dir_all(to.join(e)))?;
        for p in &self.parts {
            watch.go_on()?;
            let place = to.join(&p.path);
            let there = std::fs::metadata(&place).ok().filter(|_| !p.is(&place));
            let place = match there {
                None if place.exists() => None,
                None => Some(place),
                Some(t) if p.when.zip(t.modified().ok()).is_some_and(|(ours, theirs)| theirs > ours) => numbered(&place).find(|n| p.is(n) || !n.exists()).filter(|n| both && !n.exists()),
                Some(_) => {
                    if both && let Some(other) = numbered(&place).find(|n| !n.exists()) {
                        crate::rename(&place, &other)?;
                    }
                    Some(place)
                }
            };
            match place {
                Some(place) => {
                    let sum = self.one(p, &place, watch)?;
                    came(place.strip_prefix(to).unwrap_or(&p.path), sum);
                }
                None => _ = watch.done.fetch_add(p.bytes, Ordering::Relaxed),
            }
        }
        Ok(())
    }

    /// The answer: its sum.
    fn one(&self, part: &Part, to: &Path, watch: &Watch) -> Result<String> {
        bring_one(&self.source(part), part.when, to, watch)
    }
}

fn bring_one(from: &Path, when: Option<SystemTime>, to: &Path, watch: &Watch) -> Result<String> {
    let mut name = to.file_name().ok_or(ErrorKind::InvalidInput)?.to_owned();
    name.push(".part");
    let new = to.with_file_name(name);
    let work = || {
        to.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        // (not as a copy of the system's: one from a disc could not be deleted again)
        let (from, mut file) = (File::open(from)?, File::create(&new)?);
        let sum = read(from, watch, |block| file.write_all(block))?;
        if let Some(when) = when {
            _ = file.set_modified(when);
        }
        drop(file);
        crate::rename(&new, to)?;
        Ok(sum)
    };
    work().inspect_err(|_| _ = std::fs::remove_file(&new))
}

/// All of it, in blocks, and its sum.
fn read(mut from: File, watch: &Watch, mut each: impl FnMut(&[u8]) -> Result<()>) -> Result<String> {
    let (mut block, mut sum) = (vec![0; BLOCK], Sha256::new());
    loop {
        let n = match from.read(&mut block) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        sum.update(&block[..n]);
        each(&block[..n])?;
        watch.done.fetch_add(n as u64, Ordering::Relaxed);
        watch.go_on()?;
    }
    Ok(sum.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The sum of a file (SHA-256, in small letters).
pub fn sum_of(file: &Path, watch: &Watch) -> Result<String> {
    read(File::open(file)?, watch, |_| Ok(()))
}

/// `Autumn.sav`: `Autumn (2).sav`, `Autumn (3).sav` …
fn numbered(path: &Path) -> impl Iterator<Item = PathBuf> {
    let part = |p: Option<&std::ffi::OsStr>| p.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let (name, ending) = (part(path.file_stem()), path.extension().map(|e| format!(".{}", part(Some(e)))).unwrap_or_default());
    (2..1000).map(move |n| path.with_file_name(format!("{name} ({n}){ending}")))
}

impl Part {
    fn is_at(&self, folder: &Path) -> bool {
        self.is(&folder.join(&self.path))
    }

    /// Whether this file is a copy of it.
    fn is(&self, file: &Path) -> bool {
        let Ok(there) = std::fs::metadata(file) else { return false };
        there.is_file() && there.len() == self.bytes && self.when.zip(there.modified().ok()).is_none_or(|(a, b)| near(a, b))
    }
}

/// Some sticks know the time only to two seconds.
fn near(a: SystemTime, b: SystemTime) -> bool {
    a.duration_since(b).unwrap_or_else(|e| e.duration()) <= Duration::from_secs(2)
}

// ---- the list, and the lock ----

struct Listed {
    sum: String,
    bytes: u64,
    /// Of the file as it lies there, in seconds since 1970.
    when: u64,
}

/// The files of a copy, by their paths in it, with `/`.
#[derive(Default)]
struct List(BTreeMap<String, Listed>);

fn slashes(path: &Path) -> String {
    path.iter().map(|n| n.to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn seconds(about: &std::fs::Metadata) -> u64 {
    about.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

impl List {
    /// `None`: this copy has none, or half of one.
    fn read(copy: &Path) -> Option<List> {
        let text = String::from_utf8(std::fs::read(copy.join(LIST)).ok()?).ok()?;
        let mut lines = text.lines();
        lines.next().filter(|l| *l == LIST_BEGINS)?;
        let one = |line: &str| {
            let mut parts = line.splitn(4, ' ');
            let (sum, bytes, when) = (parts.next()?.to_owned(), parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            // (nothing outside of the copy, whoever has written this)
            let path = parts.next().filter(|p| !p.contains(['\\', ':']) && p.split('/').all(|n| !matches!(n, "" | "." | "..")))?;
            Some((path.to_owned(), Listed { sum, bytes, when }))
        };
        lines.map(one).collect::<Option<_>>().map(List)
    }

    fn write(&self, copy: &Path) -> Result<()> {
        let lines = self.0.iter().map(|(path, l)| format!("{} {} {} {path}\n", l.sum, l.bytes, l.when));
        crate::replace(&copy.join(LIST), format!("{LIST_BEGINS}\n{}", lines.collect::<String>()).as_bytes())
    }

    fn note(&mut self, copy: &Path, path: &Path, sum: String) {
        let Ok(about) = std::fs::metadata(copy.join(path)) else { return };
        self.0.insert(slashes(path), Listed { sum, bytes: about.len(), when: seconds(&about) });
    }

    fn bytes(&self) -> u64 {
        self.0.values().map(|l| l.bytes).sum()
    }

    fn lock(&self, copy: &Path) {
        self.0.keys().for_each(|p| lock(&copy.join(p)));
    }
}

/// Nobody writes to this file by mistake. (Where a disk does not know such a thing, it stays as it is.)
pub fn lock(file: &Path) {
    set_locked(file, true);
}

/// It may be written to and deleted again.
pub fn unlock(file: &Path) {
    set_locked(file, false);
}

pub fn is_locked(file: &Path) -> bool {
    std::fs::metadata(file).is_ok_and(|m| m.permissions().readonly())
}

fn set_locked(file: &Path, on: bool) {
    let Ok(mut how) = std::fs::metadata(file).map(|m| m.permissions()) else { return };
    if how.readonly() == on {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        how.set_mode(if on { how.mode() & !0o222 } else { how.mode() | 0o200 });
    }
    #[cfg(not(unix))]
    how.set_readonly(on);
    _ = std::fs::set_permissions(file, how);
}

/// Everything in this folder of ours.
pub fn unlock_all(folder: &Path) {
    for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        match e.file_type() {
            Ok(t) if t.is_dir() => unlock_all(&e.path()),
            Ok(t) if t.is_file() => unlock(&e.path()),
            _ => {}
        }
    }
}

/// Whether this disk knows files that are only read.
fn can_lock(copy: &Path) -> bool {
    let file = copy.join(NOTE);
    lock(&file);
    let can = is_locked(&file);
    unlock(&file);
    can
}

/// It has a list, and is locked.
pub fn is_sealed(copy: &Path) -> bool {
    List::read(copy).is_some()
}

/// Makes the list of a copy that was made without one, of these files in it, and locks them. Reads all of them.
pub fn seal(copy: &Path, names: &[PathBuf], watch: &Watch) -> Result<()> {
    origin(copy).ok_or(ErrorKind::NotFound)?;
    let mut list = List::default();
    for p in Plan::new(copy, names).parts {
        watch.go_on()?;
        list.note(copy, &p.path, sum_of(&copy.join(&p.path), watch)?);
    }
    list.write(copy)?;
    list.lock(copy);
    Ok(())
}

/// The files of a copy and their sums, by their paths in it (with `/`). Nothing without a list.
pub fn sums(copy: &Path) -> BTreeMap<String, String> {
    List::read(copy).map(|l| l.0.into_iter().map(|(path, l)| (path, l.sum)).collect()).unwrap_or_default()
}

/// Files that are not as they were when they came, or are not there any more. Only what somebody may have touched is read: by
/// its size and time, or because it is not locked. [`ErrorKind::NotFound`]: it has no list.
pub fn look(copy: &Path, watch: &Watch) -> Result<Vec<String>> {
    let mut list = List::read(copy).ok_or(ErrorKind::NotFound)?;
    let (mut wrong, mut new, locks) = (Vec::new(), false, can_lock(copy));
    for (path, l) in &mut list.0 {
        watch.go_on()?;
        let file = copy.join(path);
        let Some(about) = std::fs::metadata(&file).ok().filter(|m| m.is_file() && m.len() == l.bytes) else {
            wrong.push(path.clone());
            continue;
        };
        let open = locks && !about.permissions().readonly();
        if !open && near(UNIX_EPOCH + Duration::from_secs(l.when), UNIX_EPOCH + Duration::from_secs(seconds(&about))) {
            continue;
        }
        if sum_of(&file, watch)? == l.sum {
            (l.when, new) = (seconds(&about), true);
            lock(&file);
        } else {
            wrong.push(path.clone());
        }
    }
    if new {
        list.write(copy)?;
    }
    Ok(wrong)
}

/// Puts files into a copy in place of those that are not right: the path in it, and where another one lies, which is only
/// taken if `good` says so of its path and sum. The answer: which of them came.
pub fn mend(copy: &Path, all: &[(String, PathBuf)], good: impl Fn(&str, &str) -> bool, watch: &Watch) -> Result<Vec<String>> {
    let mut list = List::read(copy).ok_or(ErrorKind::NotFound)?;
    let mut came: Vec<String> = Vec::new();
    let mut work = || {
        for (path, from) in all {
            watch.go_on()?;
            if came.contains(path) || !from.is_file() || !good(path, &sum_of(from, watch)?) {
                continue;
            }
            let to = copy.join(path);
            unlock(&to);
            let when = std::fs::metadata(from).and_then(|m| m.modified()).ok();
            let sum = bring_one(from, when, &to, watch)?;
            list.note(copy, Path::new(path), sum);
            lock(&to);
            came.push(path.clone());
        }
        Ok(())
    };
    let done = work();
    if !came.is_empty() {
        list.write(copy)?;
        note_size(copy, list.bytes())?;
    }
    done.map(|()| came)
}

/// Its note says so many bytes.
fn note_size(copy: &Path, bytes: u64) -> Result<()> {
    let from = origin(copy).ok_or(ErrorKind::NotFound)?.from;
    crate::replace(&copy.join(NOTE), Plan { from, ..Plan::default() }.words(bytes).as_bytes())
}

/// Where a copy is from, and how large it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Origin {
    pub from: PathBuf,
    pub bytes: u64,
}

/// `None`: this folder is no copy of ours.
pub fn origin(copy: &Path) -> Option<Origin> {
    let text = String::from_utf8_lossy(&std::fs::read(copy.join(NOTE)).ok()?).into_owned();
    let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.trim_start().strip_prefix('=').map(|v| v.trim().to_owned()));
    Some(Origin { from: value("from")?.into(), bytes: value("bytes").and_then(|b| b.parse().ok()).unwrap_or(0) })
}

/// Brings what a copy of ours lacks ([`Plan::bring`]). Its note says how large it is afterwards: also when somebody
/// has stopped that in the middle, for what came until then is not counted another time.
pub fn fill(copy: &Path, plan: &Plan, watch: &Watch) -> Result<()> {
    origin(copy).ok_or(ErrorKind::NotFound)?;
    let mut list = List::read(copy);
    plan.parts.iter().for_each(|p| unlock(&copy.join(&p.path)));
    let mut came = |path: &Path, sum: String| list.iter_mut().for_each(|l| l.note(copy, path, sum.clone()));
    let brought = plan.bring_and(copy, false, watch, &mut came);
    let noted = match &list {
        Some(l) => {
            l.lock(copy);
            l.write(copy).and_then(|()| note_size(copy, l.bytes()))
        }
        // (one from an earlier version, before it is sealed)
        None => std::fs::read_dir(copy).and_then(|all| {
            let names: Vec<PathBuf> = all.flatten().map(|e| e.file_name().into()).collect();
            note_size(copy, Plan::new(copy, &names).bytes())
        }),
    };
    // (what went wrong first says why)
    brought.and(noted)
}

/// All copies in this folder.
pub fn all(copies: &Path) -> Vec<(PathBuf, Origin)> {
    let folders = std::fs::read_dir(copies).into_iter().flatten().flatten().map(|e| e.path());
    let mut all: Vec<_> = folders.filter_map(|f| Some((f.clone(), origin(&f)?))).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

/// Deletes a copy of ours, and nothing that is not one. At once out of sight: nobody reads half
/// of it.
pub fn remove(copies: &Path, copy: &Path) -> Result<()> {
    if origin(copy).is_none() {
        return Err(Error::new(ErrorKind::PermissionDenied, format!("{} is not ours", copy.display())));
    }
    let away = copies.join(UNFINISHED).join(format!("gone-{}", std::process::id()));
    std::fs::create_dir_all(copies.join(UNFINISHED))?;
    crate::rename(copy, &away)?;
    unlock_all(&away);
    let done = std::fs::remove_dir_all(away);
    _ = std::fs::remove_dir(copies.join(UNFINISHED));
    _ = std::fs::remove_dir(copies);
    done
}

/// Deletes what is not complete.
pub fn clear(copies: &Path) -> Result<()> {
    unlock_all(&copies.join(UNFINISHED));
    let done = match std::fs::remove_dir_all(copies.join(UNFINISHED)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    };
    _ = std::fs::remove_dir(copies);
    done
}

/// Bytes that still fit where this folder is (or will be), if the system can tell.
pub fn room(folder: &Path) -> Option<u64> {
    free(folder.ancestors().find(|f| f.is_dir())?)
}

#[cfg(unix)]
fn free(folder: &Path) -> Option<u64> {
    let all = rustix::fs::statvfs(folder).ok()?;
    Some(all.f_bavail.saturating_mul(all.f_frsize))
}

#[cfg(windows)]
fn free(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(folder: *const u16, ours: *mut u64, all: *mut u64, free: *mut u64) -> i32;
    }
    // (a network drive wants a `\` at the end)
    let name: Vec<u16> = folder.join("").as_os_str().encode_wide().chain([0]).collect();
    let mut ours = 0;
    // SAFETY: the name ends with 0, `ours` is one number, the others are not asked for
    let known = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut ours, std::ptr::null_mut(), std::ptr::null_mut()) } != 0;
    known.then_some(ours)
}

#[cfg(not(any(unix, windows)))]
fn free(_folder: &Path) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(folder: &Path, files: &[(&str, usize)]) {
        for (name, bytes) in files {
            let path = folder.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, vec![7; *bytes]).unwrap();
        }
    }

    /// The note says how large a copy is, also when what it lacked came in two parts because somebody stopped it.
    #[test]
    fn a_copy_that_was_filled_in_two_parts() {
        let dir = std::env::temp_dir().join(format!("wusel-fill-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        let (game, copies) = (dir.join("game"), dir.join("copies"));
        write(&game, &[("a", 10), ("films/b", 200), ("films/c", 3000)]);
        let place = copies.join("Game");
        Plan::new(&game, &["a".into()]).carry(&copies, "Game", &place, &Watch::default()).unwrap();
        assert_eq!(origin(&place).unwrap().bytes, 10);
        // (the first file comes, then somebody stops it)
        let first = Plan::new(&game, &[PathBuf::from("films/b")]);
        fill(&place, &first, &Watch::default()).unwrap();
        let (stopped, all) = (Watch::default(), Plan::new(&game, &["films".into()]));
        stopped.stop.store(true, Ordering::Relaxed);
        assert_eq!(fill(&place, &all, &stopped).unwrap_err().kind(), ErrorKind::Interrupted);
        assert_eq!(origin(&place).unwrap().bytes, 210);
        fill(&place, &all, &Watch::default()).unwrap();
        assert_eq!(origin(&place).unwrap(), Origin { from: game, bytes: 3210 });
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Whatever somebody does to a locked copy is found, and the right files come back from the game; what they have put
    /// beside them stays.
    #[test]
    fn a_locked_copy() {
        let dir = std::env::temp_dir().join(format!("wusel-locked-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        let (game, copies, watch) = (dir.join("game"), dir.join("copies"), Watch::default());
        write(&game, &[("Größe/a b", 10), ("films/b", 200), ("films/c", 3000), ("d", 4)]);
        let place = copies.join("Game");
        Plan::new(&game, &["Größe".into(), "films".into(), "d".into()]).carry(&copies, "Game", &place, &watch).unwrap();
        let all = ["Größe/a b", "d", "films/b", "films/c"];
        assert!(is_sealed(&place) && all.iter().all(|f| is_locked(&place.join(f)) && !is_locked(&game.join(f))));
        assert_eq!(sums(&place).into_keys().collect::<Vec<_>>(), all);
        if cfg!(windows) {
            // (whoever is root on Linux may write everywhere)
            assert!(std::fs::write(place.join("d"), "mine").is_err());
        }
        assert!(look(&place, &watch).unwrap().is_empty());

        // unlocked and as it was; changed, with the same size and time; another size; gone; something new
        let when = std::fs::metadata(place.join("films/b")).unwrap().modified().unwrap();
        ["Größe/a b", "films/b", "films/c", "d"].iter().for_each(|f| unlock(&place.join(f)));
        std::fs::write(place.join("films/b"), [8; 200]).unwrap();
        File::options().write(true).open(place.join("films/b")).unwrap().set_modified(when).unwrap();
        std::fs::write(place.join("films/c"), "short").unwrap();
        std::fs::remove_file(place.join("d")).unwrap();
        std::fs::write(place.join("films/mine"), "mine").unwrap();
        let wrong = look(&place, &watch).unwrap();
        assert_eq!(wrong, ["d", "films/b", "films/c"]);
        assert!(is_locked(&place.join("Größe/a b")), "nothing was wrong with it");

        // the game itself has another `d` by now
        std::fs::write(game.join("d"), "else").unwrap();
        let known = sums(&place);
        let from: Vec<_> = wrong.iter().map(|w| (w.clone(), game.join(w))).collect();
        assert_eq!(mend(&place, &from, |path, sum| known[path] == sum, &watch).unwrap(), ["films/b", "films/c"]);
        assert_eq!(look(&place, &watch).unwrap(), ["d"]);
        assert!(is_locked(&place.join("films/b")) && !is_locked(&place.join("films/mine")));
        write(&game, &[("d", 4)]);
        assert_eq!(mend(&place, &from, |path, sum| known[path] == sum, &watch).unwrap().len(), 3);
        assert!(look(&place, &watch).unwrap().is_empty());
        assert_eq!(origin(&place).unwrap().bytes, 3214);

        // one of an earlier version has no list
        std::fs::remove_file(place.join(LIST)).unwrap();
        unlock_all(&place);
        assert_eq!(look(&place, &watch).unwrap_err().kind(), ErrorKind::NotFound);
        seal(&place, &["films".into(), "d".into()], &watch).unwrap();
        assert!(look(&place, &watch).unwrap().is_empty() && is_locked(&place.join("d")) && !is_locked(&place.join("Größe/a b")));
        // half a list is none, and nothing outside of the copy is believed
        std::fs::write(place.join(LIST), format!("{LIST_BEGINS}\nabc 4 5 ../d\n")).unwrap();
        assert!(!is_sealed(&place));
        remove(&copies, &place).unwrap();
        assert!(!copies.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn two_folders_come_together() {
        let top = std::env::temp_dir().join(format!("wusel-bring-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&top);
        let (from, to) = (top.join("stick"), top.join("computer"));
        // (bytes tell which one it is; the hours say how old)
        let put = |folder: &Path, name: &str, bytes: usize, hours: u64| {
            write(folder, &[(name, bytes)]);
            let when = SystemTime::now() - Duration::from_secs(3600 * hours);
            File::options().write(true).open(folder.join(name)).unwrap().set_modified(when).unwrap();
        };
        for (name, stick, computer) in [("only.sav", Some((1, 5)), None), ("same.sav", Some((2, 5)), Some((2, 5))), ("network/a.sav", Some((3, 1)), Some((4, 9))), ("b", Some((5, 9)), Some((6, 1))), ("mine.sav", None, Some((7, 1)))] {
            stick.into_iter().for_each(|(bytes, hours)| put(&from, name, bytes, hours));
            computer.into_iter().for_each(|(bytes, hours)| put(&to, name, bytes, hours));
        }
        let plan = Plan::new(&from, &["".into()]);
        let sizes = |folder: &Path| {
            let all = Plan::new(folder, &["".into()]);
            all.parts.iter().map(|p| (p.path.display().to_string().replace('\\', "/"), p.bytes)).collect::<Vec<_>>()
        };
        let of = |all: &[(&str, u64)]| all.iter().map(|(n, b)| (n.to_string(), *b)).collect::<Vec<_>>();
        // (a second time changes nothing)
        for _ in 0..2 {
            let watch = Watch::default();
            plan.bring(&to, true, &watch).unwrap();
            assert_eq!(watch.done.into_inner(), plan.bytes());
            assert_eq!(sizes(&to), of(&[("b", 6), ("b (2)", 5), ("mine.sav", 7), ("network/a (2).sav", 4), ("network/a.sav", 3), ("only.sav", 1), ("same.sav", 2)]));
        }
        // settings: the newer ones, and no others
        let other = top.join("other");
        put(&other, "b", 8, 1);
        put(&other, "network/a.sav", 9, 9);
        plan.bring(&other, false, &Watch::default()).unwrap();
        assert_eq!(sizes(&other), of(&[("b", 8), ("network/a.sav", 3), ("only.sav", 1), ("same.sav", 2)]));
        assert_eq!(sizes(&from), of(&[("b", 5), ("network/a.sav", 3), ("only.sav", 1), ("same.sav", 2)]));
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn what_another_folder_adds() {
        let top = std::env::temp_dir().join(format!("wusel-and-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&top);
        let (one, other, copies) = (top.join("one"), top.join("other"), top.join("games"));
        write(&one, &[("DATA/a", 1), ("Worlds/mine.swd", 2)]);
        write(&other, &[("CD.gog", 30), ("maps/mine.swd", 9), ("maps/theirs.swd", 4)]);
        let plan = Plan::new(&one, &["DATA".into(), "Worlds".into()]);
        let plan = plan.and(Plan::new(&other, &["CD.gog".into()]), Path::new("")).and(Plan::new(&other.join("maps"), &["".into()]), Path::new("Worlds"));
        plan.carry(&copies, "II", &copies.join("II"), &Watch::default()).unwrap();
        let size = |name: &str| std::fs::metadata(copies.join("II").join(name)).map(|m| m.len()).ok();
        assert_eq!(["CD.gog", "DATA/a", "Worlds/mine.swd", "Worlds/theirs.swd"].map(size), [Some(30), Some(1), Some(2), Some(4)]);
        assert_eq!(all(&copies), [(copies.join("II"), Origin { from: one, bytes: 37 })]);
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn stops_goes_on_and_goes_away() {
        let top = std::env::temp_dir().join(format!("wusel-carry-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&top);
        let (from, copies) = (top.join("Spiele").join("Größe"), top.join("games"));
        write(&from, &[("Gfx/1.gfx", 1000), ("Gfx/2.gfx", 2000), ("Map/User/a.map", 30), ("setup.exe", 5000)]);
        std::fs::create_dir_all(from.join("Map/Empty")).unwrap();
        let plan = Plan::new(&from, &["Gfx".into(), "Map".into(), "not there".into(), "Gfx/1.gfx".into()]);
        assert_eq!((plan.parts.len(), plan.bytes(), plan.begun(&copies, "IV")), (3, 3030, 0));

        // stopped at once, and after the first file
        let watch = Watch { stop: true.into(), ..Watch::default() };
        let place = copies.join("IV");
        assert_eq!(plan.carry(&copies, "IV", &place, &watch).unwrap_err().kind(), ErrorKind::Interrupted);
        plan.one(&plan.parts[0], &copies.join(UNFINISHED).join("IV").join("Gfx/1.gfx"), &Watch::default()).unwrap();
        assert_eq!(plan.begun(&copies, "IV"), 1000);
        assert!(all(&copies).is_empty() && !place.exists(), "half a copy is none");

        let watch = Watch::default();
        plan.carry(&copies, "IV", &place, &watch).unwrap();
        assert_eq!(watch.done.into_inner(), 3030);
        assert!(place.join("Map/User/a.map").is_file() && place.join("Map/Empty").is_dir() && !place.join("setup.exe").exists() && !copies.join(UNFINISHED).exists());
        assert_eq!(all(&copies), [(place.clone(), Origin { from: from.clone(), bytes: 3030 })]);
        assert_eq!(std::fs::metadata(place.join("Gfx/2.gfx")).unwrap().modified().unwrap(), std::fs::metadata(from.join("Gfx/2.gfx")).unwrap().modified().unwrap());
        // what is there is not written over
        assert_eq!(plan.carry(&copies, "IV", &place, &Watch::default()).unwrap_err().kind(), ErrorKind::AlreadyExists);

        // never what is not ours
        assert!(remove(&copies, &from).is_err() && from.join("setup.exe").is_file());
        clear(&copies).unwrap();
        remove(&copies, &place).unwrap();
        assert!(!copies.exists() && from.join("Gfx/2.gfx").is_file());
        clear(&copies).unwrap();
        assert!(room(&copies).is_some_and(|b| b > 0));
        std::fs::remove_dir_all(&top).unwrap();
    }
}
