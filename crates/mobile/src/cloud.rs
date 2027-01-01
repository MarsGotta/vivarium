//! «Copia en la nube» on the phone: the engine functions the desktop's commands call, each answering with the desktop's own
//! payloads as JSON (`ui/src/engine/bindings.ts`). Whatever may talk to the copy or ask for a key runs off the thread the screens
//! live on, so that the keys can be asked of them from there.
//!
//! The screens learn of what happens by asking: `cloud_status` and `github_sign_in` while something goes on, and `arrivals` for
//! files that came. The app calls `start_cloud` when it opens a space and `catch_up_cloud` when it comes back to the front.

use std::path::Path;
use std::sync::{Arc, PoisonError};

use serde::Serialize;
use serde_json::json;
use vivarium_engine::{
    CloudAnswer, CloudConnect, CloudEvent, CloudKeys, Engine, EngineError, EngineEvent,
    GithubCreate, GithubPage, Services,
};

use super::ai::decoded;
use super::link::runtime;
use super::{MobileError, Space, json};

/// Where the app keeps the keys of the copy: the iOS Keychain, readable only on this device and after its first unlock.
#[uniffi::export(with_foreign)]
pub trait PhoneKeys: Send + Sync {
    /// The key kept for `user` at `address`.
    fn key(&self, address: String, user: String) -> Option<String>;
    /// Keeps it, in place of the one there was, and says whether the Keychain took it.
    fn keep(&self, address: String, user: String, key: String) -> bool;
    /// Lets go of it, before it returns: a new one may be kept right after.
    fn forget(&self, address: String, user: String);
}

struct Keys(Arc<dyn PhoneKeys>);

impl CloudKeys for Keys {
    fn key(&self, address: &str, user: &str) -> Option<String> {
        let kept = self.0.key(address.to_owned(), user.to_owned());
        // A Keychain that lets go by keeping nothing answers with nothing.
        kept.filter(|key| !key.is_empty())
    }

    fn keep(&self, address: &str, user: &str, key: &str) -> std::io::Result<()> {
        let kept = self
            .0
            .keep(address.to_owned(), user.to_owned(), key.to_owned());
        kept.then_some(())
            .ok_or_else(|| std::io::Error::other("the Keychain did not take it"))
    }

    fn forget(&self, address: &str, user: &str) {
        self.0.forget(address.to_owned(), user.to_owned());
    }
}

fn failed(error: impl std::fmt::Display) -> MobileError {
    MobileError::Failed {
        detail: error.to_string(),
    }
}

impl Space {
    /// Asks the engine away from the screens' thread.
    pub(super) async fn away<T: Send + 'static>(
        &self,
        ask: impl FnOnce(Engine) -> Result<T, EngineError> + Send + 'static,
    ) -> Result<T, MobileError> {
        let engine = self.engine.clone();
        let task = runtime()
            .map_err(failed)?
            .spawn_blocking(move || ask(engine));
        Ok(task.await.map_err(failed)??)
    }

    async fn told<T: Serialize + Send + 'static>(
        &self,
        ask: impl FnOnce(Engine) -> Result<T, EngineError> + Send + 'static,
    ) -> Result<String, MobileError> {
        json(&self.away(ask).await?)
    }
}

#[uniffi::export]
impl Space {
    /// Hands over the Keychain and the folder for what is this device's own, and starts the turns with the copy. A download
    /// that was cut goes on by itself from here.
    ///
    /// # Errors
    /// When the turns cannot start.
    pub fn start_cloud(
        &self,
        device_folder: String,
        keys: Arc<dyn PhoneKeys>,
    ) -> Result<(), MobileError> {
        self.engine.keep_cloud_notes_in(Path::new(&device_folder));
        self.engine.hand_services(Services {
            keys: Some(Arc::new(Keys(keys))),
            ..Services::default()
        });
        self.engine.start_cloud().map_err(failed)
    }

    /// The copy as the screens draw it (`CloudStatus`).
    pub async fn cloud_status(&self) -> Result<String, MobileError> {
        self.told(|engine| Ok(engine.cloud_status())).await
    }

    /// What another device's changes brought since it was last asked, as `{"device", "paths"}`, or null. Asked at every look at
    /// the copy, so that nothing the engine tells piles up.
    pub fn cloud_arrived(&self) -> Result<Option<String>, MobileError> {
        let inbox = self.inbox.lock().unwrap_or_else(PoisonError::into_inner);
        let mut came: Option<(String, Vec<String>)> = None;
        while let Ok(event) = inbox.try_recv() {
            if let EngineEvent::Cloud(CloudEvent::Arrived { device, paths }) = event {
                let (from, all) = came.get_or_insert_with(Default::default);
                *from = device;
                all.extend(paths);
            }
        }
        came.map(|(device, paths)| json(&json!({ "device": device, "paths": paths })))
            .transpose()
    }

    /// «Poner al día», and the app coming back to the front. It goes on in the background.
    pub fn catch_up_cloud(&self) {
        self.engine.cloud_come_back();
    }

