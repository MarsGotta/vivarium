//! Nothing about where, when or with what a picture was made goes out, in a work's files or a part's.

use std::error::Error;
use std::io::Cursor;
use std::path::Path;

use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
use image::{AnimationDecoder, Delay, Frame, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use vivarium_core::{OutputBlock, PictureKind, html_output_with, pdf_output_with};

use super::load;
use crate::store::Directory;

type Test = Result<(), Box<dyn Error>>;

pub(crate) const SECRET: &str = "43.4623N 3.8099W Telefono de Nora 2026:03:03";

/// Two frames that repeat.
fn moving() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = Vec::new();
    let mut encoder = GifEncoder::new(&mut bytes);
    encoder.set_repeat(Repeat::Infinite)?;
    for shade in [20, 200] {
        let picture = RgbaImage::from_pixel(6, 4, Rgba([shade, 90, 60, 255]));
        let delay = Delay::from_numer_denom_ms(120, 1);
        encoder.encode_frame(Frame::from_parts(picture, 0, 0, delay))?;
    }
    drop(encoder);
    Ok(bytes)
}

/// The GIF with a comment and an XMP block before its end, and words after it.
fn told_on(mut gif: Vec<u8>) -> Vec<u8> {
    gif.pop();
    for label in [&[0x21, 0xfe][..], b"\x21\xff\x0bXMP DataXMP"] {
        gif.extend_from_slice(label);
        gif.push(SECRET.len() as u8);
        gif.extend_from_slice(SECRET.as_bytes());
        gif.push(0);
    }
    gif.push(0x3b);
    gif.extend_from_slice(SECRET.as_bytes());
    gif
}

fn still(format: ImageFormat) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(6, 4, Rgb([40, 90, 60])).write_to(&mut bytes, format)?;
    Ok(bytes.into_inner())
}

/// A JPEG with an EXIF segment right after its start.
fn placed_jpeg() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = still(ImageFormat::Jpeg)?;
    let data = [b"Exif\0\0".as_slice(), SECRET.as_bytes()].concat();
    let length = u16::try_from(data.len() + 2)?.to_be_bytes();
    let segment = [&[0xff, 0xe1][..], &length, &data].concat();
    bytes.splice(2..2, segment);
    Ok(bytes)
}

/// A PNG with a text block after its header. Its checksum is not right, and a reader skips it.
fn told_png() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = still(ImageFormat::Png)?;
    let data = [b"Comment\0".as_slice(), SECRET.as_bytes()].concat();
    let length = u32::try_from(data.len())?.to_be_bytes();
    let mut checked = [b"tEXt".as_slice(), &data].concat();
    let checksum = crc32(&checked).to_be_bytes();
    checked.extend_from_slice(&checksum);
    bytes.splice(33..33, [&length[..], &checked].concat());
    Ok(bytes)
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xedb8_8320 & (0u32.wrapping_sub(crc & 1)))
        })
    })
}

/// A WebP with an EXIF chunk after its picture.
fn told_webp() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut bytes = still(ImageFormat::WebP)?;
    let mut chunk = b"EXIF".to_vec();
    chunk.extend_from_slice(&u32::try_from(SECRET.len())?.to_le_bytes());
    chunk.extend_from_slice(SECRET.as_bytes());
    bytes.extend_from_slice(&chunk);
    let size = u32::try_from(bytes.len() - 8)?.to_le_bytes();
    bytes[4..8].copy_from_slice(&size);
    Ok(bytes)
}

pub(crate) fn holds(bytes: &[u8], words: &str) -> bool {
    bytes
        .windows(words.len())
        .any(|held| held == words.as_bytes())
}

pub(crate) type Told = [(&'static str, Vec<u8>); 4];

/// One picture of each kind, each saying something of itself.
pub(crate) fn told_files() -> Result<Told, Box<dyn Error>> {
    Ok([
        ("a.gif", told_on(moving()?)),
        ("b.jpg", placed_jpeg()?),
        ("c.png", told_png()?),
        ("d.webp", told_webp()?),
    ])
}

pub(crate) fn written_into(folder: &Path, files: &[(&str, Vec<u8>)]) -> Test {
    for (name, bytes) in files {
        assert!(holds(bytes, SECRET), "{name} says it");
        std::fs::write(folder.join(name), bytes)?;
    }
    Ok(())
}

fn blocks(names: &[&str]) -> Vec<OutputBlock> {
    names
        .iter()
        .map(|name| OutputBlock::Picture {
            path: (*name).to_owned(),
            alt: String::new(),
        })
        .collect()
}

#[test]
fn e156_nothing_a_picture_says_of_itself_goes_out() -> Test {
    let folder = tempfile::tempdir()?;
    let files = told_files()?;
    written_into(folder.path(), &files)?;
    let shown = blocks(&["a.gif", "b.jpg", "c.png", "d.webp"]);
    let pictures = load(&Directory::open(folder.path())?, shown.iter(), &|| false);
    assert_eq!(pictures.len(), 4);
    for (name, picture) in &pictures {
        assert!(!holds(&picture.data, SECRET), "{name}");
        assert!(!holds(&picture.jpeg, SECRET), "{name}");
    }
    assert!(!holds(
        html_output_with(&shown, &pictures).as_bytes(),
        SECRET
    ));
    assert!(!holds(&pdf_output_with(&shown, &pictures), SECRET));
    Ok(())
}

#[test]
fn e156_a_moving_picture_still_moves_and_one_cut_short_goes_out_still() -> Test {
    let folder = tempfile::tempdir()?;
    let whole = told_on(moving()?);
    let cut = moving()?;
    std::fs::write(folder.path().join("a.gif"), &whole)?;
    std::fs::write(folder.path().join("b.gif"), &cut[..cut.len() - 1])?;
    let shown = blocks(&["a.gif", "b.gif"]);
    let pictures = load(&Directory::open(folder.path())?, shown.iter(), &|| false);
    let kept = &pictures["a.gif"];
    assert_eq!(kept.kind, PictureKind::Gif);
    assert!(holds(&kept.data, "NETSCAPE2.0"));
    let frames = GifDecoder::new(Cursor::new(&kept.data))?
        .into_frames()
        .collect_frames()?;
    let times: Vec<_> = frames
        .iter()
        .map(|frame| frame.delay().numer_denom_ms())
        .collect();
    assert_eq!(times, [(120, 1), (120, 1)]);
    assert_eq!(pictures["b.gif"].kind, PictureKind::Jpeg);
    Ok(())
}
