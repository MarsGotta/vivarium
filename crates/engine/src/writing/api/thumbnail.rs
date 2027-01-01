//! Small pictures of the author's pictures, for the lists, the map and the cards: a long list never loads each file at its full
//! size. A thumbnail is made once, kept under `.vivarium/cache/thumbs/` and named by the hash of the file and the size, so a changed
//! file gets a new one and the whole folder can be deleted and made again. It is never written inside the author's own folders.

use std::io::Read;
use std::path::Path;

use vivarium_core::{MAX_MEDIA_BYTES, is_showable};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::{self, Directory};
use crate::writing::media::MediaSlice;
use crate::writing::thumbnail::{DECODING, is_png, scalable, scaled, side};

impl Engine {
    /// A small picture of a picture of the open space, `size` pixels on its longest side at most (rounded up to 64, 128 or 256),
    /// made on the first ask and read from the cache after. `path` is relative to the space, as for `media_slice`.
    ///
    /// # Errors
    /// When the app was not launched on a space, the path is no picture inside it that can be scaled, or it cannot be read.
    pub fn media_thumbnail(&self, path: &str, size: u32) -> Result<MediaSlice, EngineError> {
        let not_found = || EngineError::NotFound(path.to_owned());
        if !is_showable(path) || !scalable(path) {
            return Err(not_found());
        }
        let root = self.state().root()?.to_path_buf();
        let _turn = DECODING.enter();
        let mut bytes = Vec::new();
        Directory::open(&root)?
            .open_regular(Path::new(path))
            .map_err(|_| not_found())?
            .take(MAX_MEDIA_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        let size = side(size);
        let held = Directory::open(&root)?;
        let relative = Path::new(".vivarium/cache/thumbs")
            .join(format!("{}-{size}-v2.png", store::hash(&bytes)));
        // The cache is read below the space without following a link: a link, a folder or anything else where a file should be is a
        // thumbnail that is not there, and a file whose bytes are no PNG is none either.
        let png = match held.read(&relative).ok().filter(|kept| is_png(kept)) {
            Some(kept) => kept,
            None => {
                let made = scaled(&bytes, size).ok_or_else(not_found)?;
                // Kept only where nothing is yet, and only if it can be: a thumbnail that cannot be kept is still sent.
                let _ = store::create_cache_file(&held, &relative, &made);
                made
            }
        };
        let total = png.len() as u64;
        Ok(MediaSlice {
            mime: "image/png",
            total,
            start: 0,
            bytes: png,
        })
    }
}

#[cfg(test)]
mod space_tests {
    use image::ImageFormat;
    use std::error::Error;
    use std::fs;
    use std::io::Cursor;

    use super::*;
    use crate::writing::thumbnail::{is_png, scaled};

    type Test = Result<(), Box<dyn Error>>;

    /// A PNG of this size, one flat colour.
    fn png(width: u32, height: u32, shade: u8) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut out = Cursor::new(Vec::new());
        image::RgbImage::from_pixel(width, height, image::Rgb([shade, 90, 60]))
            .write_to(&mut out, ImageFormat::Png)?;
        Ok(out.into_inner())
    }

