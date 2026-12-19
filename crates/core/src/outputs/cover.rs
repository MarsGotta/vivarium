//! A part's header image in its outputs: the HTML gets it at the top as a picture held in the file itself, and the PDF gets a first page
//! with it when its format can be put in a PDF as it is (a JPEG, or an 8-bit grey or colour PNG without interlacing), or as a JPEG the
//! engine made of it (a GIF, a WebP, a PNG with transparency, interlacing or 16 bits). The text of the part
//! never holds it, and neither does the text that is copied.

/// The header image of a part, with the words the author gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverImage {
    /// The file's bytes.
    pub bytes: Vec<u8>,
    /// Its type, from its extension.
    pub mime: &'static str,
    /// What it shows, when the author said.
    pub alt: Option<String>,
    /// A JPEG the PDF can hold in place of `bytes`, made by the engine for a format a PDF cannot take as it is (the HTML keeps `bytes`).
    pub pdf_jpeg: Option<Vec<u8>>,
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let [a, b, c] = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let word = (u32::from(a) << 16) | (u32::from(b) << 8) | u32::from(c);
        for (at, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if at <= chunk.len() {
                out.push(char::from(BASE64[((word >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The `<img>` of the header image, its picture held in the address itself so the file needs nothing beside it.
pub(super) fn html_image(cover: &CoverImage) -> String {
    let mut alt = String::new();
    for ch in cover.alt.as_deref().unwrap_or_default().trim().chars() {
        match ch {
            '&' => alt.push_str("&amp;"),
            '"' => alt.push_str("&quot;"),
            '<' => alt.push_str("&lt;"),
            '>' => alt.push_str("&gt;"),
            _ => alt.push(ch),
        }
    }
    format!(
        "<img src=\"data:{};base64,{}\" alt=\"{alt}\">\n",
        cover.mime,
        base64(&cover.bytes)
    )
}

/// A picture as a PDF image object wants it: its size, how its bytes are coded and read.
pub(super) struct PdfImage {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) space: &'static str,
    pub(super) filter: &'static str,
    pub(super) parms: Option<String>,
    pub(super) data: Vec<u8>,
    /// How the picture is turned to stand upright, as EXIF numbers it (1 is as it is stored): a phone's portrait is often stored
    /// sideways with a 6.
    pub(super) orientation: u8,
}

fn be32(bytes: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(..4)?.try_into().ok()?))
}

/// A TIFF block's numbers, read in the order its header says.
struct Tiff<'a> {
    bytes: &'a [u8],
    little: bool,
}

impl Tiff<'_> {
    fn of(segment: &[u8]) -> Option<Tiff<'_>> {
        let bytes = segment.strip_prefix(b"Exif\0\0")?;
        let little = match bytes.get(..2)? {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        Some(Tiff { bytes, little })
    }

    fn word(&self, at: usize) -> Option<u32> {
        let pair: [u8; 2] = self.bytes.get(at..at + 2)?.try_into().ok()?;
        Some(u32::from(if self.little {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        }))
    }

    fn long(&self, at: usize) -> Option<usize> {
        let quad: [u8; 4] = self.bytes.get(at..at + 4)?.try_into().ok()?;
        usize::try_from(if self.little {
            u32::from_le_bytes(quad)
        } else {
            u32::from_be_bytes(quad)
        })
        .ok()
    }
}

/// The orientation an EXIF block says (1 to 8), when the segment holds one.
fn exif_orientation(segment: &[u8]) -> Option<u8> {
    let tiff = Tiff::of(segment)?;
    let first = tiff.long(4)?;
    let value = (0..usize::try_from(tiff.word(first)?).ok()?).find_map(|entry| {
        let at = first + 2 + entry * 12;
        (tiff.word(at)? == 0x0112)
            .then(|| tiff.word(at + 8))
            .flatten()
    })?;
    u8::try_from(value)
        .ok()
        .filter(|value| (1..=8).contains(value))
}

fn jpeg(bytes: &[u8]) -> Option<PdfImage> {
    let mut orientation = 1;
    let mut at = 2;
    while at + 9 < bytes.len() && bytes.starts_with(&[0xFF, 0xD8]) {
        if bytes[at] != 0xFF {
            return None;
        }
        let marker = bytes[at + 1];
        let length = usize::from(u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]));
        if marker == 0xE1 && orientation == 1 {
            orientation = bytes
                .get(at + 4..at + 2 + length)
                .and_then(exif_orientation)
                .unwrap_or(1);
        }
        if matches!(marker, 0xC0..=0xC2) {
            let height = u32::from(u16::from_be_bytes([bytes[at + 5], bytes[at + 6]]));
            let width = u32::from(u16::from_be_bytes([bytes[at + 7], bytes[at + 8]]));
            let space = match bytes[at + 9] {
                1 => "DeviceGray",
                3 => "DeviceRGB",
                _ => return None,
            };
            return Some(PdfImage {
                width,
                height,
                space,
                filter: "DCTDecode",
                parms: None,
                data: bytes.to_vec(),
                orientation,
            });
        }
        at += 2 + length;
    }
    None
}

