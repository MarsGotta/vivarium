//! The works of the space as the voice reads them: each tree once, and each part's text and each work's closes once, when
//! first asked for. They are kept until a file of a work changes. What the author types goes to the voice's own files, so a
//! pause reads those and nothing of the works.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use vivarium_core::{Kit, field, split};

use crate::base::error::EngineError;
use crate::base::reads;
use crate::engine::Engine;
use crate::store::decisions::CloseStatus;
use crate::store::{Directory, layout};
use crate::story::kept_reads::Sources;
use crate::team::closing::Record;
use crate::tree::{self, Node};
use crate::voice::payload::VoicePending;
use crate::voice::traits::{Waiting, work_folders};

/// A work as the voice reads it.
pub(crate) struct VoiceWork {
    pub(crate) folder: PathBuf,
    /// The title its `index.md` gives it, when it gives one.
    pub(crate) title: Option<String>,
    pub(crate) kit: Kit,
    pub(crate) nodes: Vec<Node>,
    texts: Vec<OnceLock<Option<String>>>,
    waiting: OnceLock<Vec<VoicePending>>,
}

impl VoiceWork {
    fn read(folder: PathBuf, kit: Kit) -> Self {
        let source = reads::read_to_string(folder.join("index.md")).unwrap_or_default();
        let nodes = tree::scan(&folder, &kit);
        Self {
            title: field(split(&source).front, "title"),
            texts: nodes.iter().map(|_| OnceLock::new()).collect(),
            waiting: OnceLock::new(),
            folder,
            kit,
            nodes,
        }
    }

    /// The file of the branch at `index`, as it is.
    pub(crate) fn text(&self, index: usize) -> Option<&str> {
        let file = self.folder.join(&self.nodes[index].id);
        let read = || reads::read_to_string(file).ok();
        self.texts[index].get_or_init(read).as_deref()
    }

    /// The voice proposals the closes of this work left undecided, newest part first.
    pub(crate) fn waiting(&self) -> &[VoicePending] {
        self.waiting.get_or_init(|| self.left_undecided())
    }

    fn left_undecided(&self) -> Vec<VoicePending> {
        let mut pending = Vec::new();
        let Ok(directory) = Directory::open(&self.folder) else {
            return pending;
        };
        for node in self.nodes.iter().rev() {
            let Ok(record) = Record::read(&directory, &node.id) else {
                continue;
            };
            if !record.prepared() {
                continue;
            }
            for proposal in record.proposals().unwrap_or_default().iter().rev() {
                let Some(change) = &proposal.voice else {
                    continue;
                };
                if proposal.status == CloseStatus::Pending {
                    let waiting = Waiting {
                        work: &self.folder,
                        nodes: &self.nodes,
                        node,
                        id: &proposal.id,
                        text: &proposal.replacement,
                        quote: &proposal.quote,
                        change,
                    };
                    pending.push(waiting.view());
                }
            }
        }
        pending
    }
}

impl Engine {
    /// The works of the space, read again only when a file of one of them changed.
    pub(crate) fn voice_works(&self, root: &Path) -> Result<Arc<Vec<VoiceWork>>, EngineError> {
        let mut folders = work_folders(root);
        // The voice's own folder is no work, unless a work took its name: what she types there changes nothing here.
        if !layout::blocked(root) {
            folders.retain(|folder| *folder != root.join(layout::VOICE));
        }
        let sources = || Sources::of_works(&folders);
        self.voice_works.get(sources, || {
            let read = |folder: &PathBuf| {
                let kit = self.work_kit(folder).into_owned();
                VoiceWork::read(folder.clone(), kit)
            };
            Ok(Arc::new(folders.iter().map(read).collect()))
        })
    }
}
