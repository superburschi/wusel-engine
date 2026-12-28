// SPDX-License-Identifier: GPL-3.0-or-later

//! Our own files, which are free for everybody: pictures of grounds, and models of what grows and lies about.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use wusel_model::{Model, Picture, glb};

use crate::set::{Set, Thing};

type Read = dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync;

/// Where they are: in a folder, or in a program itself.
#[derive(Clone)]
pub struct Files(Arc<Read>);

impl Files {
    /// `read` gets a name such as `things/oak.glb`.
    pub fn new(read: impl Fn(&str) -> Option<Vec<u8>> + Send + Sync + 'static) -> Files {
        Files(Arc::new(read))
    }

    pub fn folder(folder: impl AsRef<Path>) -> Files {
        let folder = folder.as_ref().to_owned();
        Files::new(move |name| std::fs::read(folder.join(name)).ok())
    }

    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        (self.0)(name)
    }

    pub fn picture(&self, name: &str) -> Result<Picture> {
        let file = self.read(name).with_context(|| format!("no {name}"))?;
        let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info()?;
        let mut bytes = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut bytes)?;
        bytes.truncate(info.buffer_size());
        let rgba = match info.color_type {
            png::ColorType::Rgba => bytes,
            png::ColorType::Rgb => bytes.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
            other => anyhow::bail!("{name}: {other:?}"),
        };
        Ok(Picture::new(info.width, info.height, rgba))
    }
}

/// Trees, bushes, rocks, flowers, mushrooms …: whatever is called [`Thing::Named`].
pub struct Free(Files);

impl Free {
    pub fn new(files: Files) -> Free {
        Free(files)
    }
}

impl Set for Free {
    fn name(&self) -> &str {
        "free models"
    }

    fn thing(&self, thing: Thing) -> Result<Option<Model>> {
        let Thing::Named(name) = thing else { return Ok(None) };
        let Some(file) = self.0.read(&format!("things/{name}.glb")) else { return Ok(None) };
        let mut model = glb::read(&file).with_context(|| name.to_owned())?;
        model.trim();
        Ok(Some(model))
    }
}
