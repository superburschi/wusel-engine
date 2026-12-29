// SPDX-License-Identifier: GPL-3.0-or-later

//! Model files. A file describes its own contents: every object comes with a type that
//! names its members. [`File::root`] is the way in, [`Object`] looks up members by name.

use std::collections::HashMap;

use crate::{Error, Result, oodle, u32_at};

const MARK: [u8; 16] = *b"\xB8\x67\xB0\xCA\xF8\x6D\xB1\x0F\x84\x72\x8C\x7E\x5E\x19\x00\x1E";
/// The places in the header count from here.
const BASE: usize = 32;
const SECTION: usize = 44;
const MEMBER: usize = 32;
const LARGEST_SECTION: usize = 128 << 20;
/// Objects within objects, members of a type: far more than any file has.
const DEEPEST: usize = 16;
const MOST_MEMBERS: usize = 256;

type Place = (u32, u32);

struct Section {
    data: Vec<u8>,
    pointers: HashMap<u32, Place>,
}

pub struct File {
    sections: Vec<Section>,
    root: (Place, Place),
}

/// What a member is, see [`Field`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Inline,
    Pointer,
    Array,
    PointerArray,
    Variant,
    VariantArray,
    Text,
    Transform,
    F32,
    I8,
    U8,
    I8Norm,
    U8Norm,
    I16,
    U16,
    I16Norm,
    U16Norm,
    I32,
    U32,
    F16,
    Empty,
}

impl Kind {
    fn new(number: u32) -> Option<Kind> {
        use Kind::*;
        const KINDS: [Option<Kind>; 23] = [
            None, Some(Inline), Some(Pointer), Some(Array), Some(PointerArray), Some(Variant),
            None, Some(VariantArray), Some(Text), Some(Transform), Some(F32), Some(I8), Some(U8),
            Some(I8Norm), Some(U8Norm), Some(I16), Some(U16), Some(I16Norm), Some(U16Norm),
            Some(I32), Some(U32), Some(F16), Some(Empty),
        ];
        KINDS.get(number as usize).copied().flatten()
    }

    fn size(self) -> usize {
        use Kind::*;
        match self {
            Inline => 0,
            I8 | U8 | I8Norm | U8Norm => 1,
            I16 | U16 | I16Norm | U16Norm | F16 => 2,
            Pointer | Text | F32 | I32 | U32 | Empty => 4,
            Array | PointerArray | Variant => 8,
            VariantArray => 12,
            Transform => 68,
        }
    }
}

/// A member of a type.
#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub kind: Kind,
    /// How many of it in a row
    pub count: usize,
    /// Where in the object
    pub at: usize,
    of: Option<Place>,
}

/// An object in the file, seen as its type says.
#[derive(Clone, Copy)]
pub struct Object<'a> {
    file: &'a File,
    of: Place,
    at: Place,
}

/// Objects of one type in a row.
pub struct Row<'a> {
    pub fields: Vec<Field>,
    pub count: usize,
    size: usize,
    data: &'a [u8],
}

impl File {
    pub fn parse(file: &[u8]) -> Result<File> {
        let short = Error::Damaged("model file too short");
        if !file.starts_with(&MARK) {
            return Err(Error::Damaged("not a model file"));
        }
        let head = |i: usize| u32_at(file, BASE + 4 * i);
        let head: Option<Vec<u32>> = (0..9).map(head).collect();
        let Some(head) = head else { return Err(short) };
        if head[0] != 6 {
            return Err(Error::Damaged("model file of another version"));
        }
        let (table, count) = (BASE + head[3] as usize, head[4] as usize);
        let table = file.get(table..).ok_or(short)?;
        if count > table.len() / SECTION {
            return Err(Error::Damaged("model file too short"));
        }
        let sections = table.chunks_exact(SECTION).take(count);
        let sections = sections.map(|entry| section(file, entry)).collect::<Result<_>>()?;
        Ok(File { sections, root: ((head[5], head[6]), (head[7], head[8])) })
    }

