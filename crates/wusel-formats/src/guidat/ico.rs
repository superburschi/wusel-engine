// SPDX-License-Identifier: GPL-3.0-or-later

//! Icons as Windows has them: one picture in several sizes, in a file of its own (`.ico`) or among
//! the resources of a program. (It stands here because no rule of a match has anything to do with it.)

use crate::exe::Pe;
use std::cmp::Reverse;

/// So begins a picture that is a whole PNG file; all others are for [`bitmap`].
pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Nobody makes more sizes of one icon than this.
const SIZES: usize = 64;

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// The pictures of a file as they lie in it, the largest first. Empty if it is no icon.
pub fn pictures(file: &[u8]) -> Vec<&[u8]> {
    list(file, 16, |entry| {
        let (size, at) = (u32_at(entry, 8)? as usize, u32_at(entry, 12)? as usize);
        file.get(at..at.checked_add(size)?)
    })
}

/// The same of the first icon of a program, the one it has on a desktop.
pub fn of_program<'a>(program: &Pe<'a>) -> Vec<&'a [u8]> {
    const PICTURE: u32 = 3;
    const ICON: u32 = 14;
    // (compilers count them from about a hundred)
    let first = (1..1000).find_map(|id| program.resource(ICON, id));
    first.map(|icon| list(icon, 14, |entry| program.resource(PICTURE, u16_at(entry, 12)?.into()))).unwrap_or_default()
}

/// Both have the same list of sizes, with entries of a different length.
fn list<'a>(data: &[u8], length: usize, picture: impl Fn(&[u8]) -> Option<&'a [u8]>) -> Vec<&'a [u8]> {
    let (Some(0), Some(1), Some(count)) = (u16_at(data, 0), u16_at(data, 2), u16_at(data, 4)) else { return Vec::new() };
    let entries = data[6..].chunks_exact(length).take(SIZES.min(count.into()));
    let sized = |entry: &[u8]| {
        // (one byte is too small for 256: that is a zero)
        let wide = if entry[0] == 0 { 256 } else { u16::from(entry[0]) };
        Some(((wide, u16_at(entry, 6)?), picture(entry)?))
    };
    let mut all: Vec<_> = entries.filter_map(sized).collect();
    all.sort_by_key(|(size_and_bits, _)| Reverse(*size_and_bits));
    all.into_iter().map(|(_, picture)| picture).collect()
}

