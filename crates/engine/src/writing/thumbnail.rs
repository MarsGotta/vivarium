//! Small pictures of the author's pictures, for the lists, the map and the cards: a long list never loads each file at its full
//! size. A thumbnail is made once, kept under `.vivarium/cache/thumbs/` and named by the hash of the file and the size, so a changed
//! file gets a new one and the whole folder can be deleted and made again. It is never written inside the author's own folders.

use std::io::Cursor;
use std::sync::{Condvar, Mutex, PoisonError};

use image::ImageFormat;

use crate::base::picture::upright;

/// How many pictures are read and decoded at once: a list that asks for many thumbnails waits its turn instead of holding
/// a picture in memory for each of them.
pub(crate) const AT_ONCE: usize = 3;

/// A counted place at the door: `enter` waits while `limit` holders are in, and leaving frees a place.
pub(crate) struct Gate {
    pub(crate) inside: Mutex<usize>,
    freed: Condvar,
    limit: usize,
}

pub(crate) struct Place<'a>(&'a Gate);

impl Gate {
    pub(crate) const fn new(limit: usize) -> Self {
        Gate {
            inside: Mutex::new(0),
            freed: Condvar::new(),
            limit,
        }
    }

    pub(crate) fn enter(&self) -> Place<'_> {
        let mut inside = self.inside.lock().unwrap_or_else(PoisonError::into_inner);
        while *inside >= self.limit {
            inside = self
                .freed
                .wait(inside)
                .unwrap_or_else(PoisonError::into_inner);
        }
        *inside += 1;
        Place(self)
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        *self.0.inside.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        self.0.freed.notify_one();
    }
}

pub(crate) static DECODING: Gate = Gate::new(AT_ONCE);

/// The sizes a thumbnail is made at, as the longest side in pixels: the smallest that holds what was asked for.
pub(crate) const SIZES: [u32; 3] = [64, 128, 256];

/// The pictures that are decoded here; others (a vector drawing, a format the window alone knows) are shown as they are.
pub(crate) fn scalable(path: &str) -> bool {
    let name = path
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    ["png", "jpg", "jpeg", "gif", "webp"]
        .iter()
        .any(|extension| name.ends_with(&format!(".{extension}")))
}

pub(crate) fn side(asked: u32) -> u32 {
    SIZES
        .iter()
        .copied()
        .find(|size| *size >= asked)
        .unwrap_or(SIZES[SIZES.len() - 1])
}

/// Whether these bytes are a PNG that decodes: what a cached thumbnail must be before it is sent.
pub(crate) fn is_png(bytes: &[u8]) -> bool {
    image::load_from_memory_with_format(bytes, ImageFormat::Png).is_ok()
}

/// The picture scaled to fit in a square of `size` pixels, as a PNG; none when it cannot be read.
pub(crate) fn scaled(bytes: &[u8], size: u32) -> Option<Vec<u8>> {
    let picture = upright(bytes)?;
    let small = if picture.width().max(picture.height()) > size {
        picture.thumbnail(size, size)
    } else {
        picture
    };
    let mut out = Cursor::new(Vec::new());
    small.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[cfg(test)]
mod tests {
    use crate::writing::thumbnail::Gate;

    use crate::writing::thumbnail::{scalable, side};
    use std::sync::PoisonError;

    #[test]
    fn no_more_than_the_limit_are_inside_at_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let gate = Gate::new(2);
        let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let _place = gate.enter();
                    let inside = now.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(inside, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    now.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        assert_eq!(most.load(Ordering::SeqCst), 2);
        assert_eq!(
            *gate.inside.lock().unwrap_or_else(PoisonError::into_inner),
            0
        );
    }

    #[test]
    fn sizes_round_up_and_stop_at_the_largest() {
        assert_eq!(
            [side(1), side(64), side(65), side(200), side(999)],
            [64, 64, 128, 256, 256]
        );
    }

    #[test]
    fn only_pictures_the_engine_can_decode_are_scaled() {
        assert!(scalable("a.assets/P.JPG") && scalable("x/y.webp"));
        assert!(!scalable("a.svg") && !scalable("a.avif") && !scalable("a.m4a"));
    }
}
