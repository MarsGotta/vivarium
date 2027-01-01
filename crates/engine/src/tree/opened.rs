//! A work as one command reads it: its kit, its kinds of root, its tree and the texts of its branches, each read at most
//! once and only when somebody asks. Made at the start of a command and dropped at its end: nothing is kept between
//! commands, so the files stay the only truth, and what writes checks the file itself, through the store.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::BTreeMap;

use vivarium_core::Kit;

use crate::kit::files::KitFiles;
use crate::kit::payload::RootType;
use crate::kit::templates;
use crate::store::Directory;
use crate::tree::{Node, scan_keeping};

pub(crate) struct OpenedWork<'a> {
    directory: Directory,
    files: KitFiles,
    /// The kit of a work that names none.
    fallback: &'a Kit,
    kit: OnceCell<Cow<'a, Kit>>,
    root_types: OnceCell<Cow<'static, [RootType]>>,
    tree: OnceCell<(Vec<Node>, BTreeMap<String, String>)>,
}

impl<'a> OpenedWork<'a> {
    pub(crate) fn new(directory: Directory, fallback: &'a Kit) -> Self {
        Self {
            files: KitFiles::new(directory.path()),
            directory,
            fallback,
            kit: OnceCell::new(),
            root_types: OnceCell::new(),
            tree: OnceCell::new(),
        }
    }

    /// For a caller that resolved the work's kit already.
    pub(crate) fn with_kit(directory: Directory, kit: &'a Kit) -> Self {
        Self {
            kit: OnceCell::from(Cow::Borrowed(kit)),
            ..Self::new(directory, kit)
        }
    }

    pub(crate) fn directory(&self) -> &Directory {
        &self.directory
    }

    pub(crate) fn files(&self) -> &KitFiles {
        &self.files
    }

    /// The kit its `index.md` names, or the default one, as Vivarium ships it.
    pub(crate) fn named_kit(&self) -> &'a Kit {
        self.files.data().map_or(self.fallback, |data| &data.kit)
    }

    /// The kit as the work uses it.
    pub(crate) fn kit(&self) -> &Kit {
        self.kit.get_or_init(|| self.files.shape(self.named_kit()))
    }

    pub(crate) fn root_types(&self) -> &[RootType] {
        self.root_types.get_or_init(|| {
            let kinds = self
                .files
                .data()
                .map_or(&[][..], |data| data.root_types.as_slice());
            templates::root_types(self.directory.path(), kinds)
        })
    }

    /// Every branch of the tree, in tree order.
    pub(crate) fn nodes(&self) -> &[Node] {
        &self.tree().0
    }

    /// What the file of a branch of the tree held when the tree was read.
    pub(crate) fn text(&self, id: &str) -> Option<&str> {
        self.tree().1.get(id).map(String::as_str)
    }

    fn tree(&self) -> &(Vec<Node>, BTreeMap<String, String>) {
        self.tree.get_or_init(|| {
            let kit = self.kit();
            scan_keeping(&self.directory, kit, self.files.installments(kit))
        })
    }
}
