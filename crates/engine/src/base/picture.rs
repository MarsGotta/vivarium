//! Pictures as their files say they stand.

use std::io::Cursor;

/// The picture decoded and stood upright as its file says (a phone's portrait is stored sideways with an orientation): what the window shows
/// of the file itself, so a thumbnail of it must agree.
pub(crate) fn upright(bytes: &[u8]) -> Option<image::DynamicImage> {
    use image::ImageDecoder;
    let mut decoder = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_decoder()
        .ok()?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = image::DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(orientation);
    Some(picture)
}
