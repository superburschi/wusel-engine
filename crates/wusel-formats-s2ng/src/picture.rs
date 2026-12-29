// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures (`.dds`, `.tga`, and one `.bmp` that calls itself `.dds`) as RGBA, and those that have it as cards take them.

use wusel_formats_hd::dds::{Dds, Format};
use wusel_model::{Blocks, Packed, Picture};

use crate::{Error, Result, u32_at};

const LARGEST: usize = 8192;

pub fn parse(name: &str, file: Vec<u8>) -> Result<Picture> {
    match () {
        _ if name.to_ascii_lowercase().ends_with(".tga") => tga(&file),
        _ if file.starts_with(b"BM") => bmp(&file),
        _ => dds(file),
    }
}

/// Where the parts of a pixel are, as masks for red, green, blue and alpha.
type Masks = [u32; 4];

fn dds(file: Vec<u8>) -> Result<Picture> {
    const HEADER: usize = 128;
    if !file.starts_with(b"DDS ") || file.len() < HEADER {
        return Err(Error::Damaged("not a DDS picture"));
    }
    if file[84] != 0 {
        // (the smaller sizes come after it, if there are any)
        let all = file[HEADER..].to_vec();
        let dds = Dds::parse(file).map_err(|_| Error::Damaged("wrong DDS picture"))?;
        let blocks = match dds.format {
            Format::Bc1 => Blocks::Bc1,
            Format::Bc2 => Blocks::Bc2,
            Format::Bc3 => Blocks::Bc3,
        };
        let packed = Packed::new(blocks, (dds.width, dds.height), all);
        return Ok(Picture { packed, ..Picture::new(dds.width, dds.height, dds.decode().rgba) });
    }
    let number = |at| u32_at(&file, at).unwrap_or(0);
    let (height, width, bits) = (number(12), number(16), number(88));
    let masks = [92, 96, 100, 104].map(number);
    pixels(&file[HEADER..], width as usize, height as usize, bits as usize, masks)
}

fn tga(file: &[u8]) -> Result<Picture> {
    let Some((head, data)) = file.split_at_checked(18) else {
        return Err(Error::Damaged("TGA picture too short"));
    };
    let short = |at: usize| usize::from(u16::from_le_bytes([head[at], head[at + 1]]));
    let (width, height, bits) = (short(12), short(14), usize::from(head[16]));
    let map = if head[1] == 1 { short(5) * usize::from(head[7]).div_ceil(8) } else { 0 };
    let start = usize::from(head[0]) + map;
    let data = data.get(start..).ok_or(Error::Damaged("TGA picture too short"))?;
    let masks = match (head[2], bits) {
        // Numbers of a palette are kept as grey: that is what the game uses them for
        (1 | 3, 8) => [0xFF, 0xFF, 0xFF, 0],
        (2, 24) => [0xFF_0000, 0xFF00, 0xFF, 0],
        (2, 32) => [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000],
        _ => return Err(Error::Damaged("unknown kind of TGA picture")),
    };
    let picture = pixels(data, width, height, bits, masks)?;
    // Usually the last line comes first
    Ok(if head[17] & 0x20 == 0 { turned(&picture) } else { picture })
}

/// Of Windows, without a palette and with lines that need nothing to fill them up.
fn bmp(file: &[u8]) -> Result<Picture> {
    let number = |at| u32_at(file, at).ok_or(Error::Damaged("BMP picture too short"));
    let (start, width, height) = (number(10)?, number(18)?, number(22)?);
    let bits = number(28)? & 0xFFFF;
    if !matches!(bits, 24 | 32) || !(width * bits).is_multiple_of(32) || number(30)? != 0 {
        return Err(Error::Damaged("unknown kind of BMP picture"));
    }
    let data = file.get(start as usize..).ok_or(Error::Damaged("BMP picture too short"))?;
    Ok(turned(&pixels(data, width as usize, height as usize, bits as usize, [0xFF_0000, 0xFF00, 0xFF, 0])?))
}

/// The last line first.
fn turned(picture: &Picture) -> Picture {
    let lines: Vec<&[u8]> = picture.rgba.chunks_exact(picture.width as usize * 4).rev().collect();
    Picture::new(picture.width, picture.height, lines.concat())
}

fn pixels(data: &[u8], w: usize, h: usize, bits: usize, masks: Masks) -> Result<Picture> {
    let bytes = bits / 8;
    if !(1..=LARGEST).contains(&w) || !(1..=LARGEST).contains(&h) || !(1..=4).contains(&bytes) {
        return Err(Error::Damaged("picture of a wrong size"));
    }
    let data = data.get(..w * h * bytes).ok_or(Error::Damaged("picture too short"))?;
    let part = |pixel: u32, mask: u32, missing: u8| {
        if mask == 0 {
            return missing;
        }
        let largest = u64::from(mask >> mask.trailing_zeros());
        let value = u64::from((pixel & mask) >> mask.trailing_zeros());
        ((value * 255 + largest / 2) / largest) as u8
    };
    // Only alpha: a white picture
    let missing = if masks[..3] == [0; 3] { 255 } else { 0 };
    let mut rgba = Vec::with_capacity(w * h * 4);
    for bytes in data.chunks_exact(bytes) {
        let pixel = bytes.iter().rev().fold(0, |p, &b| p << 8 | u32::from(b));
        rgba.extend([0, 1, 2].map(|i| part(pixel, masks[i], missing)));
        rgba.push(part(pixel, masks[3], 255));
    }
    Ok(Picture::new(w as u32, h as u32, rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_pixels() {
        let p = pixels(&[0x00, 0xF8, 0x1F, 0x00], 2, 1, 16, [0xF800, 0x7E0, 0x1F, 0]).unwrap();
        assert_eq!(p.rgba, [255, 0, 0, 255, 0, 0, 255, 255]);
        let p = pixels(&[7], 1, 1, 8, [0, 0, 0, 0xFF]).unwrap();
        assert_eq!(p.rgba, [255, 255, 255, 7]);
    }

    #[test]
    fn tga_from_below() {
        let mut file = vec![0; 18];
        (file[2], file[12], file[14], file[16]) = (2, 1, 2, 24);
        file.extend([1, 2, 3, 4, 5, 6]);
        assert_eq!(tga(&file).unwrap().rgba, [6, 5, 4, 255, 3, 2, 1, 255]);
        assert!(tga(&file[..20]).is_err());
        assert!(tga(b"").is_err());
    }

    #[test]
    fn bmp_with_another_name() {
        let mut file = vec![0; 54];
        file[..2].copy_from_slice(b"BM");
        (file[10], file[18], file[22], file[28]) = (54, 4, 2, 24);
        file.extend((1..=24).collect::<Vec<u8>>());
        let picture = parse("animals/x.dds", file.clone()).unwrap();
        assert_eq!((picture.width, picture.height), (4, 2));
        assert_eq!((&picture.rgba[..4], &picture.rgba[16..20]), (&[15, 14, 13, 255][..], &[3, 2, 1, 255][..]));
        assert!(parse("animals/x.dds", file[..60].to_vec()).is_err());
        file[18] = 3;
        assert!(parse("animals/x.dds", file).is_err());
    }
}
