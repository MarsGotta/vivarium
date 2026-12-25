//! The outputs of a part: an HTML file to paste on a website and a PDF to read on the phone, written
//! to a folder the author chose, never inside her prose. The folder is kept in the space's
//! settings, one per work; the files go through the store.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};
use ts_rs::TS;
use vivarium_core::{
    CoverImage, Document, html_output_with_cover, mime_type, part_cover, pdf_output_with_cover,
};

use crate::error::EngineError;
use crate::store::{self, Store};

/// What writing the outputs of a part returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutputsReceipt {
    /// The folder they were written to; none when the author has not chosen one yet and nothing
    /// was written.
    pub folder: Option<String>,
    /// The names of the files written, the HTML first.
    pub files: Vec<String>,
    /// Whether the decision log holds the entry for them.
    pub recorded: bool,
}

const KEY: &str = "outputs";

/// The folder the author chose for a work's outputs, when she chose one and it is still there.
pub(crate) fn folder_of(root: &Path, work_id: &str) -> Result<Option<PathBuf>, EngineError> {
    let (_lock, file) = store::review::space_settings(root)?;
    let data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    Ok(data
        .get(KEY)
        .and_then(|chosen| chosen.get(work_id))
        .and_then(Value::as_str)
        .map(PathBuf::from))
}

/// Whether `folder` is a place the outputs may go: a folder that exists and is not inside the work,
/// where the prose lives.
pub(crate) fn check_folder(folder: &Path, work: &Path) -> Result<PathBuf, EngineError> {
    if !folder.is_absolute() {
        return Err(EngineError::Invalid(
            "the outputs folder is not an absolute path".to_owned(),
        ));
    }
    let folder = folder
        .canonicalize()
        .map_err(|_| EngineError::Invalid("the outputs folder is not there".to_owned()))?;
    if !folder.is_dir() {
        return Err(EngineError::Invalid(
            "the outputs folder is not a folder".to_owned(),
        ));
    }
    let work = work.canonicalize()?;
    if folder.starts_with(&work) {
        return Err(EngineError::Invalid(
            "the outputs never go inside the prose".to_owned(),
        ));
    }
    Ok(folder)
}

/// Keeps the folder the author chose for a work's outputs.
pub(crate) fn choose(
    root: &Path,
    store: &mut Store,
    work_id: &str,
    folder: &Path,
) -> Result<(), EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut chosen = match data.remove(KEY) {
        Some(Value::Object(chosen)) => chosen,
        _ => Map::new(),
    };
    let value = Value::String(folder.to_string_lossy().into_owned());
    if chosen.get(work_id) != Some(&value) {
        chosen.insert(work_id.to_owned(), value);
    }
    data.insert(KEY.to_owned(), Value::Object(chosen));
    file.save(store, &data)?;
    Ok(())
}

/// The name an output of a part carries, from where the part lives: `ep3-ch-05-part-2`.
pub(crate) fn stem(branch_id: &str) -> Result<String, EngineError> {
    if !crate::tree::valid_id(branch_id) || branch_id.split('/').any(|part| part == "..") {
        return Err(EngineError::Invalid("not a branch of the work".to_owned()));
    }
    let id = branch_id.strip_prefix("branches/").unwrap_or(branch_id);
    Ok(id.strip_suffix(".md").unwrap_or(id).replace('/', "-"))
}

/// Writes the HTML and the PDF of the saved text `source` into `folder`, replacing the ones a
/// earlier run left there. Returns the names written.
pub(crate) fn write(
    store: &Store,
    folder: &Path,
    branch_id: &str,
    source: String,
    cover: Option<&CoverImage>,
) -> Result<Vec<String>, EngineError> {
    let blocks = Document::parse(source).output_blocks();
    let stem = stem(branch_id)?;
    let files = [
        (
            format!("{stem}.html"),
            html_output_with_cover(&blocks, cover).into_bytes(),
        ),
        (format!("{stem}.pdf"), pdf_output_with_cover(&blocks, cover)),
    ];
    let mut names = Vec::new();
    for (name, bytes) in files {
        let path = folder.join(&name);
        if let Ok(held) = std::fs::read(&path)
            && !left_by_vivarium(&held)
        {
            return Err(EngineError::Invalid(format!(
                "{name} is already in that folder and is not an output of Vivarium: it is left as it is"
            )));
        }
        store
            .write_output(&folder.join(&name), &bytes)
            .map_err(crate::engine::refused)?;
        names.push(name);
    }
    Ok(names)
}

