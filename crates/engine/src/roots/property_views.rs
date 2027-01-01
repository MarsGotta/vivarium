//! A root's properties as the screens read and change them.

pub(crate) mod change;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Connection, Data, Holds, Labelled, Planned, Property, PropertyValue};

/// One value of a property, with where it holds from.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PropertyValueView {
    /// Its words: one, or several for a list.
    pub words: Vec<String>,
    /// The branch it holds from, as the file writes it; none is since always.
    pub since: Option<String>,
    /// The id of the source it comes from.
    pub source: Option<String>,
    /// The root it is said of, in a text per root.
    pub of: Option<String>,
    /// Who it is about, in who knows.
    pub who: Option<String>,
    /// What was understood of a moment.
    #[ts(optional)]
    pub understood: Option<MomentView>,
    /// What is to come, in who knows.
    #[ts(optional)]
    pub planned: Option<PlannedView>,
    /// What that person thinks until then.
    #[ts(optional)]
    pub believes: Option<String>,
    /// How the branch of `since` stands now; only told, never read back.
    #[ts(optional)]
    #[serde(default)]
    pub branch: Option<SinceBranch>,
}

/// What Vivarium understood of the words of a moment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MomentView {
    /// `day`, `month`, `year`, `era` or `span`.
    pub kind: String,
    /// Where it starts.
    #[ts(optional)]
    pub from: Option<String>,
    /// Where it ends.
    #[ts(optional)]
    pub to: Option<String>,
    /// Whether it is only about then.
    pub approximate: bool,
}

/// What is to come in who knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedView {
    /// `knows`, `suspects` or `not-yet`.
    pub value: String,
    /// The branch; none means undecided.
    #[ts(optional)]
    pub within: Option<String>,
    /// How the branch it was in was called, after she deleted it.
    #[ts(optional)]
    #[serde(default)]
    pub was: Option<String>,
}

/// The branch a value or a label holds from, as it stands now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SinceBranch {
    /// Its id in the work, or where it was when it is gone.
    pub id: String,
    /// How a short place names it; empty when it is gone.
    pub label: String,
    /// Its place in the telling; none when it is gone.
    pub position: Option<u32>,
    /// Whether it is not published yet.
    pub draft: bool,
    /// Whether it no longer exists.
    pub gone: bool,
}

/// One property of a root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PropertyView {
    /// Its name.
    pub name: String,
    /// What it holds.
    pub holds: String,
    /// Every value it has had, in the order they are written.
    pub values: Vec<PropertyValueView>,
    /// What can be chosen, when the file itself lists it.
    pub options: Vec<String>,
}

/// A label and where it holds from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LabelView {
    /// The words.
    pub value: String,
    /// The branch it holds from.
    pub since: Option<String>,
    /// How that branch stands now.
    #[ts(optional)]
    pub branch: Option<SinceBranch>,
}

/// A connection of a root with another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionView {
    /// The other root, as the file writes it.
    pub with: String,
    /// Its labels.
    pub labels: Vec<LabelView>,
}

/// What a root says about itself, with its history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootProperties {
    /// The revision a change has to be made on.
    pub revision: String,
    /// Its properties, in order.
    pub properties: Vec<PropertyView>,
    /// Its connections.
    pub connections: Vec<ConnectionView>,
    /// The label of a relationship, with its history.
    pub label: Vec<LabelView>,
    /// The type the root says, when it says one.
    pub template: Option<String>,
    /// Whether it says none that the work knows: it reads as a blank one, and keeps everything.
    pub unknown_template: bool,
    /// The entries of the header's list of properties that do not read as one, as they stand.
    pub unread: Vec<String>,
}

