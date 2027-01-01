//! How a kit recognizes the folder the author already has.

use serde::Deserialize;
use vivarium_core::{BibleHint, BringIn, GraphType, RetiredWords};

/// How the kit recognizes the author's existing folder, as the kit file writes it.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct BringInFile {
    where_we_are: Vec<String>,
    status_columns: Vec<String>,
    chapter_columns: Vec<String>,
    published_words: Vec<String>,
    approved_words: Vec<String>,
    scheduled_words: Vec<String>,
    part_columns: Vec<String>,
    date_columns: Vec<String>,
    point_of_view_columns: Vec<String>,
    document_sections: Vec<String>,
    proposal_words: Vec<String>,
    proposal_state: String,
    knowledge_sections: Vec<String>,
    known_columns: Vec<String>,
    unknown_columns: Vec<String>,
    decided_sections: Vec<String>,
    guide_words: Vec<String>,
    note_labels: Vec<String>,
    bible_hints: Vec<HintFile>,
    graph_types: Vec<GraphFile>,
    voice_words: Vec<String>,
    practice_guide_words: Vec<String>,
    learnings_words: Vec<String>,
    scene_kinds: Vec<String>,
    practice_now_sections: Vec<String>,
    practice_next_columns: Vec<String>,
    practice_noted: String,
    root_folders: Vec<FolderFile>,
    retired: RetiredFile,
    link_labels: Vec<LinkLabelFile>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RetiredFile {
    files: Vec<String>,
    phrase_keys: Vec<String>,
    reason_keys: Vec<String>,
    since_keys: Vec<String>,
    who_keys: Vec<String>,
    until_keys: Vec<String>,
    now_keys: Vec<String>,
    kind_keys: Vec<String>,
    kind_labels: Vec<KindFile>,
    kind_hints: Vec<KindFile>,
    default_kind: String,
    months: Vec<String>,
}

#[derive(Clone, Deserialize)]
struct LinkLabelFile {
    keys: Vec<String>,
    label: String,
}

impl From<HintFile> for BibleHint {
    fn from(hint: HintFile) -> Self {
        Self {
            words: hint.words,
            kind: hint.kind,
        }
    }
}

impl From<GraphFile> for GraphType {
    fn from(graph: GraphFile) -> Self {
        Self {
            words: graph.words,
            root: graph.root,
        }
    }
}

impl From<LinkLabelFile> for vivarium_core::LinkLabel {
    fn from(link: LinkLabelFile) -> Self {
        Self {
            keys: link.keys,
            label: link.label,
        }
    }
}

#[derive(Clone, Deserialize)]
struct KindFile {
    kind: String,
    words: Vec<String>,
}

#[derive(Clone, Deserialize)]
struct HintFile {
    words: Vec<String>,
    kind: String,
}

#[derive(Clone, Deserialize)]
struct GraphFile {
    words: Vec<String>,
    root: Option<String>,
}

#[derive(Clone, Deserialize)]
struct FolderFile {
    #[serde(rename = "type")]
    kind: String,
    folder: String,
}

fn kind_words(file: KindFile) -> vivarium_core::KindWords {
    vivarium_core::KindWords {
        kind: file.kind,
        words: file.words,
    }
}

impl From<RetiredFile> for RetiredWords {
    fn from(file: RetiredFile) -> Self {
        RetiredWords {
            files: file.files,
            phrase_keys: file.phrase_keys,
            reason_keys: file.reason_keys,
            since_keys: file.since_keys,
            who_keys: file.who_keys,
            until_keys: file.until_keys,
            now_keys: file.now_keys,
            kind_keys: file.kind_keys,
            kind_labels: file.kind_labels.into_iter().map(kind_words).collect(),
            kind_hints: file.kind_hints.into_iter().map(kind_words).collect(),
            default_kind: file.default_kind,
            months: file.months,
        }
    }
}

impl From<BringInFile> for BringIn {
    fn from(file: BringInFile) -> Self {
        BringIn {
            where_we_are: file.where_we_are,
            status_columns: file.status_columns,
            chapter_columns: file.chapter_columns,
            published_words: file.published_words,
            approved_words: file.approved_words,
            scheduled_words: file.scheduled_words,
            part_columns: file.part_columns,
            date_columns: file.date_columns,
            point_of_view_columns: file.point_of_view_columns,
            document_sections: file.document_sections,
            proposal_words: file.proposal_words,
            proposal_state: file.proposal_state,
            knowledge_sections: file.knowledge_sections,
            known_columns: file.known_columns,
            unknown_columns: file.unknown_columns,
            decided_sections: file.decided_sections,
            guide_words: file.guide_words,
            note_labels: file.note_labels,
            bible_hints: file.bible_hints.into_iter().map(Into::into).collect(),
            graph_types: file.graph_types.into_iter().map(Into::into).collect(),
            voice_words: file.voice_words,
            practice_guide_words: file.practice_guide_words,
            learnings_words: file.learnings_words,
            scene_kinds: file.scene_kinds,
            practice_now_sections: file.practice_now_sections,
            practice_next_columns: file.practice_next_columns,
            practice_noted: file.practice_noted,
            root_folders: file
                .root_folders
                .into_iter()
                .map(|folder| (folder.kind, folder.folder))
                .collect(),
            retired: file.retired.into(),
            link_labels: file.link_labels.into_iter().map(Into::into).collect(),
            ..BringIn::default()
        }
    }
}