    /// The object that holds everything.
    pub fn root(&self) -> Object<'_> {
        Object { file: self, of: self.root.0, at: self.root.1 }
    }

    /// The contents of a section, for tests.
    pub fn section(&self, number: usize) -> Option<&[u8]> {
        self.sections.get(number).map(|s| s.data.as_slice())
    }

    fn data(&self, (section, at): Place) -> &[u8] {
        let section = self.sections.get(section as usize);
        section.and_then(|s| s.data.get(at as usize..)).unwrap_or(&[])
    }

    fn u32(&self, (section, at): Place, more: usize) -> Option<u32> {
        u32_at(self.data((section, at)), more)
    }

    fn pointer(&self, (section, at): Place, more: usize) -> Option<Place> {
        let at = at.checked_add(more as u32)?;
        self.sections.get(section as usize)?.pointers.get(&at).copied()
    }

    fn text(&self, at: Place) -> String {
        let data = self.data(at);
        let end = data.iter().position(|&b| b == 0).unwrap_or(0);
        data[..end].iter().map(|&b| char::from(b)).collect()
    }

    /// The members of a type and the size of an object of it.
    fn fields(&self, of: Place, depth: usize) -> Result<(Vec<Field>, usize)> {
        if depth > DEEPEST {
            return Err(Error::Damaged("types within themselves in a model file"));
        }
        let mut fields = Vec::new();
        let mut size = 0usize;
        for i in 0..MOST_MEMBERS {
            let entry = (of.0, of.1.saturating_add((i * MEMBER) as u32));
            let number = self.u32(entry, 0).ok_or(Error::Damaged("type without an end"))?;
            if number == 0 {
                return Ok((fields, size));
            }
            let kind = Kind::new(number).ok_or(Error::Damaged("unknown kind of member"))?;
            let sub = self.pointer(entry, 8);
            let one = match (kind, sub) {
                (Kind::Inline, Some(sub)) => self.fields(sub, depth + 1)?.1,
                _ => kind.size(),
            };
            let count = self.u32(entry, 12).unwrap_or(0).max(1) as usize;
            let name = self.pointer(entry, 4).map(|at| self.text(at)).unwrap_or_default();
            fields.push(Field { name, kind, count, at: size, of: sub });
            size = (count.checked_mul(one))
                .and_then(|all| size.checked_add(all))
                .filter(|&size| size < LARGEST_SECTION)
                .ok_or(Error::Damaged("type too large"))?;
        }
        Err(Error::Damaged("type without an end"))
    }
}

fn section(file: &[u8], entry: &[u8]) -> Result<Section> {
    let number = |i: usize| u32_at(entry, 4 * i).unwrap_or(0) as usize;
    let part = |at: usize, len: usize| {
        let end = at.checked_add(len);
        let part = end.and_then(|end| file.get(at..end));
        part.ok_or(Error::Damaged("section past the end of a model file"))
    };
    let (packing, packed, size) = (number(0), part(number(1), number(2))?, number(3));
    if size > LARGEST_SECTION {
        return Err(Error::Damaged("section too large"));
    }
    let data = match packing {
        0 => packed.to_vec(),
        2 => oodle::unpack(packed, [number(5), number(6)], size)?,
        _ => return Err(Error::Damaged("section with another packing")),
    };
    let count = number(8).checked_mul(12).ok_or(Error::Damaged("too many pointers"))?;
    let pointers = part(number(7), count)?.chunks_exact(12);
    let pointers = pointers.filter_map(|entry| {
        Some((u32_at(entry, 0)?, (u32_at(entry, 4)?, u32_at(entry, 8)?)))
    });
    Ok(Section { data, pointers: pointers.collect() })
}

impl<'a> Object<'a> {
    pub fn fields(&self) -> Result<Vec<Field>> {
        Ok(self.file.fields(self.of, 0)?.0)
    }

