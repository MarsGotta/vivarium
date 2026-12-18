//! Where a window of the app may go: only to the app's own pages. A link followed in a part that is
//! not editable, or a link dropped on the window, must never replace the app with a web page, or with
//! a document of the media scheme; the navigation is refused and the window stays where it is.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Runtime, Url};

/// Whether a window may navigate to `url`: the app's own address (`tauri://localhost`, where the
/// built interface is served), a blank page, and in a debug build the development server.
pub(crate) fn allowed(url: &Url) -> bool {
    match url.scheme() {
        "tauri" => url.host_str() == Some("localhost"),
        "about" => url.as_str() == "about:blank",
        #[cfg(debug_assertions)]
        "http" => url.host_str() == Some("localhost") && url.port() == Some(1420),
        _ => false,
    }
}

/// The plugin that asks every navigation of every window of the app.
pub(crate) fn guard<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation-guard")
        .on_navigation(|_webview, url| allowed(url))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn only_the_apps_own_pages_are_allowed() -> Test {
        assert!(allowed(&Url::parse("tauri://localhost/index.html")?));
        assert!(allowed(&Url::parse(
            "tauri://localhost/index.html?settings"
        )?));
        assert!(allowed(&Url::parse("about:blank")?));
        Ok(())
    }

    #[test]
    fn a_web_page_or_a_media_document_is_refused() -> Test {
        for address in [
            "https://example.com/",
            "http://example.com/",
            "http://localhost:8080/",
            "tauri://evil.example/",
            "vivarium-media://localhost/work/x.assets/a.svg",
            "file:///etc/hosts",
            "javascript:alert(1)",
            "data:text/html,hi",
            "about:srcdoc",
        ] {
            assert!(!allowed(&Url::parse(address)?), "{address}");
        }
        Ok(())
    }
}