/// Whether a file is an output an earlier run left: only those are replaced, never a file the author keeps by that name.
fn left_by_vivarium(held: &[u8]) -> bool {
    const HTML: &[u8] =
        b"<!DOCTYPE html>\n<html lang=\"es\">\n<head><meta charset=\"utf-8\"></head>\n<body>\n";
    const PDF: &[u8] = b"%PDF-1.4\n1 0 obj";
    held.starts_with(HTML) || held.starts_with(PDF)
}

/// The header image of a part as its outputs hold it: the picture beside the part that its front matter names, read through the work's
/// own directory (never a path the interface wrote), when it is a picture and no larger than a media file may be.
pub(crate) fn cover_of(
    work: &crate::store::Directory,
    branch_id: &str,
    source: &str,
) -> Option<CoverImage> {
    let cover = part_cover(source)?;
    if vivarium_core::media_kind(&cover.path) != Some(vivarium_core::MediaKind::Image) {
        return None;
    }
    let relative = Path::new(branch_id).parent()?.join(&cover.path);
    let bytes = work.read(&relative).ok()?;
    if bytes.len() > vivarium_core::MAX_MEDIA_BYTES {
        return None;
    }
    let mime = mime_type(&cover.path);
    let pdf_jpeg = pdf_jpeg_of(&bytes, mime);
    Some(CoverImage {
        bytes,
        mime,
        alt: cover.alt,
        pdf_jpeg,
    })
}

