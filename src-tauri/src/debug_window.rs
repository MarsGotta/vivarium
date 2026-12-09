//! Debug builds only (`main.rs` declares this module under `#[cfg(debug_assertions)]`, so none of it, nor
//! the name of its setting, is in the app the author installs).
//!
//! `VIVARIUM_DEBUG_WINDOW=offscreen` opens the app where the author's screen cannot show it, so running
//! the whole checks never puts a window in front of them, never lists the app in the Dock or the app
//! switcher, and never takes the keyboard focus (the checks set it for every launch, in
//! `tests/whole/support/app.mjs`). Four things make that so, and each one is needed:
//!
//! - the window has no frame, because macOS pulls a window with a title bar back onto a screen, and
//!   leaves one without it where it is put;
//! - it is created far from every screen, so it is never on one, not even for a moment;
//! - the app is an accessory, the activation policy of an app with no Dock icon and no place in the
//!   app switcher, and it does not activate itself when it starts (`shell::prepare` does not focus it
//!   either);
//! - WebKit's background throttling is off, so the page keeps running its timers as one in view does, and
//!   WebKit is told not to judge the page by what the screens show (`keep_visible`), so it reads as
//!   visible and not as hidden, which it would be in a window nobody can see.

use tauri::utils::config::BackgroundThrottlingPolicy;
use tauri::{App, Builder, Context, Runtime, WebviewWindow};

/// The setting's name, and the one value it takes.
const SETTING: &str = "VIVARIUM_DEBUG_WINDOW";
const OFFSCREEN: &str = "offscreen";

/// Where the window opens, in points from the corner of the main screen: farther than any arrangement of
/// screens reaches.
const FAR_AWAY: f64 = -30_000.0;

/// Whether this launch asked for the window off screen.
pub(crate) fn offscreen() -> bool {
    std::env::var(SETTING).as_deref() == Ok(OFFSCREEN)
}

/// The app does not take the focus at launch, whichever app holds it.
pub(crate) fn builder<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    #[cfg(target_os = "macos")]
    if offscreen() {
        return builder.activate_ignoring_other_apps(false);
    }
    builder
}

/// The window the configuration describes opens as described above. The installed app's
/// `tauri.conf.json` is untouched: this changes the copy the debug build reads.
pub(crate) fn context<R: Runtime>(context: &mut Context<R>) {
    if !offscreen() {
        return;
    }
    for window in &mut context.config_mut().app.windows {
        window.decorations = false;
        // The traffic lights belong to a frame: Tao expects to find them and stops without one.
        window.traffic_light_position = None;
        window.center = false;
        window.x = Some(FAR_AWAY);
        window.y = Some(FAR_AWAY);
        window.focus = false;
        window.background_throttling = Some(BackgroundThrottlingPolicy::Disabled);
    }
}

/// The app has no Dock icon and is not in the app switcher.
pub(crate) fn app<R: Runtime>(app: &mut App<R>) {
    #[cfg(target_os = "macos")]
    if offscreen() {
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// WebKit calls a page hidden when no screen shows its window, however the window is ordered in; that
/// stops its rendering and holds back its timers. Asking its web view to leave the window's occlusion out
/// of that judgement keeps the page "visible", as the author's own window is.
pub(crate) fn keep_visible<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    window.with_webview(|webview| leave_occlusion_out(webview.inner()))?;
    #[cfg(not(target_os = "macos"))]
    let _ = window;
    Ok(())
}

/// WebKit's own switch, which its public API does not offer: `-[WKWebView _setWindowOcclusionDetectionEnabled:]`.
/// WebKit judges the page again only when something about the view changes, so the view is hidden and shown
/// once, right after the switch. A WebKit without the switch is left as it is.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn leave_occlusion_out(web_view: *mut std::ffi::c_void) {
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{msg_send, sel};

    let web_view: *mut AnyObject = web_view.cast();
    if web_view.is_null() {
        return;
    }
    // SAFETY: Tauri hands over the window's WKWebView on the main thread, and it lives as long as the
    // window does. The selector is asked for first, so a WebKit that lacks it is never sent it.
    unsafe {
        let has: Bool =
            msg_send![web_view, respondsToSelector: sel!(_setWindowOcclusionDetectionEnabled:)];
        if has.as_bool() {
            let _: () = msg_send![web_view, _setWindowOcclusionDetectionEnabled: Bool::NO];
            let _: () = msg_send![web_view, setHidden: Bool::YES];
            let _: () = msg_send![web_view, setHidden: Bool::NO];
        }
    }
}
