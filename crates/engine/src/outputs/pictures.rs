//! The pictures a file of an output holds. One rule for every output: nothing about where, when or
//! with what a picture was made leaves the author's computer. So each is turned upright and written
//! anew, and a moving GIF keeps only the blocks that draw it.

use std::io::{Cursor, Read};
use std::path::{Component, Path};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use vivarium_core::{MAX_MEDIA_BYTES, OutputBlock, PictureData, PictureKind, Pictures};

use super::gif::drawn_only;
use crate::store::Directory;

/// The longest side a picture keeps: enough for a page and no heavier.
const LONGEST: u32 = 1600;
const QUALITY: u8 = 85;

/// Leaves each picture block of `document` naming its path from the work, so that two texts never
/// name two files alike. A path that would leave the folder is left as it is, and never read.
pub(crate) fn place(document: &str, blocks: &mut [OutputBlock]) {
    let folder = Path::new(document).parent().unwrap_or(Path::new(""));
    for block in blocks {
        if let OutputBlock::Picture { path, .. } = block
            && let Some(placed) = folder.join(&*path).to_str().filter(|placed| plain(placed))
        {
            *path = placed.to_owned();
        }
    }
}

fn plain(path: &str) -> bool {
    Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
}

/// Reads the pictures the placed blocks name, until `stopped`. One that cannot be read is left
/// out, and the file says its words.
pub(crate) fn load<'a>(
    work: &Directory,
    blocks: impl Iterator<Item = &'a OutputBlock>,
    stopped: &dyn Fn() -> bool,
) -> Pictures {
    let mut pictures = Pictures::new();
    for block in blocks {
        let OutputBlock::Picture { path, .. } = block else {
            continue;
        };
        if stopped() {
            break;
        }
        if plain(path)
            && !pictures.contains_key(path)
            && let Some(picture) = read(work, path).and_then(|bytes| picture(&bytes))
        {
            pictures.insert(path.clone(), picture);
        }
    }
    pictures
}

/// How many of the pictures the blocks show are not among those read, so that they can be said.
pub(crate) fn left_out<'a>(
    blocks: impl Iterator<Item = &'a OutputBlock>,
    pictures: &Pictures,
) -> u32 {
    let missing = blocks
        .filter(|block| {
            matches!(block, OutputBlock::Picture { path, .. } if !pictures.contains_key(path))
        })
        .count();
    u32::try_from(missing).unwrap_or(u32::MAX)
}

/// The bytes of a picture no bigger than one that can be brought in.
fn read(work: &Directory, path: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    work.open_regular(Path::new(path))
        .ok()?
        .take(MAX_MEDIA_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= MAX_MEDIA_BYTES).then_some(bytes)
}

fn picture(bytes: &[u8]) -> Option<PictureData> {
    let upright = crate::engine::thumbnail::upright(bytes)?;
    let small = if upright.width().max(upright.height()) > LONGEST {
        upright.thumbnail(LONGEST, LONGEST)
    } else {
        upright
    };
    let flat = on_white(&small);
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(Cursor::new(&mut jpeg), QUALITY)
        .encode_image(&flat)
        .ok()?;
    // A GIF goes in the HTML as a GIF, so that it still moves; one that cannot be read whole goes
    // out still, as the others.
    let moving = image::guess_format(bytes)
        .is_ok_and(|format| format == ImageFormat::Gif)
        .then(|| drawn_only(bytes))
        .flatten();
    let (kind, data) = match moving {
        Some(gif) => (PictureKind::Gif, gif),
        None => (PictureKind::Jpeg, jpeg.clone()),
    };
    Some(PictureData {
        kind,
        data,
        width: flat.width(),
        height: flat.height(),
        jpeg,
    })
}

/// The picture without transparency, as a sheet of paper would show it.
fn on_white(picture: &DynamicImage) -> RgbImage {
    let held = picture.to_rgba8();
    RgbImage::from_fn(held.width(), held.height(), |x, y| {
        let [r, g, b, alpha] = held.get_pixel(x, y).0;
        let over = |value: u8| {
            let mixed = u16::from(value) * u16::from(alpha) + 255 * (255 - u16::from(alpha));
            (mixed / 255) as u8
        };
        Rgb([over(r), over(g), over(b)])
    })
}

#[cfg(test)]
#[path = "pictures_tests.rs"]
pub(crate) mod tests;
