//! The Mac's clipboard: what Vivarium puts on it, whether it holds something a text can take, and cutting, copying and pasting
//! where the keyboard is.

use tauri::WebviewWindow;
use vivarium_engine::{EditAction, EngineError, PasteOffer};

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

/// What the clipboard holds that a text can take. Only its kinds are read, never what it holds.
#[cfg(target_os = "macos")]
pub(crate) fn offer() -> PasteOffer {
    use objc2_app_kit::NSPasteboard;
    use objc2_foundation::{NSArray, NSString};

    objc2::rc::autoreleasepool(|_| {
        let pasteboard = NSPasteboard::generalPasteboard();
        let holds = |kinds: &[&str]| {
            let kinds: Vec<_> = kinds.iter().map(|kind| NSString::from_str(kind)).collect();
            pasteboard
                .availableTypeFromArray(&NSArray::from_retained_slice(&kinds))
                .is_some()
        };
        PasteOffer {
            words: holds(&["public.utf8-plain-text", "public.html", "public.rtf"]),
            files: holds(&["public.file-url", "public.png", "public.tiff"]),
        }
    })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn offer() -> PasteOffer {
    PasteOffer::default()
}

/// Cuts, copies or pastes where the keyboard is in the window, as the Edición menu does.
#[cfg(target_os = "macos")]
pub(crate) fn edit(window: &WebviewWindow, action: EditAction) -> tauri::Result<()> {
    window.with_webview(move |webview| perform(webview.inner(), action))
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn perform(view: *mut std::ffi::c_void, action: EditAction) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;

    let sender: *const AnyObject = std::ptr::null();
    let view = view.cast::<AnyObject>();
    // SAFETY: with_webview supplies the live WKWebView on AppKit's main thread, which answers the three editing actions of
    // NSResponder and takes no sender.
    unsafe {
        match action {
            EditAction::Cut => msg_send![view, cut: sender],
            EditAction::Copy => msg_send![view, copy: sender],
            EditAction::Paste => msg_send![view, paste: sender],
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn edit(_window: &WebviewWindow, _action: EditAction) -> tauri::Result<()> {
    Ok(())
}
