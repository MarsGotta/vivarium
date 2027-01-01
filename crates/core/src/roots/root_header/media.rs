//! The pictures, sounds and films a root carries, read from and written to its header: a picture, an
//! optional cover and an ordered gallery. Paths are relative to the root file, as links in Markdown.
//! Every write splices only the field it is about; every other byte of the header stays.

use super::RootHeader;

/// The root's picture: a path to an image, relative to the root file.
const PICTURE: &str = "x-vivarium-picture";
/// What the picture shows, in words, for whoever cannot see it.
const PICTURE_ALT: &str = "x-vivarium-picture-alt";
/// An optional wide banner above the title.
const COVER: &str = "x-vivarium-cover";
/// The gallery: an ordered list of `file` and `caption`.
const MEDIA: &str = "x-vivarium-media";

/// The source itself when it reads again and `holds` of what it says; the header borrows the source, so
/// it is dropped before the source is handed back.
fn confirmed(front: String, holds: impl FnOnce(&RootHeader<'_>) -> bool) -> Option<String> {
    let ok = RootHeader::read(&front).is_some_and(|next| holds(&next));
    ok.then_some(front)
}

fn columns() -> [String; 2] {
    ["file".to_owned(), "caption".to_owned()]
}

/// One file of a root's gallery, with the words the author gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootMediaEntry {
    /// The file, relative to the root file.
    pub file: String,
    /// The caption, empty when the author gave none.
    pub caption: String,
}

