use super::*;

use eframe::icon_data::{from_png_bytes, IconDataExt};

const SVG: &str = include_str!("../../../docs/brand/mark.svg");
const ICO: &[u8] = include_bytes!("../../icon.ico");
const ICO_SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];

fn pixel(icon: &IconData, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * icon.width + x) * 4) as usize;
    icon.rgba[at..at + 4].try_into().unwrap()
}

fn number(bytes: &[u8], at: usize, length: usize) -> usize {
    bytes[at..at + length]
        .iter()
        .rev()
        .fold(0, |value, byte| value << 8 | usize::from(*byte))
}

/// A 32-bit bitmap entry: header, colours from the bottom row up, then the mask of clear pixels.
fn bitmap(icon: &IconData) -> Vec<u8> {
    let size = icon.width;
    let mut out = Vec::new();
    for field in [40, size, size * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        out.extend(field.to_le_bytes());
    }
    for y in (0..size).rev() {
        for x in 0..size {
            let [r, g, b, a] = pixel(icon, x, y);
            out.extend([b, g, r, a]);
        }
    }
    for y in (0..size).rev() {
        let mut row = vec![0u8; size.div_ceil(32) as usize * 4];
        for x in (0..size).filter(|x| pixel(icon, *x, y)[3] == 0) {
            row[x as usize / 8] |= 0x80 >> (x % 8);
        }
        out.extend(row);
    }
    out
}

fn encode() -> Vec<u8> {
    let images = ICO_SIZES.map(|size| {
        let icon = draw(size);
        if size < 128 {
            bitmap(&icon)
        } else {
            icon.to_png_bytes().unwrap()
        }
    });
    let mut out = vec![0, 0, 1, 0, ICO_SIZES.len() as u8, 0];
    let mut offset = out.len() + 16 * images.len();
    for (size, image) in ICO_SIZES.iter().zip(&images) {
        // A width and height of 0 stand for 256.
        out.extend([*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((image.len() as u32).to_le_bytes());
        out.extend((offset as u32).to_le_bytes());
        offset += image.len();
    }
    out.extend(images.concat());
    out
}

/// Run by hand after a change to the icon, then copy the file it names over `app/icon.ico`.
#[test]
#[ignore = "writes the icon file to the temporary folder"]
fn export() {
    let path = std::env::temp_dir().join("disk-usage-icon.ico");
    std::fs::write(&path, encode()).unwrap();
    println!("{}", path.display());
}

#[test]
fn the_committed_file_holds_every_size_as_drawn() {
    assert_eq!(number(ICO, 0, 4), 1 << 16);
    assert_eq!(number(ICO, 4, 2), ICO_SIZES.len());
    for (index, size) in ICO_SIZES.into_iter().enumerate() {
        let entry = 6 + 16 * index;
        assert_eq!(ICO[entry], size as u8);
        let start = number(ICO, entry + 12, 4);
        let image = &ICO[start..start + number(ICO, entry + 8, 4)];
        let drawn = draw(size);
        if image.starts_with(b"\x89PNG") {
            let stored = from_png_bytes(image).unwrap();
            assert_eq!((stored.width, stored.height), (size, size));
            assert!(stored.rgba == drawn.rgba, "{size}");
        } else {
            assert!(image == bitmap(&drawn), "{size}");
        }
    }
}

#[test]
fn matches_the_source_drawing() {
    for (shape, fill) in [(SLOT, "22304a"), (USED, "ffffff"), (FREE, "98c379")] {
        let Rounded { x, y, w, h, r } = shape;
        let rect = format!(
            r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="#{fill}"/>"##
        );
        assert!(SVG.contains(&rect), "{rect}");
    }
    let view = format!(r#"viewBox="{LEFT} {TOP} {VIEW} {VIEW}""#);
    assert!(SVG.contains(&view), "{view}");
    assert!(SVG.contains(
        "M24 40a8 8 0 0 1 8-8h20l10 10h34a8 8 0 0 1 8 8v42a8 8 0 0 1-8 8H32a8 8 0 0 1-8-8Z"
    ));
    let icon = draw(VIEW as u32);
    let at = |x, y| pixel(&icon, x - LEFT as u32, y - TOP as u32);
    let solid = |[r, g, b]: [u8; 3]| [r, g, b, 255];
    for (x, y, colour) in [
        (30, 34, BLUE),
        (55, 38, BLUE),
        (90, 46, BLUE),
        (34, 72, NAVY),
        (55, 72, WHITE),
        (75, 72, NAVY),
        (84, 72, GREEN),
        (64, 95, BLUE),
    ] {
        assert_eq!(at(x, y), solid(colour), "{x}, {y}");
    }
    for (x, y) in [(64, 29), (60, 37), (90, 40), (64, 103)] {
        assert_eq!(at(x, y)[3], 0, "{x}, {y}");
    }
}

#[test]
fn is_clear_at_the_corners_with_smooth_edges() {
    for size in [16, 32, 48, 256] {
        let icon = draw(size);
        assert_eq!(icon.rgba.len(), (size * size * 4) as usize);
        for (x, y) in [(0, 0), (size - 1, 0), (0, size - 1), (size - 1, size - 1)] {
            assert_eq!(pixel(&icon, x, y)[3], 0, "{size}");
        }
        assert_eq!(pixel(&icon, 0, size / 2)[3], 255);
        let partly = icon.rgba.iter().skip(3).step_by(4);
        assert!(partly.clone().any(|alpha| !matches!(alpha, 0 | 255)));
    }
}
