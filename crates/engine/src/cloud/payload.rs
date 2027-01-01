//! What the screens are told of the copy and what they tell it.

use serde::{Deserialize, Serialize};
use ts_rs::{Config, TS};

use crate::cloud::{
    CloudLeftWhy, FileChange, FileChangeKind, FileJoined, FileLevel, FileSummary, LeftOut,
    SummaryKind,
};
use crate::text::payload::Block;
use crate::writing::payload::OutsidePassage;

/// How far an upload or a download is, in files or in steps.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
pub struct CloudProgress {
    pub done: u32,
    pub total: u32,
    /// While a space is brought: where her voice and her practice guide are.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub voice: Option<CloudArriving>,
    /// While a space is brought: its trees, in the order they come.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<CloudArrivingTree>>", optional)]
    pub trees: Vec<CloudArrivingTree>,
    /// Of the first upload: the title of the tree whose files go now.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tree: Option<String>,
    /// Of a download that did not end: she pressed «Parar», so it was not cut and waits for her.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub stopped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloudArriving {
    Here,
    Coming,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudArrivingTree {
    /// The tree's own title, as the copy has it: words to show and nothing else. Empty when it has none that can be read.
    pub name: String,
    pub state: CloudArriving,
}

/// What another device made and this one is bringing: «Trayendo 2 cambios de tu iPhone».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudIncoming {
    pub changes: u32,
    /// The device of the newest one, when it says.
    pub device: Option<String>,
    /// When the newest one was made.
    pub at: u32,
}

/// What the copy is doing. «Dos versiones» and «un archivo no cabe» are told beside it, in [`CloudStatus`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CloudState {
    /// «Sin conectar».
    #[default]
    NotConnected,
    /// «Al día».
    UpToDate,
    /// «Poniéndose al día», the first upload and the download with how far they are, and what is coming from another device.
    CatchingUp {
        progress: Option<CloudProgress>,
        incoming: Option<CloudIncoming>,
    },
    /// «Cambios por subir»: there is no connection, or their turn has not come.
    Waiting,
    /// «No se ha podido subir»: it is tried again by itself.
    Failed,
    /// «Hay que volver a entrar».
    SignIn,
    /// «La copia ya no está».
    Gone,
    /// «Sin sitio».
    NoRoom,
    /// «La carpeta está en iCloud».
    InICloud,
    /// «Falta algo por traer»: the folder does not take something of the copy.
    NotBrought,
}

impl CloudState {
    /// Not «Al día» while something of the copy is not in the folder.
    pub(crate) fn told_of_what_waits(self, left_out: &[CloudFile]) -> Self {
        let waits = left_out
            .iter()
            .any(|file| file.why == CloudLeftWhy::Unwritten);
        match self {
            CloudState::UpToDate if waits => CloudState::NotBrought,
            other => other,
        }
    }

    /// Catching up, told what is coming with it, or of the first upload which tree goes.
    pub(crate) fn carrying(self, incoming: Option<CloudIncoming>, tree: Option<String>) -> Self {
        match self {
            CloudState::CatchingUp { progress, .. } => CloudState::CatchingUp {
                progress: progress.map(|progress| CloudProgress { tree, ..progress }),
                incoming,
            },
            other => other,
        }
    }
}

/// A file that stays on this device, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudFile {
    pub path: String,
    #[ts(type = "number")]
    pub bytes: u64,
    pub why: CloudLeftWhy,
}

impl CloudFile {
    pub(crate) fn of(file: &LeftOut) -> Self {
        CloudFile {
            path: file.path.clone(),
            bytes: file.bytes,
            why: file.why,
        }
    }
}

/// Which of the questions of the copy one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloudQuestionKind {
    /// Two versions of a passage, a property or a field.
    Passages,
    /// Two versions of a file that is no text.
    Whole,
    /// Deleted on one device and changed on another: it stays until she says.
    Deleted,
}

/// One passage as each side has it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudPassage {
    pub here: String,
    pub there: String,
}

/// Two versions of a stretch of a text, where it stands in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudPlace {
    /// The first block of the file that holds it, and the one after the last.
    pub from: u32,
    pub to: u32,
    /// Those blocks with each version in them.
    pub first: Vec<Block>,
    pub second: Vec<Block>,
    /// She has written in it since it was asked: the version the file holds says what she wrote.
    pub written: bool,
}

/// A question that waits for her.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudQuestion {
    pub id: String,
    pub path: String,
    /// The title of the file and of its tree, when it has them.
    pub title: Option<String>,
    pub tree: Option<String>,
    /// The work and the branch of it the question is about, when it is about one: the list of branches says so beside it.
    pub work_id: Option<String>,
    pub branch_id: Option<String>,
    pub kind: CloudQuestionKind,
    /// The other device, when its version says.
    pub device: Option<String>,
    /// The device of the first version, when it is neither this one nor known to be: on a third device both have a name.
    pub mine_device: Option<String>,
    /// When the first version was made, when that is known.
    pub mine_at: Option<u32>,
    pub at: u32,
    pub passages: Vec<CloudPassage>,
    /// Whether «Dejar las dos» really keeps both: not where one of them holds a single value.
    pub both: bool,
    /// Where the passages stand in the text, when all of them are in the body of a branch; none otherwise.
    pub places: Vec<CloudPlace>,
    /// Whether the file holds the second version of each passage and not the first.
    pub file_holds_second: bool,
    /// When the version of this device was made, when its history says.
    pub here_at: Option<u32>,
    /// Of a [`CloudQuestionKind::Deleted`]: whether it was deleted on this device.
    pub deleted_here: bool,
}

