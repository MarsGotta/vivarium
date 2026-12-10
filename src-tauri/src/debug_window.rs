//! Debug builds only (`main.rs` declares this module under `#[cfg(debug_assertions)]`, so none of it, nor
//! the name of its setting, is in the app the author installs).
//!
//! `VIVARIUM_DEBUG_WINDOW=offscreen` opens the app where the author's screen cannot show it, so running
//! the whole checks never puts a window in front of them, never lists the app in the Dock or the app
//! switcher, and never takes the keyboard focus (the checks set it for every launch, in
//! `tests/whole/support/app.mjs`). These things make that so, and each one is needed:
//!
//! - AppKit's frame constraint is overridden before any window is made, because otherwise AppKit pulls a
//!   window that lies wholly off a screen back onto the nearest one whenever its frame is set, and Tauri
//!   sets the window's position as it opens;
//! - the window is created far from every screen and is put outside the union of every screen's frame,
//!   not only the main one, so no arrangement of displays reaches it, from the moment it opens. Only its
//!   place changes: it keeps the decorations the author's window has, the native close, minimize and zoom
//!   controls, so the design checks see the same title bar;
//! - the app is an accessory, the activation policy of an app with no Dock icon and no place in the
//!   app switcher, and it does not activate itself when it starts (`shell::prepare` does not focus it
//!   either). The policy is set on the runtime before it runs (`app`), because Tao applies it as the app
//!   finishes launching, before any setup hook;
//! - WebKit's background throttling is off, so the page keeps running its timers as one in view does, and
//!   WebKit is told not to judge the page by what the screens show (`keep_visible`), so it reads as
//!   visible and not as hidden, which it would be in a window nobody can see.

use tauri::utils::config::BackgroundThrottlingPolicy;
use tauri::{App, Builder, Context, Runtime, WebviewWindow, WebviewWindowBuilder};

#[cfg(target_os = "macos")]
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
#[cfg(target_os = "macos")]
use objc2::{class, msg_send, sel};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSPoint, NSRect, NSSize};

/// The setting's name, and the one value it takes.
const SETTING: &str = "VIVARIUM_DEBUG_WINDOW";
const OFFSCREEN: &str = "offscreen";

/// Where the window is first created, in points from the corner of the main screen: farther than any
/// arrangement of screens reaches. It is then placed precisely outside every screen (`place_offscreen`).
const FAR_AWAY: f64 = -30_000.0;

/// How far outside the union of every screen's frame the window is put, in points, so no display touches it.
const CLEAR_OF_SCREENS: f64 = 1_000.0;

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
/// `tauri.conf.json` is untouched: this changes the copy the debug build reads. Only the window's place
/// changes; its decorations stay as configured, so the native window controls are still drawn.
/// The test window also gets a fresh WebKit data store so onboarding does not touch an installed profile.
pub(crate) fn context<R: Runtime>(context: &mut Context<R>) {
    if !offscreen() {
        return;
    }
    for window in &mut context.config_mut().app.windows {
        window.center = false;
        window.x = Some(FAR_AWAY);
        window.y = Some(FAR_AWAY);
        window.focus = false;
        window.incognito = true;
        window.background_throttling = Some(BackgroundThrottlingPolicy::Disabled);
    }
    // Before any window is made: stop AppKit constraining frames back onto a screen, so the window the
    // configuration puts far away stays there from the moment it opens, never on a screen even for a
    // moment while Tauri sets its position.
    #[cfg(target_os = "macos")]
    leave_frame_unconstrained();
}

/// Applies the offscreen launch settings to a window created after startup.
pub(crate) fn secondary_window<'a, R: Runtime, M: tauri::Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    if offscreen() {
        return builder
            .position(FAR_AWAY, FAR_AWAY)
            .focused(false)
            .background_throttling(BackgroundThrottlingPolicy::Disabled);
    }
    builder.center()
}