/// One change to a root's properties or connections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
pub enum PropertyChange {
    /// Adds a property, one the template proposes or one she invents.
    Add { name: String, holds: String },
    /// Says a value: it replaces the one of the same branch, root and person.
    Put {
        name: String,
        value: PropertyValueView,
    },
    /// Puts another value, or the same from another branch, in the place of one.
    Replace {
        name: String,
        index: usize,
        value: PropertyValueView,
    },
    /// Takes one value of a property out.
    RemoveValue { name: String, index: usize },
    /// Gives a property another name.
    Rename { name: String, to: String },
    /// Says what a property of this root lets choose from, one option each.
    Options { name: String, options: Vec<String> },
    /// Takes a property out with all its values.
    Remove { name: String },
    /// Connects with another root, with a label from a branch on.
    Connect {
        with: String,
        label: String,
        since: Option<String>,
    },
    /// Takes a connection out.
    Disconnect { with: String },
    /// Says the label of a relationship from a branch on, keeping what it was before.
    Label {
        label: String,
        since: Option<String>,
    },
}

fn labelled(label: &Labelled) -> LabelView {
    LabelView {
        value: label.value.clone(),
        since: label.since.clone(),
        branch: None,
    }
}

pub(crate) fn property(one: &Property) -> PropertyView {
    PropertyView {
        name: one.name.clone(),
        holds: one.holds.word().to_owned(),
        values: one.values.iter().map(value).collect(),
        options: one.options.clone(),
    }
}

fn value(one: &PropertyValue) -> PropertyValueView {
    PropertyValueView {
        words: one.words(),
        since: one.since.clone(),
        source: one.source.clone(),
        of: one.of.clone(),
        who: one.who.clone(),
        understood: one
            .extra
            .iter()
            .find(|(name, _)| name == "understood")
            .map(|(_, data)| understood(data)),
        planned: one.planned.as_ref().map(|planned| PlannedView {
            value: planned.value.clone(),
            within: planned.within.clone(),
            was: planned.was.clone(),
        }),
        believes: one.believes.clone(),
        branch: None,
    }
}

fn understood(data: &Data) -> MomentView {
    let word = |name: &str| data.get(name).and_then(Data::word);
    MomentView {
        kind: word("kind").unwrap_or_default(),
        from: word("from"),
        to: word("to"),
        approximate: matches!(data.get("approximate"), Some(Data::Bool(true))),
    }
}

fn understood_data(moment: &MomentView) -> Data {
    let mut entries = vec![("kind".to_owned(), Data::text(&moment.kind))];
    for (name, value) in [("from", &moment.from), ("to", &moment.to)] {
        if let Some(value) = value {
            entries.push((name.to_owned(), Data::text(value)));
        }
    }
    if moment.approximate {
        entries.push(("approximate".to_owned(), Data::Bool(true)));
    }
    Data::Map(entries)
}

pub(crate) fn connection(one: &Connection) -> ConnectionView {
    ConnectionView {
        with: one.with.clone(),
        labels: one.labels.iter().map(labelled).collect(),
    }
}

pub(crate) fn label(labels: &[Labelled]) -> Vec<LabelView> {
    labels.iter().map(labelled).collect()
}

/// The value as the file takes it: a list only where the property holds one.
pub(crate) fn written(holds: &Holds, view: &PropertyValueView) -> PropertyValue {
    let data = match view.words.as_slice() {
        [one] if *holds != Holds::List => Data::text(one),
        words => Data::List(words.iter().map(|word| Data::text(word)).collect()),
    };
    let mut value = PropertyValue::of_data(data);
    value.since.clone_from(&view.since);
    value.source.clone_from(&view.source);
    value.of.clone_from(&view.of);
    value.who.clone_from(&view.who);
    value.believes.clone_from(&view.believes);
    value.planned = view.planned.as_ref().map(|planned| Planned {
        value: planned.value.clone(),
        within: planned.within.clone(),
        was: planned.was.clone(),
    });
    let understood = view.understood.as_ref().map(understood_data);
    value
        .extra
        .extend(understood.map(|data| ("understood".to_owned(), data)));
    value
}
