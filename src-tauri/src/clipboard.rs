use vivarium_engine::EngineError;

#[cfg(target_os = "macos")]
pub(crate) fn write(plain: &str, html: &str) -> Result<(), EngineError> {
    use objc2::runtime::ProtocolObject;
    use objc2_app_kit::{
        NSPasteboard, NSPasteboardContentsOptions, NSPasteboardItem, NSPasteboardWriting,
    };
    use objc2_foundation::{NSArray, NSData, NSString};

    objc2::rc::autoreleasepool(|_| {
        let item = NSPasteboardItem::new();
        // These are the identifiers for NSPasteboardTypeString and NSPasteboardTypeHTML.
        let text_type = NSString::from_str("public.utf8-plain-text");
        let html_type = NSString::from_str("public.html");
        if !item.setString_forType(&NSString::from_str(plain), &text_type)
            || !item.setData_forType(&NSData::with_bytes(html.as_bytes()), &html_type)
        {
            return Err(EngineError::Io(
                "could not prepare both clipboard formats".to_owned(),
            ));
        }
        let item = ProtocolObject::<dyn NSPasteboardWriting>::from_retained(item);
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.prepareForNewContentsWithOptions(NSPasteboardContentsOptions::CurrentHostOnly);
        if !pasteboard.writeObjects(&NSArray::from_retained_slice(&[item])) {
            return Err(EngineError::Io(
                "the pasteboard refused the copy".to_owned(),
            ));
        }
        Ok(())
    })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn write(_plain: &str, _html: &str) -> Result<(), EngineError> {
    Err(EngineError::Io("publishing copy requires macOS".to_owned()))
}