/// The app has no Dock icon and is not in the app switcher. Called after the runtime is built and before
/// it runs: Tao applies the activation policy as the app finishes launching, before any setup hook, so the
/// policy must be set on the runtime beforehand to hold from the moment the app registers with the system.
pub(crate) fn app<R: Runtime>(app: &mut App<R>) {
    #[cfg(target_os = "macos")]
    if offscreen() {
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// The window is put outside the union of every screen's frame, not only the main one. AppKit is already
/// stopped from pulling it back onto a screen (`context` overrode the frame constraint before it opened),
/// so it stays where it is put.
pub(crate) fn place_offscreen<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let ns_window = window.ns_window()?;
        if !ns_window.is_null() {
            move_outside_every_screen(ns_window.cast());
        }
        // macOS makes a Touch Bar window (a TUINSWindow) for the app a little after its own window opens.
        // It is not the author's window, but it is a window of the app all the same, so it is put outside
        // every screen too. It appears after this runs, so it is looked for and moved for a short while.
        let later = window.clone();
        std::thread::spawn(move || {
            for _ in 0..75 {
                std::thread::sleep(std::time::Duration::from_millis(40));
                if later
                    .run_on_main_thread(move_app_windows_offscreen)
                    .is_err()
                {
                    break;
                }
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = window;
    Ok(())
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

/// Puts every window the app has outside the union of every screen's frame. The Touch Bar window is made
/// after the app's own window, so this is run once more after it exists.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn move_app_windows_offscreen() {
    // SAFETY: the app's windows are read and their frames set on the main thread, where they live.
    unsafe {
        let nsapp: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let windows: *mut AnyObject = msg_send![nsapp, windows];
        let count: usize = msg_send![windows, count];
        for index in 0..count {
            let window: *mut AnyObject = msg_send![windows, objectAtIndex: index];
            move_outside_every_screen(window);
        }
    }
}

/// Puts the window outside the union of every screen's frame, keeping its size. The frame constraint is
/// already overridden, so AppKit leaves it where it is put.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn move_outside_every_screen(window: *mut AnyObject) {
    // SAFETY: the window is a valid NSWindow on the main thread, and it lives as long as the app does.
    // Its frame is read and set on that thread.
    unsafe {
        let frame: NSRect = msg_send![window, frame];
        let origin = clear_of_every_screen(frame.size);
        let _: () =
            msg_send![window, setFrame: NSRect::new(origin, frame.size), display: Bool::YES];
    }
}

/// AppKit pulls a window that lies wholly off a screen back onto the nearest one whenever its frame is
/// set, through `constrainFrameRect:toScreen:`. Overriding that method to leave the frame as proposed is
/// what lets the window stay outside every screen. It is overridden on NSWindow itself, before any window
/// is made, so the window Tauri opens far away is never pulled back, not even for a moment as it opens.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn leave_frame_unconstrained() {
    // SAFETY: NSWindow is a valid class. The override is installed with NSWindow's own type encoding for
    // the method, and the implementation's signature matches it.
    unsafe {
        let class: *const AnyClass = class!(NSWindow);
        let selector = sel!(constrainFrameRect:toScreen:);
        let imp: Imp = std::mem::transmute(
            keep_frame
                as unsafe extern "C" fn(*mut AnyObject, Sel, NSRect, *mut AnyObject) -> NSRect,
        );
        let inherited = objc2::ffi::class_getInstanceMethod(class, selector);
        let types = objc2::ffi::method_getTypeEncoding(inherited);
        if !objc2::ffi::class_addMethod(class.cast_mut(), selector, imp, types).as_bool() {
            let method = objc2::ffi::class_getInstanceMethod(class, selector);
            objc2::ffi::method_setImplementation(method, imp);
        }
    }
}

/// The override itself: leave the frame exactly as proposed, so AppKit never pulls the window onto a screen.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
unsafe extern "C" fn keep_frame(
    _window: *mut AnyObject,
    _sel: Sel,
    frame: NSRect,
    _screen: *mut AnyObject,
) -> NSRect {
    frame
}

/// A point for the window's bottom-left corner that lies outside the union of every screen's frame: below
/// and to the left of the lowest, left-most corner any screen reaches, so no arrangement of displays
/// touches it.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn clear_of_every_screen(size: NSSize) -> NSPoint {
    // SAFETY: NSScreen's list and each frame are read on the main thread; nothing is mutated.
    unsafe {
        let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
        let count: usize = msg_send![screens, count];
        if count == 0 {
            return NSPoint::new(FAR_AWAY, FAR_AWAY);
        }
        let (mut min_x, mut min_y) = (f64::MAX, f64::MAX);
        for index in 0..count {
            let screen: *mut AnyObject = msg_send![screens, objectAtIndex: index];
            let frame: NSRect = msg_send![screen, frame];
            min_x = min_x.min(frame.origin.x);
            min_y = min_y.min(frame.origin.y);
        }
        NSPoint::new(
            min_x - size.width - CLEAR_OF_SCREENS,
            min_y - size.height - CLEAR_OF_SCREENS,
        )
    }
}

/// WebKit's own switch, which its public API does not offer: `-[WKWebView _setWindowOcclusionDetectionEnabled:]`.
/// WebKit judges the page again only when something about the view changes, so the view is hidden and shown
/// once, right after the switch. A WebKit without the switch is left as it is.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn leave_occlusion_out(web_view: *mut std::ffi::c_void) {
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