    /// «Conectar»: takes a `CloudConnect` and answers a `CloudOutcome`.
    pub async fn connect_cloud(&self, request_json: String) -> Result<String, MobileError> {
        let request: CloudConnect = decoded(&request_json)?;
        self.told(move |engine| engine.connect_cloud(&request))
            .await
    }

    /// Looks for a copy at an address (`CloudConnect`), and answers a `CloudOutcome`.
    pub async fn find_cloud_copy(&self, request_json: String) -> Result<String, MobileError> {
        let request: CloudConnect = decoded(&request_json)?;
        self.told(move |engine| Ok(engine.find_cloud_copy(&request)))
            .await
    }

    /// «Traer mi espacio», into the space that is open, which has to hold nothing of hers. It opens before it ends, says how far
    /// it has got in `cloud_status`, and asked again after a cut it goes on.
    pub async fn bring_cloud_space(&self, request_json: String) -> Result<String, MobileError> {
        let mut request: CloudConnect = decoded(&request_json)?;
        request.folder = Some(self.folder.clone());
        self.told(move |engine| Ok(engine.bring_cloud_space(&request)))
            .await
    }

    /// «Parar»: the download ends between one piece and the next, and goes on when she asks again.
    pub fn stop_bringing(&self) {
        self.engine.stop_bringing();
    }

    /// Her own press on «Reintentar»: a download she stopped may go on again.
    pub fn resume_cloud_download(&self) {
        self.engine.resume_bringing();
    }

    /// «Desconectar». What is on the phone and in the copy stays.
    pub async fn disconnect_cloud(&self) -> Result<String, MobileError> {
        self.told(|engine| engine.disconnect_cloud()).await
    }

    /// Her answer (`CloudAnswer`) to one of the questions of the copy; answers the new `CloudStatus`.
    pub async fn answer_cloud_question(
        &self,
        id: String,
        answer_json: String,
    ) -> Result<String, MobileError> {
        let answer: CloudAnswer = decoded(&answer_json)?;
        self.told(move |engine| engine.answer_cloud_question(&id, answer))
            .await
    }

    /// «Deshacer» on the notice of her answer; answers the new `CloudStatus`.
    pub async fn undo_cloud_answer(&self, id: String) -> Result<String, MobileError> {
        self.told(move |engine| engine.undo_cloud_answer(&id)).await
    }

    /// The list of changes (`CloudDay[]`).
    pub async fn cloud_changes(&self) -> Result<String, MobileError> {
        self.told(|engine| engine.cloud_changes()).await
    }

    /// One of them, for one file (`CloudChangeDetail`).
    pub async fn cloud_change(&self, id: String, path: String) -> Result<String, MobileError> {
        self.told(move |engine| engine.cloud_change(&id, &path))
            .await
    }

    /// The trees that were deleted and can come back (`CloudDeletedTree[]`).
    pub async fn cloud_deleted_trees(&self) -> Result<String, MobileError> {
        self.told(|engine| engine.cloud_deleted_trees()).await
    }

    /// Brings one of them back.
    pub async fn recover_tree(&self, folder: String) -> Result<(), MobileError> {
        self.away(move |engine| engine.recover_tree(&folder)).await
    }

    /// What of a tree is only on this device (`CloudFile[]`).
    pub async fn cloud_would_lose(&self, work_id: String) -> Result<String, MobileError> {
        self.told(move |engine| engine.cloud_would_lose(&work_id))
            .await
    }

    /// Where the sign-in of GitHub is (`GithubSignIn`).
    pub fn github_sign_in(&self) -> Result<String, MobileError> {
        json(&self.engine.github_sign_in())
    }

    /// Asks GitHub for a code (`GithubSignIn`); the wait for her goes on in the background.
    pub async fn start_github_sign_in(&self) -> Result<String, MobileError> {
        self.told(|engine| Ok(engine.start_github_sign_in())).await
    }

    /// Stops waiting.
    pub fn cancel_github_sign_in(&self) -> Result<String, MobileError> {
        json(&self.engine.cancel_github_sign_in())
    }

    /// The address of a page of GitHub (`GithubPage`, as `"code"` or `"access"`) for the app to open.
    pub fn github_page(&self, page_json: String) -> Result<Option<String>, MobileError> {
        let page: GithubPage = decoded(&page_json)?;
        Ok(self.engine.github_page(page))
    }

    /// The first copy at GitHub: takes a `GithubCreate`, answers a `CloudOutcome`.
    pub async fn create_github_copy(&self, request_json: String) -> Result<String, MobileError> {
        let request: GithubCreate = decoded(&request_json)?;
        self.told(move |engine| engine.create_github_copy(&request))
            .await
    }

    /// The copies of the account that can be brought (`GithubCopies`).
    pub async fn github_copies(&self) -> Result<String, MobileError> {
        self.told(|engine| Ok(engine.github_copies())).await
    }
}