/// What a PNG says of its picture, and its compressed data.
struct PngParts {
    width: u32,
    height: u32,
    colours: u8,
    data: Vec<u8>,
}

/// The size and the colours of a PNG from its header chunk: the colours are 0 when the picture is not one a PDF takes as it is.
fn png_header(body: &[u8]) -> Option<(u32, u32, u8)> {
    let (depth, colour, interlace) = (*body.get(8)?, *body.get(9)?, *body.get(12)?);
    let colours = match (colour, depth == 8 && interlace == 0) {
        (0, true) => 1,
        (2, true) => 3,
        _ => 0,
    };
    Some((be32(body)?, be32(body.get(4..)?)?, colours))
}

fn png_parts(bytes: &[u8]) -> Option<PngParts> {
    let mut parts = PngParts {
        width: 0,
        height: 0,
        colours: 0,
        data: Vec::new(),
    };
    let mut at = 8;
    while at + 8 <= bytes.len() {
        let length = be32(&bytes[at..])? as usize;
        let body = bytes.get(at + 8..at + 8 + length)?;
        match bytes.get(at + 4..at + 8)? {
            b"IHDR" => (parts.width, parts.height, parts.colours) = png_header(body)?,
            b"IDAT" => parts.data.extend_from_slice(body),
            _ => {}
        }
        at += 12 + length;
    }
    Some(parts)
}

fn png(bytes: &[u8]) -> Option<PdfImage> {
    if !bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
        return None;
    }
    let PngParts {
        width,
        height,
        colours,
        data,
    } = png_parts(bytes)?;
    (colours > 0 && !data.is_empty()).then(|| PdfImage {
        width,
        height,
        space: if colours == 1 {
            "DeviceGray"
        } else {
            "DeviceRGB"
        },
        filter: "FlateDecode",
        parms: Some(format!(
            "<< /Predictor 15 /Colors {colours} /BitsPerComponent 8 /Columns {width} >>"
        )),
        data,
        orientation: 1,
    })
}

/// Whether a PDF can hold these bytes as they are.
#[must_use]
pub fn held_as_is_by_pdf(bytes: &[u8], mime: &str) -> bool {
    match mime {
        "image/jpeg" => jpeg(bytes).is_some(),
        "image/png" => png(bytes).is_some(),
        _ => false,
    }
}

