//! Where the window's three standard buttons (close, minimise, zoom) sit on macOS.
//!
//! The title bar the design draws (`BarraTitulo`) is 52 points high, and its content line runs through the
//! middle of it, 26 points below the top: the panel toggle and the work's title are centred there. The
//! buttons are drawn 12 points wide, 8 apart, starting 18 points in, so their centres are 24, 44 and 64
//! points from the left edge.
//!
//! Tauri's `trafficLightPosition` does not put them there. It resizes AppKit's title-bar container to the
//! button's height plus the inset and leaves the buttons where AppKit laid them, so the inset names neither
//! the top edge nor the centre of a button; AppKit also lays them out again on its own (a resize, leaving
//! full screen, a new title, a new appearance) and the configured inset is only restored on some of those.
//! So the window is configured without an inset and this module places the buttons through the `NSWindow`
//! API: it makes the title-bar container as high as the drawn bar, puts each button's centre on the drawn
//! line, and does so again after every event that can move them.

use objc2::runtime::AnyObject;
use tauri::{Runtime, Window, WindowEvent};

/// The height of the drawn title bar, in points.
pub(crate) const BAR_HEIGHT: f64 = 52.0;

/// The distance from the top of the window to the line the buttons are centred on: the middle of the bar.
pub(crate) const LINE: f64 = BAR_HEIGHT / 2.0;

/// The centre of the first button, from the left edge: the bar's 18 points of padding and half of 12.
const FIRST_CENTRE: f64 = 24.0;

/// The distance between two buttons' centres: 12 points of button and 8 of gap.
const SPACING: f64 = 20.0;

/// The centre the drawing gives the button at `index` (0 close, 1 minimise, 2 zoom), from the top left of the
/// window's content. The bar grows with the window's zoom and the line with it; the buttons are the system's, and neither grow
/// nor move sideways.
pub(crate) fn drawn_centre(index: usize, zoom: f64) -> (f64, f64) {
    (FIRST_CENTRE + index as f64 * SPACING, LINE * zoom)
}

/// The window is drawn at `zoom` now: its buttons go to the line of its bar.
pub(crate) fn zoomed<R: Runtime>(window: &Window<R>, zoom: f64) {
    with_native(window, move |label, native| {
        mac::zoomed(label, native, zoom)
    });
}

/// One button's frame, in points from the top left of the window's content.
#[cfg(debug_assertions)]
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(crate) struct Button {
    pub name: &'static str,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub centre_x: f64,
    pub centre_y: f64,
}

/// The three buttons of a window and the content they sit in.
#[cfg(debug_assertions)]
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(crate) struct Controls {
    pub content_width: f64,
    pub content_height: f64,
    pub full_screen: bool,
    pub buttons: Vec<Button>,
}

/// Puts the buttons on the drawn line now, and again shortly after, because AppKit finishes some of its own
/// layouts after the event that caused them. It also moves them with no window event (a new appearance, for
/// one), so the buttons are watched: whatever moves one puts the three back.
pub(crate) fn keep_placed<R: Runtime>(window: &Window<R>) {
    place(window);
    let target = window.clone();
    with_native(window, move |label, native| {
        mac::watch(label, native);
        for delay in [0.06, 0.25] {
            let target = target.clone();
            mac::after(delay, move || place(&target));
        }
    });
}

/// Puts the buttons back after the window events that let AppKit move them, and once more when the last of
/// them has passed. A window that is gone leaves nothing behind.
pub(crate) fn on_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    match event {
        WindowEvent::Resized(_)
        | WindowEvent::Focused(_)
        | WindowEvent::ThemeChanged(_)
        | WindowEvent::ScaleFactorChanged { .. }
        | WindowEvent::Moved(_) => {
            place(window);
            let target = window.clone();
            mac::place_again(window.label(), move || place(&target));
        }
        WindowEvent::Destroyed => mac::forget(window.label()),
        _ => {}
    }
}

fn place<R: Runtime>(window: &Window<R>) {
    with_native(window, mac::place);
}

/// Does `job` with the label and the live `NSWindow` of `window`, on the main thread: at once when this is it.
fn with_native<R: Runtime>(
    window: &Window<R>,
    job: impl FnOnce(&str, *mut AnyObject) + Send + 'static,
) {
    let target = window.clone();
    let _ = window.run_on_main_thread(move || {
        if let Ok(native) = target.ns_window() {
            job(target.label(), native.cast());
        }
    });
}

/// Where the buttons are now. Must run on the main thread.
#[cfg(debug_assertions)]
pub(crate) fn measure<R: Runtime>(window: &Window<R>) -> Option<Controls> {
    let ns_window = window.ns_window().ok()?;
    mac::measure(ns_window.cast())
}

#[allow(unsafe_code)]
mod mac {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::{NSPoint, NSRect, NSString};

    use super::{BAR_HEIGHT, drawn_centre};

    const FULL_SCREEN_MASK: usize = 1 << 14;
    /// How long AppKit may take to finish its own layouts after an event, in seconds.
    const SETTLED: f64 = 0.12;

