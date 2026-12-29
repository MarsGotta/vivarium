//! How large the whole app is drawn (the author's decision of 29 December 2026): the one size she chooses in Ajustes moves
//! everything, with the web view's own page zoom.
//!
//! The rule is here and only here. With `z` what she chose, a window is zoomed by `k`: `z`, never under 1 (the smallest letters
//! are 11 px) and never over what the window has room for, the layout being made for 960 × 600 points. The page reads the `k` it
//! really has and gives the text of the work the rest, `z / k` (`ui/src/rules/text.ts`), so that what she reads and writes is
//! at exactly `z`.

use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Manager, Runtime, WebviewWindow, Window, WindowEvent};
use vivarium_engine::Engine;

/// The size the text is drawn at, in points: the 100 % of the slider.
const DRAWN: f64 = 18.0;

/// The window the layout is made for, in points.
const LAYOUT: (f64, f64) = (960.0, 600.0);

/// The size she chose, and the one window that keeps its zoom while she holds the slider in it: zooming that one would move
/// the slider from under her hand.
#[derive(Default)]
pub(crate) struct Zoom(Mutex<Chosen>);

#[derive(Default)]
struct Chosen {
    /// In points of the text; none before the space's settings are read.
    size: Option<u8>,
    held: Option<String>,
}

impl Zoom {
    fn chosen(&self) -> MutexGuard<'_, Chosen> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn size(&self) -> f64 {
        self.chosen().size.map_or(DRAWN, f64::from)
    }
}

/// The zoom of a window `width` × `height` points when her size is `z`. The room is taken in hundredths, rounded down, so that it
/// never flickers between two while the window is resized.
pub(crate) fn window_zoom(z: f64, width: f64, height: f64) -> f64 {
    let room = (width * 100.0 / LAYOUT.0)
        .min(height * 100.0 / LAYOUT.1)
        .floor()
        / 100.0;
    z.min(room).max(1.0)
}

/// Zooms the window for the room it has now.
pub(crate) fn fit<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    let zoom = window.app_handle().state::<Zoom>();
    if zoom.chosen().held.as_deref() == Some(window.label()) {
        return Ok(());
    }
    let points = window
        .inner_size()?
        .to_logical::<f64>(window.scale_factor()?);
    let k = window_zoom(zoom.size() / DRAWN, points.width, points.height);
    window.set_zoom(k)?;
    crate::window_controls::zoomed(&window.as_ref().window(), k);
    Ok(())
}

/// A window that could not be zoomed stays as it was, and the record says so.
fn fit_noted<R: Runtime>(window: &WebviewWindow<R>) {
    if let Err(error) = fit(window) {
        eprintln!("Vivarium could not zoom a window: {error}");
        crate::record::gave_up("window", "zoom");
    }
}

/// Reads her size from the space and zooms what is open, before the first paint.
pub(crate) fn start(app: &AppHandle) {
    if let Ok(text) = app.state::<Engine>().text_settings(None) {
        app.state::<Zoom>().chosen().size = Some(text.size);
    }
    app.webview_windows().values().for_each(fit_noted);
}

/// Every window follows the size she has chosen now.
pub(crate) fn follow(app: &AppHandle, size: u8) {
    app.state::<Zoom>().chosen().size = Some(size);
    app.webview_windows().values().for_each(fit_noted);
}

/// The window keeps its zoom while she holds the slider in it, and takes the new one when she lets go. A window that opens
/// holds nothing.
pub(crate) fn hold<R: Runtime>(window: &WebviewWindow<R>, held: bool) {
    window.app_handle().state::<Zoom>().chosen().held = held.then(|| window.label().to_owned());
    if !held {
        fit_noted(window);
    }
}

/// The room of a window changes when it is resized, goes full screen or moves to another screen.
pub(crate) fn on_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    if !matches!(
        event,
        WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
    ) {
        return;
    }
    if let Some(window) = window.app_handle().get_webview_window(window.label()) {
        fit_noted(&window);
    }
}

#[cfg(test)]
mod tests {
    use super::window_zoom;

    /// Width and height of a window in points, and its zoom at 80, 100, 130, 150 and 200 %.
    const ROOMS: [((f64, f64), [f64; 5]); 5] = [
        ((960.0, 600.0), [1.0, 1.0, 1.0, 1.0, 1.0]),
        ((1440.0, 900.0), [1.0, 1.0, 1.3, 1.5, 1.5]),
        ((1728.0, 1117.0), [1.0, 1.0, 1.3, 1.5, 1.8]),
        // Tall and narrow: the width decides.
        ((1000.0, 1400.0), [1.0, 1.0, 1.04, 1.04, 1.04]),
        // Smaller than the layout, as a split screen can make it: never under 1.
        ((700.0, 500.0), [1.0, 1.0, 1.0, 1.0, 1.0]),
    ];

    #[test]
    fn the_window_zooms_as_far_as_it_has_room_for_and_never_under_one() {
        for ((width, height), expected) in ROOMS {
            for (z, k) in [0.8, 1.0, 1.3, 1.5, 2.0].into_iter().zip(expected) {
                let zoom = window_zoom(z, width, height);
                assert!(
                    (zoom - k).abs() < 1e-9,
                    "{z} in {width}×{height} gave {zoom}"
                );
                assert!(zoom >= 1.0 && zoom <= z.max(1.0));
            }
        }
    }

    #[test]
    fn a_window_that_grows_never_goes_back_to_a_smaller_zoom() {
        let zooms: Vec<f64> = (960..=1920)
            .map(|width| window_zoom(2.0, f64::from(width), 1200.0))
            .collect();
        assert!(
            zooms
                .windows(2)
                .all(|pair| pair[0] <= pair[1] && pair[1] - pair[0] <= 0.011)
        );
    }
}