/// The picture as a PDF can hold it, when its format allows.
pub(super) fn pdf_image(cover: &CoverImage) -> Option<PdfImage> {
    if let Some(made) = &cover.pdf_jpeg {
        return jpeg(made).filter(|image| image.width > 0 && image.height > 0);
    }
    match cover.mime {
        "image/jpeg" => jpeg(&cover.bytes),
        "image/png" => png(&cover.bytes),
        _ => None,
    }
    .filter(|image| image.width > 0 && image.height > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A JPEG's start: an EXIF block that says `orientation`, and a frame header for a picture of this size.
    fn jpeg_with(orientation: u16, (width, height): (u16, u16)) -> Vec<u8> {
        let mut tiff = b"II*\0\x08\0\0\0\x01\0".to_vec();
        tiff.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0]);
        tiff.extend(orientation.to_le_bytes());
        tiff.extend([0, 0, 0, 0, 0, 0]);
        let mut segment = b"Exif\0\0".to_vec();
        segment.extend(tiff);
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1];
        bytes.extend((u16::try_from(segment.len() + 2).unwrap_or(0)).to_be_bytes());
        bytes.extend(segment);
        bytes.extend([0xFF, 0xC0, 0, 17, 8]);
        bytes.extend(height.to_be_bytes());
        bytes.extend(width.to_be_bytes());
        bytes.extend([3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1, 0, 0]);
        bytes
    }

    /// engine bug review 4: a phone's portrait is stored sideways with an orientation, and the PDF stands it upright.
    #[test]
    fn a_jpeg_keeps_the_orientation_it_was_stored_with() {
        let sideways = jpeg(&jpeg_with(6, (400, 300)));
        assert_eq!(
            sideways.map(|image| (image.width, image.height, image.orientation)),
            Some((400, 300, 6))
        );
        assert_eq!(
            jpeg(&jpeg_with(1, (400, 300))).map(|image| image.orientation),
            Some(1)
        );
        assert_eq!(
            jpeg(&jpeg_with(9, (400, 300))).map(|image| image.orientation),
            Some(1),
            "a number that is no orientation is none"
        );
    }

    #[test]
    fn base64_pads_as_the_standard_does() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn a_picture_reads_back_its_size_from_its_own_bytes() {
        // A 2 by 3 JPEG header: SOI, SOF0 (precision, height, width, three components).
        let jpg = [
            0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0, 3, 0, 2, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1,
            0xFF, 0xD9,
        ];
        let image = jpeg(&jpg).map(|i| (i.width, i.height, i.space));
        assert_eq!(image, Some((2, 3, "DeviceRGB")));
        assert!(
            pdf_image(&CoverImage {
                bytes: b"GIF89a".to_vec(),
                mime: "image/gif",
                alt: None,
                pdf_jpeg: None
            })
            .is_none()
        );
    }

    fn part() -> Vec<crate::OutputBlock> {
        crate::Document::parse("Una frase.\n".to_owned()).output_blocks()
    }

    fn cover() -> CoverImage {
        let jpg = vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0, 30, 0, 20, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1,
            0xFF, 0xD9,
        ];
        CoverImage {
            bytes: jpg,
            mime: "image/jpeg",
            alt: Some("El \"faro\" <al amanecer>".to_owned()),
            pdf_jpeg: None,
        }
    }

    #[test]
    fn the_html_has_the_picture_at_the_top_and_without_it_is_as_it_was() {
        let plain = crate::html_output(&part());
        let with = crate::html_output_with_cover(&part(), Some(&cover()));
        let body = "<body>\n";
        let at = with.find(body).map_or(0, |at| at + body.len());
        assert!(
            with[at..].starts_with("<img src=\"data:image/jpeg;base64,/9j/wAAR"),
            "{with}"
        );
        assert!(with.contains("alt=\"El &quot;faro&quot; &lt;al amanecer&gt;\""));
        assert_eq!(
            with.replace(&with[at..at + with[at..].find('\n').unwrap_or(0) + 1], ""),
            plain
        );
        assert_eq!(crate::html_output_with_cover(&part(), None), plain);
    }

    #[test]
    fn the_pdf_has_a_first_page_with_the_picture_and_the_same_bytes_without_it() {
        let plain = crate::pdf_output(&part());
        assert_eq!(crate::pdf_output_with_cover(&part(), None), plain);
        let with = crate::pdf_output_with_cover(&part(), Some(&cover()));
        let text = String::from_utf8_lossy(&with);
        assert!(
            text.contains("/Im0") && text.contains("/DCTDecode") && text.contains("/Count 2"),
            "{text}"
        );
        assert!(text.contains("/Kids [10 0 R "), "{text}");
        assert!(text.starts_with("%PDF-1.4\n") && text.trim_end().ends_with("%%EOF"));
        // A format a PDF cannot hold as it is leaves the file as it was.
        let gif = CoverImage {
            bytes: b"GIF89a".to_vec(),
            mime: "image/gif",
            alt: None,
            pdf_jpeg: None,
        };
        assert_eq!(crate::pdf_output_with_cover(&part(), Some(&gif)), plain);
    }
}