    /// SAFETY (all calls here): the pointer is the live `NSWindow` of a Tauri window and every call runs on
    /// AppKit's main thread, where the window's views are used.
    unsafe fn button(window: *mut AnyObject, index: usize) -> *mut AnyObject {
        unsafe { msg_send![window, standardWindowButton: index] }
    }

    /// The bounds of what the window holds; nothing while it is closing, when it has let go of its content.
    unsafe fn content_bounds(window: *mut AnyObject) -> Option<NSRect> {
        unsafe {
            let content: *mut AnyObject = msg_send![window, contentView];
            if content.is_null() {
                return None;
            }
            Some(msg_send![content, bounds])
        }
    }

    unsafe fn full_screen(window: *mut AnyObject) -> bool {
        unsafe {
            let mask: usize = msg_send![window, styleMask];
            mask & FULL_SCREEN_MASK != 0
        }
    }

    /// What is kept of a window until it is destroyed.
    struct Kept {
        /// How large it is drawn: the system's notices, which place the buttons too, do not say it.
        zoom: f64,
        /// What tells that one of its views has moved.
        watchers: Vec<Retained<AnyObject>>,
        /// The timer of the pass that waits.
        again: Option<Retained<AnyObject>>,
    }

    impl Default for Kept {
        fn default() -> Self {
            Self {
                zoom: 1.0,
                watchers: Vec::new(),
                again: None,
            }
        }
    }

    thread_local! {
        /// By the label of the window.
        static KEPT: RefCell<HashMap<String, Kept>> = RefCell::default();
        /// Placing the buttons moves them, which says so to the watchers; those must not place them again.
        static PLACING: Cell<bool> = const { Cell::new(false) };
    }

    /// Changes what is kept of a window.
    fn keep<T>(label: &str, change: impl FnOnce(&mut Kept) -> T) -> T {
        KEPT.with_borrow_mut(|kept| change(kept.entry(label.to_owned()).or_default()))
    }

    /// Runs `job` on the main thread after `delay` seconds.
    pub(super) fn after(delay: f64, job: impl Fn() + 'static) -> Retained<AnyObject> {
        let block = RcBlock::new(move |_: *mut AnyObject| job());
        // SAFETY: the timer is made on the main thread, whose loop runs it there, and it keeps the block.
        unsafe {
            msg_send![
                class!(NSTimer),
                scheduledTimerWithTimeInterval: delay,
                repeats: false,
                block: &*block
            ]
        }
    }

    /// Places the buttons once more when AppKit has settled. Each event puts it off, so one pass waits however
    /// many events there are.
    pub(super) fn place_again(label: &str, place: impl Fn() + 'static) {
        let timer = after(SETTLED, place);
        if let Some(earlier) = keep(label, |kept| kept.again.replace(timer)) {
            stop(&earlier);
        }
    }

    fn stop(timer: &AnyObject) {
        // SAFETY: a timer made by `after`, on the thread that made it.
        unsafe { msg_send![timer, invalidate] }
    }

    /// Runs the loop of this thread for a while, as AppKit runs the main one's.
    #[cfg(test)]
    pub(super) fn run_loop(seconds: f64) {
        // SAFETY: the loop belongs to the thread that asks.
        unsafe {
            let until: *mut AnyObject =
                msg_send![class!(NSDate), dateWithTimeIntervalSinceNow: seconds];
            let this: *mut AnyObject = msg_send![class!(NSRunLoop), currentRunLoop];
            let _: () = msg_send![this, runUntilDate: until];
        }
    }

    /// Lets go of what was kept of a window that is gone.
    pub(super) fn forget(label: &str) {
        let Some(kept) = KEPT.with_borrow_mut(|kept| kept.remove(label)) else {
            return;
        };
        if let Some(waiting) = &kept.again {
            stop(waiting);
        }
        // SAFETY: the notification centre gave these observers, and takes back each one.
        unsafe {
            let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
            for watcher in &kept.watchers {
                let _: () = msg_send![center, removeObserver: &**watcher];
            }
        }
    }

    /// Puts the three buttons back whenever AppKit moves any of them or the bar that holds them.
    pub(super) fn watch(label: &str, window: *mut AnyObject) {
        // SAFETY: see `button`. A view of another window can have the address of one of these once this window
        // is gone: the watched window is only used when the view that moved is in it now, so it is alive.
        unsafe {
            if window.is_null() {
                return;
            }
            let close = button(window, 0);
            if close.is_null() {
                return;
            }
            let strip: *mut AnyObject = msg_send![close, superview];
            let container: *mut AnyObject = msg_send![strip, superview];
            let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
            let name = NSString::from_str("NSViewFrameDidChangeNotification");
            let window_address = window as usize;
            let views = [
                button(window, 0),
                button(window, 1),
                button(window, 2),
                strip,
                container,
            ];
            for view in views.into_iter().filter(|view| !view.is_null()) {
                let named = label.to_owned();
                let block = RcBlock::new(move |notification: *mut AnyObject| {
                    let moved: *mut AnyObject = msg_send![notification, object];
                    let holder: *mut AnyObject = msg_send![moved, window];
                    if holder as usize == window_address {
                        place(&named, holder);
                    }
                });
                let nil: *mut AnyObject = std::ptr::null_mut();
                let watcher: Retained<AnyObject> = msg_send![
                    center,
                    addObserverForName: &*name,
                    object: view,
                    queue: nil,
                    usingBlock: &*block
                ];
                keep(label, |kept| kept.watchers.push(watcher));
            }
        }
    }