    fn space(picture: &[u8]) -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
        let dir = tempfile::tempdir()?;
        fs::write(
            dir.path().join("vivarium.yml"),
            "vivarium: 1\nkind: author-space\n",
        )?;
        fs::create_dir_all(dir.path().join("w/a.assets"))?;
        fs::write(dir.path().join("w/a.assets/p.png"), picture)?;
        fs::write(dir.path().join("w/a.assets/d.svg"), b"<svg/>")?;
        let (events, _inbox) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-18T10:00:00Z".to_owned())?;
        engine.open_space(dir.path());
        Ok((dir, engine))
    }

    fn kept(dir: &Path) -> Vec<String> {
        fs::read_dir(dir.join(".vivarium/cache/thumbs"))
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn a_thumbnail_is_small_kept_in_the_cache_and_never_beside_her_files() -> Test {
        let (dir, engine) = space(&png(600, 400, 200)?)?;
        let before = fs::read_dir(dir.path().join("w/a.assets"))?.count();
        let first = engine.media_thumbnail("w/a.assets/p.png", 100)?;
        let small = image::load_from_memory(&first.bytes)?;
        assert_eq!((small.width(), small.height()), (128, 85));
        assert_eq!(kept(dir.path()).len(), 1);
        assert!(kept(dir.path())[0].ends_with("-128-v2.png"));
        let again = engine.media_thumbnail("w/a.assets/p.png", 128)?;
        assert_eq!(again.bytes, first.bytes);
        assert_eq!(kept(dir.path()).len(), 1, "the second ask reads the cache");
        assert_eq!(
            fs::read_dir(dir.path().join("w/a.assets"))?.count(),
            before,
            "nothing is added to her folders"
        );
        Ok(())
    }

    #[test]
    fn a_changed_file_gets_its_own_thumbnail_and_the_cache_can_be_deleted() -> Test {
        let (dir, engine) = space(&png(300, 300, 10)?)?;
        engine.media_thumbnail("w/a.assets/p.png", 64)?;
        fs::write(dir.path().join("w/a.assets/p.png"), png(300, 300, 240)?)?;
        engine.media_thumbnail("w/a.assets/p.png", 64)?;
        assert_eq!(kept(dir.path()).len(), 2);
        fs::remove_dir_all(dir.path().join(".vivarium/cache"))?;
        assert!(
            engine.media_thumbnail("w/a.assets/p.png", 64).is_ok(),
            "it is made again"
        );
        Ok(())
    }

    #[test]
    fn what_cannot_be_scaled_or_shown_has_no_thumbnail() -> Test {
        let (dir, engine) = space(&png(10, 10, 1)?)?;
        fs::create_dir_all(dir.path().join(".vivarium"))?;
        fs::write(dir.path().join(".vivarium/s.png"), png(10, 10, 2)?)?;
        for path in [
            "w/a.assets/d.svg",
            ".vivarium/s.png",
            "../x.png",
            "w/a.assets/none.png",
            "vivarium.yml",
        ] {
            assert!(engine.media_thumbnail(path, 64).is_err(), "{path}");
        }
        let small = engine.media_thumbnail("w/a.assets/p.png", 256)?;
        assert_eq!(
            image::load_from_memory(&small.bytes)?.width(),
            10,
            "a small picture is not enlarged"
        );
        Ok(())
    }

    /// A folder outside the space that must stay as empty as it was, and a file in it that must stay as it is.
    fn outside() -> Result<(tempfile::TempDir, std::path::PathBuf), Box<dyn Error>> {
        let out = tempfile::tempdir()?;
        let decoy = out.path().join("decoy.png");
        fs::write(&decoy, b"not a picture, and not to be touched")?;
        Ok((out, decoy))
    }

    fn untouched(out: &Path, decoy: &Path) -> Result<bool, Box<dyn Error>> {
        Ok(fs::read_dir(out)?.count() == 1
            && fs::read(decoy)? == b"not a picture, and not to be touched")
    }

    #[test]
    fn a_link_at_the_cache_folder_is_not_followed_in_either_direction() -> Test {
        let (dir, engine) = space(&png(300, 200, 50)?)?;
        let (out, decoy) = outside()?;
        fs::create_dir_all(dir.path().join(".vivarium"))?;
        std::os::unix::fs::symlink(out.path(), dir.path().join(".vivarium/cache"))?;
        let made = engine.media_thumbnail("w/a.assets/p.png", 64)?;
        assert!(is_png(&made.bytes), "a thumbnail is still made and sent");
        assert!(
            untouched(out.path(), &decoy)?,
            "nothing outside the space is read or written"
        );
        Ok(())
    }

    #[test]
    fn a_link_at_a_folder_on_the_way_is_not_followed() -> Test {
        let (dir, engine) = space(&png(300, 200, 50)?)?;
        let (out, decoy) = outside()?;
        std::os::unix::fs::symlink(out.path(), dir.path().join(".vivarium"))?;
        assert!(engine.media_thumbnail("w/a.assets/p.png", 64).is_ok());
        assert!(untouched(out.path(), &decoy)?);
        Ok(())
    }

    /// A link at the place of a cache file, to a real thumbnail outside the space.
    fn plant_link_to_a_thumbnail(
        dir: &Path,
        picture: &[u8],
        out: &Path,
    ) -> Result<std::path::PathBuf, Box<dyn Error>> {
        let folder = dir.join(".vivarium/cache/thumbs");
        fs::create_dir_all(&folder)?;
        let real = out.join("real.png");
        fs::write(&real, scaled(picture, 64).ok_or("scaled")?)?;
        let link = folder.join(format!("{}-64-v2.png", store::hash(picture)));
        std::os::unix::fs::symlink(&real, &link)?;
        Ok(link)
    }

    #[test]
    fn a_link_where_a_cache_file_should_be_is_no_thumbnail_and_nothing_follows_it() -> Test {
        let picture = png(300, 200, 50)?;
        let (dir, engine) = space(&picture)?;
        let (out, decoy) = outside()?;
        // Even a link to a real thumbnail is not read: it is not a regular file.
        let link = plant_link_to_a_thumbnail(dir.path(), &picture, out.path())?;
        assert!(is_png(
            &engine.media_thumbnail("w/a.assets/p.png", 64)?.bytes
        ));
        assert!(
            fs::symlink_metadata(&link)?.file_type().is_symlink(),
            "the link stays as it was"
        );
        assert_eq!(
            fs::read_dir(out.path())?.count(),
            2,
            "nothing new outside the space"
        );
        assert_eq!(fs::read(&decoy)?, b"not a picture, and not to be touched");
        Ok(())
    }

    #[test]
    fn a_cached_file_that_is_no_picture_is_not_sent() -> Test {
        let picture = png(300, 200, 50)?;
        let (dir, engine) = space(&picture)?;
        let folder = dir.path().join(".vivarium/cache/thumbs");
        fs::create_dir_all(&folder)?;
        fs::write(
            folder.join(format!("{}-64-v2.png", store::hash(&picture))),
            b"garbage",
        )?;
        let sent = engine.media_thumbnail("w/a.assets/p.png", 64)?;
        assert!(is_png(&sent.bytes), "a new thumbnail is sent instead");
        Ok(())
    }

    /// A landscape JPEG of this size with an EXIF block saying it must be turned by `orientation` to stand upright.
    fn jpeg_turned(width: u32, height: u32, orientation: u16) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut plain = Cursor::new(Vec::new());
        image::RgbImage::from_pixel(width, height, image::Rgb([200, 90, 60]))
            .write_to(&mut plain, ImageFormat::Jpeg)?;
        let mut tiff = b"II*\0\x08\0\0\0\x01\0".to_vec();
        tiff.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0]);
        tiff.extend(orientation.to_le_bytes());
        tiff.extend([0, 0, 0, 0, 0, 0]);
        let mut segment = b"Exif\0\0".to_vec();
        segment.extend(tiff);
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1];
        bytes.extend(u16::try_from(segment.len() + 2)?.to_be_bytes());
        bytes.extend(segment);
        bytes.extend(&plain.into_inner()[2..]);
        Ok(bytes)
    }

    /// engine bug review 4: a phone's portrait is stored landscape with an orientation, and its thumbnail stands upright like the file.
    #[test]
    fn a_thumbnail_of_a_sideways_photo_stands_upright() -> Test {
        let (dir, engine) = space(&png(10, 10, 1)?)?;
        fs::write(dir.path().join("w/a.assets/m.jpg"), jpeg_turned(80, 40, 6)?)?;
        let small =
            image::load_from_memory(&engine.media_thumbnail("w/a.assets/m.jpg", 64)?.bytes)?;
        assert_eq!(
            (small.width(), small.height()),
            (32, 64),
            "it is taller than wide, as the photo is when upright"
        );
        Ok(())
    }
}
