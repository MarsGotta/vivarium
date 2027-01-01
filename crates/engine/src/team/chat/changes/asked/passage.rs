//! Changes to the scenes of a part and to the notebook, as a model says them.

use serde::Deserialize;

use crate::notebook::decisions::DecisionMark;
use crate::team::chat::changes::asked::{Named, needed};
use crate::team::proposals::{NoteEdit, ProposedChange, SceneEdit};
use crate::team::tools::Kind;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SceneDoing {
    Split,
    Join,
    Set,
    Who,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SceneAsked {
    action: SceneDoing,
    part: String,
    scene: Option<u32>,
    after: Option<String>,
    when: Option<String>,
    place: Option<String>,
    #[serde(rename = "type")]
    sort: Option<String>,
    root: Option<String>,
    there: Option<bool>,
}

pub(crate) fn scene(named: &Named<'_>, one: SceneAsked) -> Result<ProposedChange, String> {
    let part = named.id(&one.part, Kind::Part)?;
    let edit = match one.action {
        SceneDoing::Split => SceneEdit::Split {
            after: needed(one.after, "after")?,
        },
        SceneDoing::Join => SceneEdit::Join {
            scene: needed(one.scene, "scene")?,
        },
        _ => of_one(named, one)?,
    };
    Ok(ProposedChange::Scene {
        part,
        edit: Box::new(edit),
    })
}

fn of_one(named: &Named<'_>, one: SceneAsked) -> Result<SceneEdit, String> {
    let scene = needed(one.scene, "scene")?;
    Ok(match one.action {
        SceneDoing::Who => SceneEdit::Who {
            scene,
            root: named.root(&needed(one.root, "root")?)?,
            there: one.there,
        },
        _ => SceneEdit::Set {
            scene,
            when: one.when,
            place: one.place,
            sort: one.sort,
        },
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum NoteDoing {
    New,
    Entry,
    Decide,
    Change,
    Mark,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NoteAsked {
    action: NoteDoing,
    note: Option<String>,
    title: Option<String>,
    text: Option<String>,
    #[serde(rename = "type")]
    sort: Option<String>,
    about: Option<String>,
    mark: Option<DecisionMark>,
}

pub(crate) fn note(named: &Named<'_>, one: NoteAsked) -> Result<ProposedChange, String> {
    let note = match one.action {
        NoteDoing::Change | NoteDoing::Mark => Some(needed(one.note.clone(), "note")?),
        _ => None,
    };
    let edit = Box::new(entry(named, one)?);
    Ok(ProposedChange::Note { note, edit })
}

fn entry(named: &Named<'_>, one: NoteAsked) -> Result<NoteEdit, String> {
    Ok(match one.action {
        NoteDoing::New => NoteEdit::New {
            title: one.title.unwrap_or_default(),
            text: needed(one.text, "text")?,
        },
        NoteDoing::Entry => added(named, one)?,
        NoteDoing::Decide => NoteEdit::Decide {
            text: needed(one.text, "text")?,
        },
        NoteDoing::Change => NoteEdit::Change {
            title: one.title,
            text: one.text,
        },
        NoteDoing::Mark => NoteEdit::Mark {
            mark: needed(one.mark, "mark")?,
        },
    })
}

fn added(named: &Named<'_>, one: NoteAsked) -> Result<NoteEdit, String> {
    let about = one.about.map(|about| named.id(&about, Kind::Part));
    Ok(NoteEdit::Entry {
        sort: needed(one.sort, "type")?,
        title: needed(one.title, "title")?,
        about: about.transpose()?,
    })
}