/// A JPEG of a picture the PDF cannot hold as it is (a GIF's first frame, a WebP, a PNG with transparency, interlacing or 16 bits): stood
/// upright as its file says, transparency flattened on white. None when the PDF can hold it already, when it is a vector picture (there is no
/// rasteriser, so the PDF leaves it out; the HTML keeps it) or when it does not decode.
pub(crate) fn pdf_jpeg_of(bytes: &[u8], mime: &str) -> Option<Vec<u8>> {
    if mime == "image/svg+xml" || vivarium_core::held_as_is_by_pdf(bytes, mime) {
        return None;
    }
    let picture = crate::engine::thumbnail::upright(bytes)?;
    let rgba = picture.to_rgba8();
    let mut flat = image::RgbImage::new(rgba.width(), rgba.height());
    for (at, pixel) in rgba.pixels().enumerate() {
        let alpha = u32::from(pixel[3]);
        let over_white = |channel: u8| {
            u8::try_from((u32::from(channel) * alpha + 255 * (255 - alpha) + 127) / 255)
                .unwrap_or(255)
        };
        let (x, y) = (at as u32 % rgba.width(), at as u32 / rgba.width());
        flat.put_pixel(
            x,
            y,
            image::Rgb([
                over_white(pixel[0]),
                over_white(pixel[1]),
                over_white(pixel[2]),
            ]),
        );
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
        .encode_image(&flat)
        .ok()?;
    Some(out.into_inner())
}

#[cfg(test)]
mod pdf_cover_tests {
    use super::*;
    use image::{ImageEncoder, codecs::png::PngEncoder};

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn encoded(
        picture: &image::DynamicImage,
        format: image::ImageFormat,
    ) -> Result<Vec<u8>, image::ImageError> {
        let mut out = std::io::Cursor::new(Vec::new());
        picture.write_to(&mut out, format)?;
        Ok(out.into_inner())
    }

    fn pdf_has_picture(cover: &CoverImage) -> bool {
        let blocks = Document::parse("Una frase.\n".to_owned()).output_blocks();
        let pdf = pdf_output_with_cover(&blocks, Some(cover));
        String::from_utf8_lossy(&pdf).contains("/DCTDecode")
            || String::from_utf8_lossy(&pdf).contains("/FlateDecode")
    }

    fn cover(bytes: Vec<u8>, mime: &'static str) -> CoverImage {
        let pdf_jpeg = pdf_jpeg_of(&bytes, mime);
        CoverImage {
            bytes,
            mime,
            alt: None,
            pdf_jpeg,
        }
    }

    fn read_back(jpeg: &[u8]) -> Result<image::RgbImage, image::ImageError> {
        Ok(image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)?.to_rgb8())
    }

    #[test]
    fn a_gif_a_webp_and_an_rgba_png_get_a_picture_in_the_pdf() -> Test {
        let rgba = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            8,
            6,
            image::Rgba([200, 30, 30, 255]),
        ));
        for (format, mime) in [
            (image::ImageFormat::Gif, "image/gif"),
            (image::ImageFormat::WebP, "image/webp"),
            (image::ImageFormat::Png, "image/png"),
        ] {
            let made = cover(encoded(&rgba, format)?, mime);
            assert!(made.pdf_jpeg.is_some(), "{mime}");
            assert!(pdf_has_picture(&made), "{mime}");
        }
        Ok(())
    }

    #[test]
    fn transparency_is_flattened_on_white() -> Test {
        let clear = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            8,
            8,
            image::Rgba([0, 0, 0, 0]),
        ));
        let jpeg = pdf_jpeg_of(&encoded(&clear, image::ImageFormat::Png)?, "image/png")
            .ok_or("converted")?;
        let pixel = read_back(&jpeg)?.get_pixel(4, 4).0;
        assert!(pixel.iter().all(|c| *c >= 250), "{pixel:?}");
        Ok(())
    }

    #[test]
    fn a_sixteen_bit_png_is_converted() -> Test {
        let deep = image::DynamicImage::ImageRgb16(image::ImageBuffer::from_pixel(
            8,
            8,
            image::Rgb([60000u16, 100, 100]),
        ));
        let bytes = encoded(&deep, image::ImageFormat::Png)?;
        assert!(!vivarium_core::held_as_is_by_pdf(&bytes, "image/png"));
        let jpeg = pdf_jpeg_of(&bytes, "image/png").ok_or("converted")?;
        assert_eq!(read_back(&jpeg)?.dimensions(), (8, 8));
        Ok(())
    }

    #[test]
    fn an_interlaced_png_is_not_held_as_it_is() -> Test {
        // An 8-bit RGB PNG with the interlace byte of its header set to 1: it is not held as it is.
        let plain = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            4,
            4,
            image::Rgb([1, 2, 3]),
        ));
        let mut bytes = Vec::new();
        PngEncoder::new(&mut bytes).write_image(
            plain.as_bytes(),
            4,
            4,
            image::ExtendedColorType::Rgb8,
        )?;
        assert!(vivarium_core::held_as_is_by_pdf(&bytes, "image/png"));
        // Rebuild the header with interlace 1: only the check of the format is wanted here, so a corrupt data stream is fine.
        bytes[28] = 1;
        assert!(!vivarium_core::held_as_is_by_pdf(&bytes, "image/png"));
        Ok(())
    }

    #[test]
    fn a_plain_png_and_a_jpeg_stay_as_they_are() -> Test {
        let plain = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            4,
            4,
            image::Rgb([1, 2, 3]),
        ));
        assert!(pdf_jpeg_of(&encoded(&plain, image::ImageFormat::Png)?, "image/png").is_none());
        assert!(pdf_jpeg_of(&encoded(&plain, image::ImageFormat::Jpeg)?, "image/jpeg").is_none());
        Ok(())
    }

    #[test]
    fn a_svg_is_left_out_of_the_pdf_and_kept_in_the_html() -> Test {
        let made = cover(
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec(),
            "image/svg+xml",
        );
        assert!(made.pdf_jpeg.is_none());
        assert!(!pdf_has_picture(&made));
        let blocks = Document::parse("Una frase.\n".to_owned()).output_blocks();
        assert!(html_output_with_cover(&blocks, Some(&made)).contains("data:image/svg+xml"));
        Ok(())
    }
}