    /// The member called `name` and its place.
    fn member(&self, name: &str) -> Option<(Field, Place)> {
        let mut fields = self.fields().ok()?;
        let field = fields.swap_remove(fields.iter().position(|f| f.name == name)?);
        let at = (self.at.0, self.at.1.checked_add(field.at as u32)?);
        Some((field, at))
    }

    fn with(&self, of: Option<Place>, at: Option<Place>) -> Option<Object<'a>> {
        Some(Object { file: self.file, of: of?, at: at? })
    }

    /// An object in this one or one it points to.
    pub fn object(&self, name: &str) -> Option<Object<'a>> {
        let (field, at) = self.member(name)?;
        match field.kind {
            Kind::Inline => self.with(field.of, Some(at)),
            Kind::Pointer => self.with(field.of, self.file.pointer(at, 0)),
            Kind::Variant => self.with(self.file.pointer(at, 0), self.file.pointer(at, 4)),
            _ => None,
        }
    }

    pub fn text(&self, name: &str) -> Option<String> {
        let (field, at) = self.member(name)?;
        let to = self.file.pointer(at, 0).filter(|_| field.kind == Kind::Text)?;
        Some(self.file.text(to))
    }

    /// The numbers of a member, however they are stored.
    pub fn numbers(&self, name: &str) -> Option<Vec<f32>> {
        let (field, at) = self.member(name)?;
        let data = self.file.data(at);
        (0..field.count).map(|i| number(field.kind, data, i)).collect()
    }

    pub fn number(&self, name: &str) -> Option<f32> {
        self.numbers(name)?.first().copied()
    }

    pub fn integer(&self, name: &str) -> Option<i32> {
        let (field, at) = self.member(name)?;
        let whole = matches!(field.kind, Kind::I32 | Kind::U32);
        self.file.u32(at, 0).filter(|_| whole).map(|v| v as i32)
    }

    /// Place, turn (x y z w) and 3×3 numbers of a transform.
    pub fn transform(&self, name: &str) -> Option<([f32; 3], [f32; 4], [f32; 9])> {
        let (field, at) = self.member(name)?;
        let data = self.file.data(at).get(4..68).filter(|_| field.kind == Kind::Transform)?;
        let n = |i| number(Kind::F32, data, i).unwrap_or(0.0);
        let turn = std::array::from_fn(|i| n(3 + i));
        Some((std::array::from_fn(n), turn, std::array::from_fn(|i| n(7 + i))))
    }

    /// The objects of an array, or none.
    pub fn objects(&self, name: &str) -> Vec<Object<'a>> {
        self.try_objects(name).unwrap_or_default()
    }

    fn try_objects(&self, name: &str) -> Option<Vec<Object<'a>>> {
        let (field, at) = self.member(name)?;
        let file = self.file;
        let (of, count, first) = match field.kind {
            Kind::Array | Kind::PointerArray => {
                (field.of?, file.u32(at, 0)? as usize, file.pointer(at, 4)?)
            }
            Kind::VariantArray => {
                (file.pointer(at, 0)?, file.u32(at, 4)? as usize, file.pointer(at, 8)?)
            }
            _ => return None,
        };
        let size = match field.kind {
            Kind::PointerArray => 4,
            _ => file.fields(of, 0).ok()?.1.max(1),
        };
        // Never more than there is room for
        let count = count.min(file.data(first).len() / size);
        let places = (0..count).map(|i| (first.0, first.1 + (i * size) as u32));
        let objects = places.filter_map(|at| match field.kind {
            Kind::PointerArray => self.with(Some(of), file.pointer(at, 0)),
            _ => self.with(Some(of), Some(at)),
        });
        Some(objects.collect())
    }

    /// An array as a whole, for the many small objects of a mesh.
    pub fn row(&self, name: &str) -> Option<Row<'a>> {
        let (field, at) = self.member(name)?;
        let file = self.file;
        let (of, count, first) = match field.kind {
            Kind::Array => (field.of?, file.u32(at, 0)?, file.pointer(at, 4)?),
            Kind::VariantArray => (file.pointer(at, 0)?, file.u32(at, 4)?, file.pointer(at, 8)?),
            _ => return None,
        };
        let (fields, size) = file.fields(of, 0).ok()?;
        let count = count as usize;
        let data = file.data(first).get(..count.checked_mul(size)?)?;
        Some(Row { fields, count, size, data })
    }
}