/// Width, height and pixels (RGBA, not multiplied) of a picture that is no PNG. Those with 24 or 32
/// bits a pixel are read: all large ones have so many.
pub fn bitmap(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let head = u32_at(data, 0)? as usize;
    // (the height counts the mask below the picture, too)
    let (w, h) = (u32_at(data, 4)? as usize, u32_at(data, 8)? as usize / 2);
    let (bits, packed) = (usize::from(u16_at(data, 14)?), u32_at(data, 16)?);
    if head < 40 || packed != 0 || !matches!(bits, 24 | 32) || !(1..=256).contains(&w) || !(1..=256).contains(&h) {
        return None;
    }
    let row = (w * bits).div_ceil(32) * 4;
    let (colours, mask) = data.get(head..)?.split_at_checked(row * h)?;
    let mut rgba = Vec::with_capacity(w * h * 4);
    // (the lowest row comes first)
    for line in colours.chunks_exact(row).rev() {
        for p in line.chunks_exact(bits / 8).take(w) {
            rgba.extend([p[2], p[1], p[0], p.get(3).copied().unwrap_or(0)]);
        }
    }
    // Where no pixel says that it can be seen, the mask says which ones cannot.
    if rgba.chunks_exact(4).all(|p| p[3] == 0) {
        let row = w.div_ceil(32) * 4;
        for (n, p) in rgba.chunks_exact_mut(4).enumerate() {
            let (x, y) = (n % w, h - 1 - n / w);
            let hidden = mask.get(y * row + x / 8).is_some_and(|m| m & (0x80 >> (x % 8)) != 0);
            p[3] = if hidden { 0 } else { 255 };
        }
    }
    Some((w as u32, h as u32, rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of 2 x 2 pixels: red and nothing above blue and half a green.
    fn small(bits: u16) -> Vec<u8> {
        let mut b = Vec::new();
        for v in [40u32, 2, 4] {
            b.extend(v.to_le_bytes());
        }
        b.extend([1, 0]);
        b.extend(bits.to_le_bytes());
        b.extend([0; 24]);
        if bits == 32 {
            b.extend([255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 255, 0, 0, 0, 0]);
            b.extend([0; 8]);
        } else {
            // (each row ends at a multiple of four, and so does each row of the mask)
            b.extend([255, 0, 0, 0, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0]);
            b.extend([0, 0, 0, 0, 0x40, 0, 0, 0]);
        }
        b
    }

    /// An icon with these pictures: how wide each says it is, and its bytes.
    fn file(all: &[(u8, &[u8])]) -> Vec<u8> {
        let mut f = vec![0, 0, 1, 0, all.len() as u8, 0];
        let mut at = 6 + all.len() * 16;
        for (wide, picture) in all {
            f.extend([*wide, *wide, 0, 0, 1, 0, 32, 0]);
            f.extend((picture.len() as u32).to_le_bytes());
            f.extend((at as u32).to_le_bytes());
            at += picture.len();
        }
        all.iter().for_each(|(_, picture)| f.extend(*picture));
        f
    }

    #[test]
    fn the_largest_comes_first() {
        let png = [PNG, b"all the rest"].concat();
        let f = file(&[(16, b"sixteen"), (0, &png), (128, b"many")]);
        assert_eq!(pictures(&f), [&png[..], b"many", b"sixteen"]);
        // (a pointer has the same form and another number)
        assert!(pictures(&[&[0, 0, 2], &f[3..]].concat()).is_empty());
    }

    #[test]
    fn pixels_with_and_without_opacity() {
        let (red, none, blue) = ([255, 0, 0, 255], [0; 4], [0, 0, 255, 255]);
        assert_eq!(bitmap(&small(32)), Some((2, 2, [red, none, blue, [0, 255, 0, 128]].concat())));
        assert_eq!(bitmap(&small(24)), Some((2, 2, [red, none, blue, [0, 255, 0, 255]].concat())));
    }

    /// Whatever is missing or wrong, nothing breaks, and there is no picture of half a file.
    #[test]
    fn broken_files() {
        let picture = small(32);
        let whole = file(&[(2, &picture), (1, &picture)]);
        for n in 0..whole.len() {
            assert!(pictures(&whole[..n]).len() < 2, "{n}");
        }
        for n in 0..40 + 16 {
            assert_eq!(bitmap(&picture[..n]), None, "{n}");
        }
        for at in 0..whole.len() {
            for value in [0, 1, 0x7f, 0x80, 0xff] {
                let mut other = whole.clone();
                other[at] = value;
                for p in pictures(&other) {
                    let pixels = bitmap(p);
                    assert!(pixels.is_none_or(|(w, h, rgba)| rgba.len() == (w * h * 4) as usize), "{at}: {value}");
                }
            }
        }
        // as many sizes as can be said, all of them the whole file
        let mut many = vec![0, 0, 1, 0, 255, 255];
        (0..200).for_each(|_| many.extend([0, 0, 0, 0, 1, 0, 32, 0, 0, 1, 0, 0, 0, 0, 0, 0]));
        assert_eq!(pictures(&many).len(), SIZES);
    }

    /// A program of nothing but resources: an icon of two sizes, whose pictures are elsewhere.
    #[test]
    fn of_a_program() {
        const AT: u32 = 0x1000;
        let entry = |id: u32, to: u32| [id.to_le_bytes(), to.to_le_bytes()].concat();
        let folder = |all: &[Vec<u8>]| [&[0; 14][..], &(all.len() as u16).to_le_bytes(), &all.concat()].concat();
        let deep = |at: u32| 0x8000_0000 | at;
        let leaf = |at: u32, size: u32| [(AT + at).to_le_bytes(), size.to_le_bytes(), [0; 4], [0; 4]].concat();
        let icon = [&[0, 0, 1, 0, 2, 0][..], &[16, 16, 0, 0, 1, 0, 32, 0, 5, 0, 0, 0, 7, 0], &[0, 0, 0, 0, 1, 0, 32, 0, 5, 0, 0, 0, 9, 0]].concat();
        let mut r = folder(&[entry(3, deep(32)), entry(14, deep(64))]);
        r.extend(folder(&[entry(7, deep(88)), entry(9, deep(112))]));
        r.extend(folder(&[entry(102, deep(136))]));
        r.extend([folder(&[entry(0, 160)]), folder(&[entry(0, 176)]), folder(&[entry(0, 192)])].concat());
        r.extend([leaf(208, 5), leaf(213, 5), leaf(218, icon.len() as u32)].concat());
        r.extend([&b"smalllarge"[..], &icon].concat());
        let mut f = vec![0; 0x200];
        let mut put = |at: usize, bytes: &[u8]| f[at..at + bytes.len()].copy_from_slice(bytes);
        put(0, b"MZ");
        put(0x3c, &[0x40]);
        put(0x40, b"PE\0\0");
        // one section, behind a head of so many bytes that ends with the folders
        put(0x46, &[1]);
        put(0x54, &[224]);
        put(0x58, &[0x0b, 1]);
        put(0x58 + 112, &AT.to_le_bytes());
        let section = [r.len() as u32, AT, r.len() as u32, 0x200].map(u32::to_le_bytes).concat();
        put(0x58 + 224 + 8, &section);
        f.extend(&r);
        assert_eq!(of_program(&Pe::parse(&f).unwrap()), [&b"large"[..], b"small"]);
        for n in 0x200..f.len() {
            assert!(of_program(&Pe::parse(&f[..n]).unwrap()).len() < 2, "{n}");
        }
    }
}
