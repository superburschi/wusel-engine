// SPDX-License-Identifier: GPL-3.0-or-later

//! The `data` folder of an installation: files by name, however their case is written.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use wusel_model::Picture;

use crate::{Error, Key, Result, picture, wrap};

pub struct Data {
    key: Key,
    /// By path from `data`, lower case, `/` between folders
    files: HashMap<String, PathBuf>,
    /// Those that were read, for the next one who wants them
    pictures: Mutex<HashMap<String, Arc<Picture>>>,
}

/// A file's name as it is compared with others.
pub(crate) fn plain(name: &str) -> String {
    name.replace('\\', "/").to_lowercase()
}

fn load(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|e| Error::Io(path.into(), e))
}

fn list(folder: &Path, name: &str, files: &mut HashMap<String, PathBuf>) -> Result<()> {
    let io = |e| Error::Io(folder.into(), e);
    for entry in std::fs::read_dir(folder).map_err(io)? {
        let entry = entry.map_err(io)?;
        let path = entry.path();
        let own = entry.file_name().to_string_lossy().to_lowercase();
        let own = if name.is_empty() { own } else { format!("{name}/{own}") };
        if path.is_dir() {
            list(&path, &own, files)?;
        } else {
            files.insert(own, path);
        }
    }
    Ok(())
}

impl Data {
    /// Opens the game's folder (or its `data`) and finds out the key of its files.
    pub fn open(folder: impl AsRef<Path>) -> Result<Data> {
        let folder = folder.as_ref();
        let mut files = HashMap::new();
        let inner = ["data", "Data", "DATA"].map(|d| folder.join(d));
        let folder = inner.iter().find(|d| d.is_dir()).map_or(folder, |d| d);
        list(folder, "", &mut files)?;
        let key = find_key(&files)?;
        Ok(Data { key, files, pictures: Default::default() })
    }

    fn path(&self, name: &str) -> Option<&Path> {
        self.files.get(&plain(name)).map(PathBuf::as_path)
    }

    pub fn has(&self, name: &str) -> bool {
        self.path(name).is_some()
    }

    /// The contents of a file, by its path from `data`.
    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let path = self.path(name).ok_or_else(|| Error::Missing(name.into()))?;
        let file = load(path)?;
        Ok(self.key.unwrap(name, &file)?.into_owned())
    }

    /// A picture, by its path from `data`. It is kept until [`Data::forget`].
    pub fn picture(&self, name: &str) -> Result<Arc<Picture>> {
        self.painted(name, "", |_| ())
    }

    /// One that is changed after it was read; `how` is the name of that.
    pub(crate) fn painted(&self, name: &str, how: &str, change: impl FnOnce(&mut Picture)) -> Result<Arc<Picture>> {
        let key = format!("{}{how}", plain(name));
        if let Some(there) = self.pictures.lock().unwrap().get(&key) {
            return Ok(there.clone());
        }
        let mut picture = picture::parse(name, self.read(name)?)?;
        change(&mut picture);
        // (somebody else may have been faster: there is only one of each)
        Ok(self.pictures.lock().unwrap().entry(key).or_insert_with(|| picture.into()).clone())
    }

    /// Doesn't keep pictures any longer that were read. They are large, and later ones are read again.
    pub fn forget(&self) {
        self.pictures.lock().unwrap().clear();
    }

    /// Where the texture is that the model `model` names: in its own folder, or with the buildings.
    pub fn texture(&self, model: &str, texture: &str) -> Option<String> {
        let folder = model.rfind(['/', '\\']).map_or("", |end| &model[..end]);
        let places = [folder, "buildings"].map(|folder| format!("{folder}/{texture}"));
        places.into_iter().find(|name| self.has(name))
    }

    /// All files as `folder/name.ending`, lower case, in order.
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.files.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }
}

/// Small files tell the key, a map proves it (see [`Key::find`]).
fn find_key(files: &HashMap<String, PathBuf>) -> Result<Key> {
    let mut maps = Vec::new();
    let mut small = Vec::new();
    for (name, path) in files {
        let Ok(size) = path.metadata().map(|m| m.len()) else { continue };
        if name.ends_with(".s2m") {
            maps.push((size, name, path));
        } else if size < 8 << 10 {
            small.push((size, name, path));
        }
    }
    maps.sort_unstable();
    small.sort_unstable();
    let some = maps.iter().take(1).chain(&small);
    let wrapped = some.filter_map(|(_, name, path)| {
        let file = load(path).ok()?;
        wrap::is_wrapped(&file).then_some((name, file))
    });
    Key::find(wrapped)
}
