//! A PDF read with the reader macOS brings (PDFKit): the text of each page, and a page drawn as a picture.
//! The file is the author's and untrusted; only its words and its drawing leave this module, never a link or
//! an action of it.
//!
//! `objc2-pdf-kit` marks its calls unsafe because Objective-C objects carry no thread or lifetime rules in
//! the type; each object here is made, used and dropped inside one autorelease pool on one thread.

/// The most pages whose text is read.
const MOST_PAGES: usize = 2000;
/// How wide a page is drawn: twice the 480 it is shown at, so that it stays sharp.
const DRAWN: f64 = 960.0;

/// The text of each page, or `None` when the file is no PDF that can be read or it asks for a password.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub(crate) fn pages(bytes: &[u8]) -> Option<Vec<String>> {
    use objc2::AnyThread;
    use objc2_foundation::NSData;
    use objc2_pdf_kit::PDFDocument;

    objc2::rc::autoreleasepool(|_| {
        let data = NSData::with_bytes(bytes);
        // SAFETY: a new document over bytes it copies, used only here.
        unsafe {
            let document = PDFDocument::initWithData(PDFDocument::alloc(), &data)?;
            if document.isLocked() {
                return None;
            }
            let count = document.pageCount().min(MOST_PAGES);
            let text = |at| {
                document
                    .pageAtIndex(at)
                    .and_then(|page| page.string())
                    .map_or_else(String::new, |found| found.to_string())
            };
            Some((0..count).map(text).collect())
        }
    })
}

/// One page, counted from 1, as a `data:` address of a PNG.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub(crate) fn drawn(bytes: &[u8], page: usize) -> Option<String> {
    use objc2::AnyThread;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep};
    use objc2_foundation::{NSData, NSDataBase64EncodingOptions, NSDictionary, NSSize};
    use objc2_pdf_kit::{PDFDisplayBox, PDFDocument};

    objc2::rc::autoreleasepool(|_| {
        let data = NSData::with_bytes(bytes);
        // SAFETY: every object is made here, used here and released with the pool.
        unsafe {
            let document = PDFDocument::initWithData(PDFDocument::alloc(), &data)?;
            let page = document.pageAtIndex(page.checked_sub(1)?)?;
            // Room for a page twice as tall as it is wide: the width is what decides.
            let size = NSSize::new(DRAWN, 2.0 * DRAWN);
            let picture = page.thumbnailOfSize_forBox(size, PDFDisplayBox::CropBox);
            let tiff = picture.TIFFRepresentation()?;
            let bitmap = NSBitmapImageRep::imageRepWithData(&tiff)?;
            let png = bitmap.representationUsingType_properties(
                NSBitmapImageFileType::PNG,
                &NSDictionary::new(),
            )?;
            let text = png.base64EncodedStringWithOptions(NSDataBase64EncodingOptions::empty());
            Some(format!("data:image/png;base64,{text}"))
        }
    })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn pages(_bytes: &[u8]) -> Option<Vec<String>> {
    None
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn drawn(_bytes: &[u8], _page: usize) -> Option<String> {
    None
}
