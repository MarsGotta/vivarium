//! What the author chooses of the library and of how the app looks, kept in the space's settings: the text, the columns, the
//! order of the library, the explanations she has seen and the blocks she inserted last.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::store::{Store, read_setting, write_setting};

/// The typeface of the text.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Font {
    #[default]
    Literata,
    Georgia,
    Sans,
}

/// How wide a line of text is.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Width {
    Narrow,
    #[default]
    Medium,
    Wide,
}

/// How the author's text looks in the editor.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct TextSettings {
    pub font: Font,
    pub width: Width,
    /// The size of a part's text in points, within `SIZES`. The rest of what is read and written grows with it.
    pub size: u8,
}

impl Default for TextSettings {
    fn default() -> Self {
        Self {
            font: Font::default(),
            width: Width::default(),
            size: 18,
        }
    }
}

/// The sizes the text can take, in points: 80 % to 200 % of the 18 it is drawn at.
const SIZES: std::ops::RangeInclusive<u8> = 14..=36;

impl TextSettings {
    fn valid(&self) -> bool {
        SIZES.contains(&self.size)
    }
}

/// Reads how the text looks, or changes it. A saved value that is not one of the choices reads as the
/// default.
pub(crate) fn text(
    root: &Path,
    store: &mut Store,
    next: Option<TextSettings>,
) -> Result<TextSettings, EngineError> {
    if let Some(next) = next {
        if !next.valid() {
            return Err(EngineError::Invalid("the text size is not a choice".into()));
        }
        write_setting(root, store, "text", Some(&next))?;
        return Ok(next);
    }
    Ok(read_setting(root, "text")?
        .filter(TextSettings::valid)
        .unwrap_or_default())
}

/// How the author likes the library ordered.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LibraryOrder {
    /// The tree opened last goes first.
    #[default]
    Recent,
    /// In groups, by what the author says each tree is at.
    State,
    /// By its name.
    Name,
}

/// Reads how the library is ordered, or changes it.
pub(crate) fn library_order(
    root: &Path,
    store: &mut Store,
    next: Option<LibraryOrder>,
) -> Result<LibraryOrder, EngineError> {
    let kept = read_setting(root, "libraryOrder")?.unwrap_or_default();
    let Some(next) = next.filter(|next| *next != kept) else {
        return Ok(kept);
    };
    write_setting(root, store, "libraryOrder", Some(&next))?;
    Ok(next)
}

/// The width of the workspace's two side columns, in points, as the author dragged them, and whether the list
/// of conversations stands beside the chat. A value the author never changed is what the design draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct LayoutSettings {
    /// The navigator, on the left.
    pub navigator: u16,
    /// The panel on the right: the chat, the comments and the versions.
    pub panel: u16,
    /// Whether the list of conversations stands beside the chat, in the whole window and in a panel wide enough, or she folded it.
    pub conversations: bool,
}

impl LayoutSettings {
    /// The widths the design draws, which the double click on a handle brings back.
    pub const DRAWN: Self = Self {
        navigator: 248,
        panel: 340,
        conversations: true,
    };
    /// The least the navigator may be dragged to. How far it widens is the text's to say, on the screen.
    pub const NAVIGATOR_LEAST: u16 = 200;
    /// The least the panel may be dragged to.
    pub const PANEL_LEAST: u16 = 280;

    fn valid(&self) -> bool {
        self.navigator >= Self::NAVIGATOR_LEAST && self.panel >= Self::PANEL_LEAST
    }
}

impl Default for LayoutSettings {
    fn default() -> Self {
        Self::DRAWN
    }
}

/// Reads the widths of the side columns, or changes them. A saved value outside the range the columns may
/// take reads as the drawn width.
pub(crate) fn layout(
    root: &Path,
    store: &mut Store,
    next: Option<LayoutSettings>,
) -> Result<LayoutSettings, EngineError> {
    if let Some(next) = next {
        if !next.valid() {
            return Err(EngineError::Invalid(
                "a column width is outside what the column may take".into(),
            ));
        }
        // The drawn widths leave nothing behind.
        let kept = Some(&next).filter(|next| **next != LayoutSettings::DRAWN);
        write_setting(root, store, "layout", kept)?;
        return Ok(next);
    }
    Ok(read_setting(root, "layout")?
        .filter(LayoutSettings::valid)
        .unwrap_or_default())
}