impl Row<'_> {
    /// The first `N` numbers of a member in every object, 0 where it has fewer. `None` without such a member.
    pub fn numbers<const N: usize>(&self, name: &str) -> Option<Vec<[f32; N]>> {
        let field = self.fields.iter().find(|f| f.name == name)?;
        let objects = self.data.chunks_exact(self.size.max(1));
        let read = |object: &[u8]| {
            let data = object.get(field.at..).unwrap_or(&[]);
            std::array::from_fn(|i| {
                let there = i < field.count;
                there.then(|| number(field.kind, data, i)).flatten().unwrap_or(0.0)
            })
        };
        Some(objects.map(read).collect())
    }

    /// The first member of every object as whole numbers without a sign.
    pub fn integers(&self) -> Vec<u32> {
        let wide = self.size;
        let objects = self.data.chunks_exact(wide.max(1));
        objects
            .map(|o| match wide {
                2 => u16::from_le_bytes([o[0], o[1]]).into(),
                _ => u32_at(o, 0).unwrap_or(0),
            })
            .collect()
    }
}

/// Number `i` of a row of numbers of one kind.
fn number(kind: Kind, data: &[u8], i: usize) -> Option<f32> {
    let size = kind.size();
    let data = data.get(i * size..(i + 1) * size)?;
    let short = || u16::from_le_bytes([data[0], data[1]]);
    Some(match kind {
        Kind::F32 => f32::from_bits(u32_at(data, 0)?),
        Kind::I32 => u32_at(data, 0)? as i32 as f32,
        Kind::U32 => u32_at(data, 0)? as f32,
        Kind::I8 => f32::from(data[0] as i8),
        Kind::U8 => f32::from(data[0]),
        Kind::I8Norm => (f32::from(data[0] as i8) / 127.0).max(-1.0),
        Kind::U8Norm => f32::from(data[0]) / 255.0,
        Kind::I16 => f32::from(short() as i16),
        Kind::U16 => f32::from(short()),
        Kind::I16Norm => (f32::from(short() as i16) / 32767.0).max(-1.0),
        Kind::U16Norm => f32::from(short()) / 65535.0,
        Kind::F16 => half(short()),
        _ => return None,
    })
}

fn half(bits: u16) -> f32 {
    let sign = if bits >> 15 == 1 { -1.0 } else { 1.0 };
    let (exponent, rest) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023));
    sign * match exponent {
        0 => rest * 2f32.powi(-24),
        31 if rest == 0.0 => f32::INFINITY,
        31 => f32::NAN,
        _ => (1.0 + rest / 1024.0) * 2f32.powi(exponent - 15),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves() {
        assert_eq!(half(0x3C00), 1.0);
        assert_eq!(half(0xC000), -2.0);
        assert_eq!(half(0x3555), 0.333_251_95);
        assert_eq!(half(1), 5.960_464_5e-8);
    }

    #[test]
    fn broken_files() {
        assert!(File::parse(b"").is_err());
        assert!(File::parse(&MARK).is_err());
        let mut file = MARK.to_vec();
        file.resize(600, 0);
        file[32] = 6;
        file[48] = 255;
        assert!(File::parse(&file).is_err());
        // No sections: a root without anything
        file[48] = 0;
        let file = File::parse(&file).unwrap();
        assert!(file.root().fields().is_err());
        assert!(file.root().objects("Meshes").is_empty());
    }
}