/// What she answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloudAnswer {
    /// «Mantener la de este Mac».
    Mine,
    /// «Seguir con la del iPhone».
    Theirs,
    /// «Dejar las dos».
    Both,
    /// «Quedármela».
    Keep,
    /// «Eliminarla también aquí».
    Remove,
}

/// One of «Tus dispositivos».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudDevice {
    pub id: String,
    pub name: String,
    pub here: bool,
    /// When it last caught up.
    pub at: u32,
}

/// The copy as the screens draw it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudStatus {
    pub state: CloudState,
    /// Of a download that has not ended and is not going on now: how far it got. Nothing is connected or taken in turns until
    /// it ends.
    pub cut: Option<CloudProgress>,
    pub address: Option<String>,
    pub user: Option<String>,
    /// Whether the copy is at GitHub, signed in as `user`.
    pub github: bool,
    pub caught_up_at: Option<u32>,
    /// «2 cambios por subir».
    pub pending: u32,
    pub left_out: Vec<CloudFile>,
    pub questions: Vec<CloudQuestion>,
    pub devices: Vec<CloudDevice>,
}

/// What a copy that is already there holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudFound {
    pub trees: u32,
    pub at: u32,
    pub device: Option<String>,
}

/// Why something was not done. Nothing was uploaded and nothing of the copy changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CloudRefusal {
    /// The space keeps no versions.
    NoVersions,
    /// «Tu carpeta está en iCloud».
    InICloud,
    /// «La dirección no vale».
    BadAddress,
    /// «No hemos podido entrar».
    SignIn,
    /// «El código ha caducado». The sign-in of GitHub says it in [`super::GithubSignIn`].
    CodeExpired,
    /// «No se dio permiso»: the same.
    NoPermission,
    /// She is in, but the App is not in her account yet: `page` is where she puts it. `taken` is the repository of hers with the
    /// copy's name that the App was not given.
    NoAccess { page: String, taken: Option<String> },
    /// «Ahí ya hay otras cosas».
    NotEmpty,
    /// «Ya hay una copia».
    AlreadyACopy { found: CloudFound },
    /// «No hay ninguna copia».
    NoCopy,
    /// The folder she chose to bring the space into holds other things.
    FolderTaken,
    /// The way to the folder is so long that not every file of a space would fit in it.
    TooDeep,
    /// The copy cannot be reached.
    Offline,
    /// «Sin sitio».
    NoRoom,
    /// «Se ha cortado la conexión»: what arrived stays, and it goes on from there.
    Cut { progress: CloudProgress },
    /// Anything else.
    Failed,
}

/// The copy after what was asked, or why it was not done.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CloudOutcome {
    Done { status: Box<CloudStatus> },
    Found { found: CloudFound },
    Refused { why: CloudRefusal },
}

/// «Conectar», «En otro sitio».
#[derive(Clone, Deserialize, TS)]
pub struct CloudConnect {
    pub address: String,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
    /// The address is a repository of GitHub and she is signed in there: no key is typed.
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub github: bool,
    /// This device's name, as the others show it.
    pub device: String,
    /// «Sí, juntarlas»: there is a copy there already and it is this work.
    #[serde(default)]
    pub join: bool,
    /// «Traer mi espacio»: where it goes.
    #[serde(default)]
    pub folder: Option<String>,
}

/// One version in «Últimos cambios».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloudChange {
    pub id: String,
    pub at: u32,
    /// The device that made it, when the version says.
    pub device: Option<String>,
    pub here: bool,
    pub files: Vec<FileChange>,
    /// Whether the copy has not taken it yet: «Por subir».
    pub waiting: bool,
    /// The tree this version deleted.
    pub removed_tree: Option<String>,
}

/// The changes of one day, newest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudDay {
    /// `YYYY-MM-DD` on this computer's clock.
    pub day: String,
    pub changes: Vec<CloudChange>,
}

/// One new paragraph of a joined text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudJoinedParagraph {
    /// None for this Mac.
    pub device: Option<String>,
    pub text: String,
}

/// What one file said before a change and after it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
pub struct CloudChangeDetail {
    pub before: Option<String>,
    pub after: Option<String>,
    /// The fields of its header that say something else, each by its name.
    pub data: Vec<OutsidePassage>,
    /// Of a text that was joined: its new paragraphs, each with the device it came from.
    pub joined: Vec<CloudJoinedParagraph>,
}

/// A tree that was deleted and can be recovered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct CloudDeletedTree {
    pub folder: String,
    pub title: Option<String>,
    pub at: u32,
}

/// The TypeScript declarations of the copy.
pub(crate) fn declarations(cfg: &Config) -> Vec<String> {
    vec![
        CloudArriving::decl(cfg),
        CloudArrivingTree::decl(cfg),
        CloudProgress::decl(cfg),
        CloudIncoming::decl(cfg),
        CloudLeftWhy::decl(cfg),
        SummaryKind::decl(cfg),
        FileSummary::decl(cfg),
        CloudState::decl(cfg),
        CloudFile::decl(cfg),
        CloudQuestionKind::decl(cfg),
        CloudPassage::decl(cfg),
        CloudPlace::decl(cfg),
        CloudQuestion::decl(cfg),
        CloudAnswer::decl(cfg),
        CloudDevice::decl(cfg),
        CloudStatus::decl(cfg),
        CloudFound::decl(cfg),
        CloudRefusal::decl(cfg),
        CloudOutcome::decl(cfg),
        CloudConnect::decl(cfg),
        FileChangeKind::decl(cfg),
        FileLevel::decl(cfg),
        FileChange::decl(cfg),
        CloudChange::decl(cfg),
        FileJoined::decl(cfg),
        CloudJoinedParagraph::decl(cfg),
        CloudDay::decl(cfg),
        CloudChangeDetail::decl(cfg),
        CloudDeletedTree::decl(cfg),
    ]
}