impl RootHeader<'_> {
    /// The picture's path, when the root has one.
    #[must_use]
    pub fn picture(&self) -> Option<&str> {
        self.text(PICTURE).filter(|path| !path.trim().is_empty())
    }

    /// What the picture shows, when the author said.
    #[must_use]
    pub fn picture_alt(&self) -> Option<&str> {
        self.text(PICTURE_ALT).filter(|alt| !alt.trim().is_empty())
    }

    /// The cover's path, when the root has one.
    #[must_use]
    pub fn cover(&self) -> Option<&str> {
        self.text(COVER).filter(|path| !path.trim().is_empty())
    }

    /// The gallery, in the order the author keeps it. Items without a file are skipped.
    #[must_use]
    pub fn media(&self) -> Vec<RootMediaEntry> {
        self.records(MEDIA, &columns())
            .into_iter()
            .filter_map(|cells| {
                let file = (*cells.first()?)?.trim();
                (!file.is_empty()).then(|| RootMediaEntry {
                    file: file.to_owned(),
                    caption: cells
                        .get(1)
                        .copied()
                        .flatten()
                        .unwrap_or_default()
                        .to_owned(),
                })
            })
            .collect()
    }

    /// Sets the picture, or takes it away with its words. A new picture forgets what the old one showed.
    #[must_use]
    pub fn with_picture(&self, file: Option<&str>) -> Option<String> {
        let bare = match self.picture_alt() {
            Some(_) => self.without(PICTURE_ALT)?,
            None => self.unchanged(),
        };
        let header = RootHeader::read(&bare)?;
        match file {
            Some(file) => header.with_text(PICTURE, file),
            None if header.text(PICTURE).is_some() => header.without(PICTURE),
            None => Some(header.unchanged()),
        }
    }

    /// Sets what the picture shows, or forgets it when empty.
    #[must_use]
    pub fn with_picture_alt(&self, alt: &str) -> Option<String> {
        let alt = alt.trim();
        if alt.is_empty() && self.text(PICTURE_ALT).is_some() {
            return self.without(PICTURE_ALT);
        }
        self.with_text(PICTURE_ALT, alt)
    }

    /// Sets the cover, or takes it away.
    #[must_use]
    pub fn with_cover(&self, file: Option<&str>) -> Option<String> {
        match file {
            Some(file) => self.with_text(COVER, file),
            None if self.text(COVER).is_some() => self.without(COVER),
            None => Some(self.unchanged()),
        }
    }

    /// Adds a file to the end of the gallery, in block form like the lists the author reads in Finder.
    #[must_use]
    pub fn with_media_added(&self, file: &str, caption: &str) -> Option<String> {
        let caption = caption.trim();
        let mut wanted = self.media();
        wanted.push(RootMediaEntry {
            file: file.to_owned(),
            caption: caption.to_owned(),
        });
        if self.node(MEDIA).is_some() {
            let values = [Some(file.to_owned()), Some(caption.to_owned())];
            let at = self.items(MEDIA)?.len();
            let front = self.with_block_record(MEDIA, at, &columns(), &values)?;
            return confirmed(front, |next| next.media() == wanted);
        }
        let eol = self.eol();
        // Every item says its caption, even when it is empty, so that writing one later changes a value in place.
        let text = format!(
            "{MEDIA}:{eol}  - file: {}{eol}    caption: {}",
            crate::front::frontmatter::quote(file),
            crate::front::frontmatter::quote(caption)
        );
        let yaml = self.insertion(&text)?;
        self.check(MEDIA, &yaml, |next| next.media() == wanted)
    }

    /// Takes one file out of the gallery.
    #[must_use]
    pub fn without_media(&self, row: usize) -> Option<String> {
        let wanted: Vec<_> = self
            .media()
            .into_iter()
            .enumerate()
            .filter_map(|(at, entry)| (at != row).then_some(entry))
            .collect();
        confirmed(self.without_record(MEDIA, row)?, |next| {
            next.media() == wanted
        })
    }

    /// Changes the caption of one file of the gallery, and nothing else.
    #[must_use]
    pub fn with_media_caption(&self, row: usize, caption: &str) -> Option<String> {
        let caption = caption.trim();
        let current = self.media();
        let item = current.get(row)?;
        if item.caption == caption {
            return Some(self.unchanged());
        }
        let front = self.with_record(MEDIA, row, &columns(), &[None, Some(caption.to_owned())])?;
        confirmed(front, |next| {
            next.media()
                .get(row)
                .is_some_and(|got| got.caption == caption)
        })
    }

    /// Moves one file of the gallery to another place in the list, keeping each file with its caption.
    #[must_use]
    pub fn with_media_moved(&self, from: usize, to: usize) -> Option<String> {
        let mut order = self.media();
        if from >= order.len() || to >= order.len() {
            return None;
        }
        if from == to {
            return Some(self.unchanged());
        }
        let moved = order.remove(from);
        order.insert(to, moved);
        let mut front = self.unchanged();
        for (row, entry) in order.iter().enumerate() {
            if self.media().get(row) == Some(entry) {
                continue;
            }
            let values = [Some(entry.file.clone()), Some(entry.caption.clone())];
            let next = RootHeader::read(&front)?.with_record(MEDIA, row, &columns(), &values)?;
            front = next;
        }
        confirmed(front, |next| next.media() == order)
    }

    /// The header with every field of the root's media taken out, and every other byte kept: what is left to
    /// show someone who is to get the words of a root and never its files.
    #[must_use]
    pub fn without_media_fields(&self) -> Option<String> {
        let mut front = self.unchanged();
        for key in [PICTURE_ALT, PICTURE, COVER] {
            if RootHeader::read(&front)?.node(key).is_some() {
                let next = RootHeader::read(&front)?.without(key)?;
                front = next;
            }
        }
        for row in (0..self.items(MEDIA).map_or(0, <[_]>::len)).rev() {
            let next = RootHeader::read(&front)?.without_record(MEDIA, row)?;
            front = next;
        }
        Some(front)
    }

    /// Rewrites the paths of the picture, the cover and the gallery with `rebase`, which gets each path
    /// and answers the new one, or none to leave it. Every other byte stays.
    #[must_use]
    pub fn rewrite_media_paths(&self, rebase: impl Fn(&str) -> Option<String>) -> Option<String> {
        let mut front = self.unchanged();
        for key in [PICTURE, COVER] {
            let rewritten = RootHeader::read(&front)?.rewrite_paths(key, &[], &rebase)?;
            front = rewritten;
        }
        let rewritten = RootHeader::read(&front)?.rewrite_paths(MEDIA, &["file"], &rebase)?;
        Some(rewritten)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), &'static str>;

    const BARE: &str =
        "---\ntype: Character\ntitle: 'Nora' # keep\nx-vivarium-alias: [Nora]\n---\n";

    /// The header after a change, or why it could not be made.
    fn with(
        front: &str,
        change: impl FnOnce(&RootHeader<'_>) -> Option<String>,
    ) -> Result<String, &'static str> {
        RootHeader::read(front)
            .and_then(|header| change(&header))
            .ok_or("the change")
    }

    /// What a header says, read again.
    fn said<T>(front: &str, read: impl FnOnce(&RootHeader<'_>) -> T) -> Result<T, &'static str> {
        RootHeader::read(front)
            .map(|header| read(&header))
            .ok_or("a readable header")
    }

    fn added(front: &str, file: &str, caption: &str) -> Result<String, &'static str> {
        with(front, |header| header.with_media_added(file, caption))
    }

    fn gallery(front: &str) -> Result<Vec<(String, String)>, &'static str> {
        said(front, |header| {
            header
                .media()
                .into_iter()
                .map(|entry| (entry.file, entry.caption))
                .collect()
        })
    }

    #[test]
    fn a_picture_is_set_and_taken_away_with_every_other_byte_kept() -> Test {
        let set = with(BARE, |h| h.with_picture(Some("nora.assets/a.jpg")))?;
        assert!(set.contains("title: 'Nora' # keep"));
        assert!(set.contains("x-vivarium-alias: [Nora]"));
        assert_eq!(
            said(&set, |h| h.picture().map(str::to_owned))?,
            Some("nora.assets/a.jpg".to_owned())
        );
        let alt = with(&set, |h| h.with_picture_alt("Nora en la ventana"))?;
        assert_eq!(
            said(&alt, |h| h.picture_alt().map(str::to_owned))?,
            Some("Nora en la ventana".to_owned())
        );
        let other = with(&alt, |h| h.with_picture(Some("nora.assets/b.jpg")))?;
        assert_eq!(
            said(&other, |h| h.picture().map(str::to_owned))?,
            Some("nora.assets/b.jpg".to_owned())
        );
        assert_eq!(
            said(&other, |h| h.picture_alt().map(str::to_owned))?,
            None,
            "a new picture forgets the old words"
        );
        assert_eq!(with(&other, |h| h.with_picture(None))?, BARE);
        Ok(())
    }

    #[test]
    fn a_cover_comes_and_goes_alone() -> Test {
        let set = with(BARE, |h| h.with_cover(Some("nora.assets/cover.png")))?;
        assert_eq!(
            said(&set, |h| h.cover().map(str::to_owned))?,
            Some("nora.assets/cover.png".to_owned())
        );
        assert_eq!(said(&set, |h| h.picture().map(str::to_owned))?, None);
        assert_eq!(with(&set, |h| h.with_cover(None))?, BARE);
        assert_eq!(with(BARE, |h| h.with_cover(None))?, BARE);
        Ok(())
    }

    #[test]
    fn the_gallery_grows_in_block_form_and_keeps_its_order_and_captions() -> Test {
        let one = added(BARE, "n.assets/a.png", "La casa")?;
        assert!(one.contains(
            "x-vivarium-media:\n  - file: \"n.assets/a.png\"\n    caption: \"La casa\"\n"
        ));
        let two = added(&one, "n.assets/b.m4a", "")?;
        let rows = gallery(&two)?;
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1], ("n.assets/b.m4a".to_owned(), String::new()));
        assert!(two.contains("title: 'Nora' # keep"));
        Ok(())
    }

    /// A header with three files in its gallery: a (uno), b (no words) and c (tres).
    fn three() -> Result<String, &'static str> {
        let mut front = BARE.to_owned();
        for (file, caption) in [
            ("n.assets/a.png", "uno"),
            ("n.assets/b.png", ""),
            ("n.assets/c.png", "tres"),
        ] {
            front = added(&front, file, caption)?;
        }
        Ok(front)
    }

    #[test]
    fn a_gallery_item_is_captioned_and_moved() -> Test {
        let captioned = with(&three()?, |h| h.with_media_caption(1, "dos"))?;
        assert_eq!(gallery(&captioned)?[1].1, "dos");
        let moved = with(&captioned, |h| h.with_media_moved(2, 0))?;
        let files: Vec<_> = gallery(&moved)?.into_iter().map(|(file, _)| file).collect();
        assert_eq!(
            files,
            ["n.assets/c.png", "n.assets/a.png", "n.assets/b.png"]
        );
        assert_eq!(gallery(&moved)?[0].1, "tres");
        assert!(with(&moved, |h| h.with_media_moved(0, 9)).is_err());
        Ok(())
    }

    #[test]
    fn a_gallery_item_is_removed_and_the_last_takes_the_key_with_it() -> Test {
        let less = with(&three()?, |h| h.without_media(1))?;
        assert_eq!(gallery(&less)?.len(), 2);
        assert_eq!(gallery(&less)?[1].0, "n.assets/c.png");
        let one = with(&less, |h| h.without_media(0))?;
        assert_eq!(with(&one, |h| h.without_media(0))?, BARE);
        assert!(with(&less, |h| h.without_media(9)).is_err());
        Ok(())
    }

    #[test]
    fn a_header_the_author_wrote_by_hand_keeps_its_comments_and_quotes() -> Test {
        let front = "---\r\ntype: Place\r\n# note\r\nx-vivarium-media:\r\n  - file: a/b.png # first\r\n    caption: 'Sí'\r\nnext: [1]\r\n---\r\n";
        let more = added(front, "a/c.png", "otra")?;
        assert!(more.contains("# first") && more.contains("next: [1]"));
        assert!(more.contains("\r\n"), "the line ends stay");
        assert_eq!(gallery(&more)?.len(), 2);
        let made = added("---\r\ntype: Place\r\n---\r\n", "a/c.png", "")?;
        assert!(made.contains("x-vivarium-media:\r\n  - file: \"a/c.png\"\r\n"));
        Ok(())
    }

    #[test]
    fn the_media_fields_can_be_taken_out_alone() -> Test {
        let mut front = with(BARE, |h| h.with_picture(Some("n.assets/p.png")))?;
        front = with(&front, |h| h.with_picture_alt("Nora"))?;
        front = with(&front, |h| h.with_cover(Some("n.assets/c.png")))?;
        front = added(&front, "n.assets/a.png", "uno")?;
        front = added(&front, "n.assets/b.m4a", "")?;
        assert_eq!(with(&front, |h| h.without_media_fields())?, BARE);
        assert_eq!(with(BARE, |h| h.without_media_fields())?, BARE);
        Ok(())
    }

    #[test]
    fn paths_are_rebased_in_every_field_that_has_one() -> Test {
        let front = "---\ntype: Place\nx-vivarium-picture: n.assets/p.png\nx-vivarium-cover: 'n.assets/c.png'\nx-vivarium-media:\n  - file: n.assets/a.png\n    caption: x\nnext: keep\n---\n";
        let moved = with(front, |h| {
            h.rewrite_media_paths(|path| Some(format!("../old/{path}")))
        })?;
        assert_eq!(
            said(&moved, |h| h.picture().map(str::to_owned))?,
            Some("../old/n.assets/p.png".to_owned())
        );
        assert_eq!(
            said(&moved, |h| h.cover().map(str::to_owned))?,
            Some("../old/n.assets/c.png".to_owned())
        );
        assert_eq!(gallery(&moved)?[0].0, "../old/n.assets/a.png");
        assert!(moved.contains("next: keep"));
        assert_eq!(
            with(BARE, |h| h.rewrite_media_paths(|p| Some(p.to_owned())))?,
            BARE
        );
        Ok(())
    }
}