/// The views whose first-time explanation («Cómo se usa …») the author has already seen, kept in the space
/// settings. `seen` adds a view's name and `again` takes it back, so that its explanation shows once more.
pub(crate) fn how_tos(
    root: &Path,
    store: &mut Store,
    seen: Option<&str>,
    again: Option<&str>,
) -> Result<Vec<String>, EngineError> {
    let mut views: Vec<String> = read_setting(root, HOW_TOS)?.unwrap_or_default();
    let before = views.clone();
    if let Some(seen) = seen.filter(|seen| !views.iter().any(|view| view == seen)) {
        if seen.is_empty() || !seen.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(EngineError::Invalid("that is not a view's name".into()));
        }
        views.push(seen.to_owned());
    }
    views.retain(|view| Some(view.as_str()) != again);
    if views != before {
        write_setting(root, store, HOW_TOS, Some(&views))?;
    }
    Ok(views)
}

const HOW_TOS: &str = "seenHowTo";

/// How many of the blocks the author inserted last the menu shows first.
const RECENT_BLOCKS: usize = 2;

/// Reads the blocks the author inserted last, the newest first, or puts one more in front of them.
pub(crate) fn recent_blocks(
    root: &Path,
    store: &mut Store,
    used: Option<String>,
) -> Result<Vec<String>, EngineError> {
    let mut recent: Vec<String> = read_setting(root, "recentBlocks")?.unwrap_or_default();
    let Some(used) = used else {
        return Ok(recent);
    };
    if used.is_empty() || !used.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(EngineError::Invalid("that is not a kind of block".into()));
    }
    if recent.first() == Some(&used) {
        return Ok(recent);
    }
    recent.retain(|kind| *kind != used);
    recent.insert(0, used);
    recent.truncate(RECENT_BLOCKS);
    write_setting(root, store, "recentBlocks", Some(&recent))?;
    Ok(recent)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn space() -> Result<tempfile::TempDir, std::io::Error> {
        let space = tempfile::tempdir()?;
        std::fs::write(space.path().join("vivarium.yml"), "")?;
        Ok(space)
    }

    #[test]
    fn the_text_defaults_to_literata_medium_and_18_and_keeps_the_author_choice() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert_eq!(
            text(space.path(), &mut store, None)?,
            TextSettings::default()
        );
        let next = TextSettings {
            font: Font::Georgia,
            width: Width::Wide,
            size: 20,
        };
        assert_eq!(text(space.path(), &mut store, Some(next))?, next);
        assert_eq!(text(space.path(), &mut store, None)?, next);
        for size in [14, 23, 36] {
            let zoomed = TextSettings { size, ..next };
            assert_eq!(text(space.path(), &mut store, Some(zoomed))?, zoomed);
            assert_eq!(text(space.path(), &mut store, None)?, zoomed);
        }
        for size in [0, 13, 37] {
            let refused = TextSettings { size, ..next };
            assert!(text(space.path(), &mut store, Some(refused)).is_err());
        }
        Ok(())
    }

    #[test]
    fn the_columns_default_to_the_drawn_widths_and_keep_what_the_author_dragged() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert_eq!(
            layout(space.path(), &mut store, None)?,
            LayoutSettings::DRAWN
        );
        let next = LayoutSettings {
            navigator: 300,
            panel: 400,
            conversations: false,
        };
        assert_eq!(layout(space.path(), &mut store, Some(next))?, next);
        assert_eq!(layout(space.path(), &mut store, None)?, next);
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(saved.contains(r#""layout":{"conversations":false,"navigator":300,"panel":400}"#));
        let outside = LayoutSettings {
            navigator: 100,
            ..next
        };
        assert!(layout(space.path(), &mut store, Some(outside)).is_err());
        layout(space.path(), &mut store, Some(LayoutSettings::DRAWN))?;
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(
            !saved.contains("layout"),
            "the drawn widths leave nothing behind"
        );
        Ok(())
    }

    #[test]
    fn the_blocks_inserted_last_come_first_and_only_two_are_kept() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert!(recent_blocks(space.path(), &mut store, None)?.is_empty());
        for used in ["notice", "bars", "table", "bars"] {
            recent_blocks(space.path(), &mut store, Some(used.into()))?;
        }
        assert_eq!(
            recent_blocks(space.path(), &mut store, None)?,
            ["bars", "table"]
        );
        assert!(recent_blocks(space.path(), &mut store, Some("../x".into())).is_err());
        Ok(())
    }
}