    pub(super) fn zoomed(label: &str, window: *mut AnyObject, zoom: f64) {
        keep(label, |kept| kept.zoom = zoom);
        place(label, window);
    }

    pub(super) fn place(label: &str, window: *mut AnyObject) {
        if PLACING.get() {
            return;
        }
        PLACING.set(true);
        place_now(window, keep(label, |kept| kept.zoom));
        PLACING.set(false);
    }

    /// Makes the container of the title bar as high as the drawn one.
    unsafe fn raise_bar(container: *mut AnyObject, high: f64) {
        unsafe {
            if container.is_null() {
                return;
            }
            let outer: *mut AnyObject = msg_send![container, superview];
            if outer.is_null() {
                return;
            }
            let outer_bounds: NSRect = msg_send![outer, bounds];
            let mut frame: NSRect = msg_send![container, frame];
            frame.size.height = high;
            frame.origin.y = outer_bounds.size.height - high;
            let _: () = msg_send![container, setFrame: frame];
        }
    }

    fn place_now(window: *mut AnyObject, drawn: f64) {
        // SAFETY: see `button`.
        unsafe {
            if window.is_null() || full_screen(window) {
                return;
            }
            let (close, minimize, zoom) = (button(window, 0), button(window, 1), button(window, 2));
            if close.is_null() || minimize.is_null() || zoom.is_null() {
                return;
            }
            let strip: *mut AnyObject = msg_send![close, superview];
            if strip.is_null() {
                return;
            }
            let Some(content) = content_bounds(window) else {
                return;
            };
            raise_bar(msg_send![strip, superview], BAR_HEIGHT * drawn);
            let height = content.size.height;
            for (index, view) in [close, minimize, zoom].into_iter().enumerate() {
                let (x, from_top) = drawn_centre(index, drawn);
                let centre_in_window = NSPoint::new(x, height - from_top);
                let nil: *mut AnyObject = std::ptr::null_mut();
                let centre: NSPoint =
                    msg_send![strip, convertPoint: centre_in_window, fromView: nil];
                let size: NSRect = msg_send![view, frame];
                let origin = NSPoint::new(
                    centre.x - size.size.width / 2.0,
                    centre.y - size.size.height / 2.0,
                );
                let _: () = msg_send![view, setFrameOrigin: origin];
            }
        }
    }

    #[cfg(debug_assertions)]
    pub(super) fn measure(window: *mut AnyObject) -> Option<super::Controls> {
        // SAFETY: see `button`.
        unsafe {
            if window.is_null() {
                return None;
            }
            let bounds = content_bounds(window)?;
            let height = bounds.size.height;
            let mut buttons = Vec::new();
            for (index, name) in ["close", "minimize", "zoom"].into_iter().enumerate() {
                let view = button(window, index);
                if view.is_null() {
                    return None;
                }
                let own: NSRect = msg_send![view, bounds];
                let nil: *mut AnyObject = std::ptr::null_mut();
                let rect: NSRect = msg_send![view, convertRect: own, toView: nil];
                let size = rect.size;
                buttons.push(super::Button {
                    name,
                    x: rect.origin.x,
                    y: height - rect.origin.y - size.height,
                    width: size.width,
                    height: size.height,
                    centre_x: rect.origin.x + size.width / 2.0,
                    centre_y: height - (rect.origin.y + size.height / 2.0),
                });
            }
            Some(super::Controls {
                content_width: bounds.size.width,
                content_height: height,
                full_screen: full_screen(window),
                buttons,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pass_waits_however_many_events_there_are_and_none_once_the_window_is_gone() {
        use std::cell::Cell;
        use std::rc::Rc;

        let placed = Rc::new(Cell::new(0));
        let event = |label: &str| {
            let placed = Rc::clone(&placed);
            mac::place_again(label, move || placed.set(placed.get() + 1));
        };
        for _ in 0..50 {
            event("main");
        }
        event("settings");
        mac::forget("settings");
        mac::run_loop(0.5);
        assert_eq!(placed.get(), 1);
    }

    #[test]
    fn the_buttons_are_centred_on_the_line_the_bar_draws() {
        let canvas = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../design/canvas/BarraTitulo.dc.html"
        ))
        .unwrap_or_default();
        assert!(
            canvas.contains("min-height: 52px"),
            "the bar is drawn 52 high"
        );
        assert!(
            canvas.contains("padding: 0 12px 0 18px"),
            "the bar is drawn 18 in"
        );
        assert!(
            canvas.contains("margin-right: 14px"),
            "the lights are drawn 14 before the bar's first control"
        );
        for (index, expected) in [24.0, 44.0, 64.0].into_iter().enumerate() {
            assert_eq!(drawn_centre(index, 1.0), (expected, 26.0));
            assert_eq!(drawn_centre(index, 1.5), (expected, 39.0));
        }
    }
}
