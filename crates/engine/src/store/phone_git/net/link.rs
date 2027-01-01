//! How the copy is reached: over https. A copy that is a folder, which only the Mac's tests use, is answered by the computer's git.

use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use ureq::Agent;
use ureq::http::Response;
use ureq::tls::TlsConfig;

use crate::base::base64;
use crate::base::tls::ring_provider;
use crate::store::remote::{Copy, RemoteError};

const CONNECT: Duration = Duration::from_secs(30);
const ANSWER: Duration = Duration::from_secs(90);
/// The longest one request may take to send or to receive.
const WHOLE: Duration = Duration::from_secs(20 * 60);

/// Which of the server's two services is asked.
#[derive(Clone, Copy)]
pub(super) enum Service {
    Upload,
    Receive,
}

impl Service {
    fn name(self) -> &'static str {
        match self {
            Service::Upload => "git-upload-pack",
            Service::Receive => "git-receive-pack",
        }
    }
}

/// The way to one copy.
pub(super) struct Link {
    address: String,
    authorization: Option<String>,
    https_only: bool,
}

fn refusal(status: u16) -> RemoteError {
    match status {
        401 | 403 => RemoteError::SignIn,
        404 | 410 => RemoteError::Gone,
        413 | 507 => RemoteError::NoRoom,
        429 | 503 | 504 => RemoteError::Offline,
        _ => RemoteError::Failed,
    }
}

impl Link {
    pub(super) fn to(copy: &Copy) -> Result<Self, RemoteError> {
        let https = copy.address.starts_with("https://");
        // On the phone there is no other kind of copy.
        if !https && cfg!(target_os = "ios") {
            return Err(RemoteError::Failed);
        }
        let authorization = copy.auth.as_ref().map(|auth| {
            let pair = format!("{}:{}", auth.user, auth.key);
            format!("Basic {}", base64::encode(pair.as_bytes()))
        });
        Ok(Link {
            address: copy.address.trim_end_matches('/').to_owned(),
            authorization,
            https_only: true,
        })
    }

    /// A link over plain http, to stand a server of the test's own in for the copy.
    #[cfg(test)]
    pub(super) fn plain(copy: &Copy) -> Result<Self, RemoteError> {
        let mut link = Link::to(&Copy {
            address: copy.address.replacen("http://", "https://", 1),
            ..copy.clone()
        })?;
        link.address = copy.address.clone();
        link.https_only = false;
        Ok(link)
    }

    fn is_web(&self) -> bool {
        self.address.starts_with("http://") || self.address.starts_with("https://")
    }

    fn agent(&self) -> Agent {
        let ring = Arc::new(ring_provider());
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(ring)
            .build();
        Agent::config_builder()
            .tls_config(tls)
            .https_only(self.https_only)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .proxy(None)
            .timeout_connect(Some(CONNECT))
            .timeout_recv_response(Some(ANSWER))
            .timeout_send_body(Some(WHOLE))
            .timeout_recv_body(Some(WHOLE))
            .user_agent("Vivarium")
            .build()
            .into()
    }

    fn answered(
        response: Result<Response<ureq::Body>, ureq::Error>,
    ) -> Result<Box<dyn Read>, RemoteError> {
        let response = response.map_err(|error| match error {
            ureq::Error::RequireHttpsOnly(_) | ureq::Error::BadUri(_) => RemoteError::Failed,
            _ => RemoteError::Offline,
        })?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(refusal(status));
        }
        Ok(Box::new(response.into_body().into_reader()))
    }

    /// What the server says it can do and holds.
    pub(super) fn advertised(&self, service: Service) -> Result<Box<dyn Read>, RemoteError> {
        if !self.is_web() {
            return self.local(service, true, &mut std::io::empty());
        }
        let url = format!("{}/info/refs?service={}", self.address, service.name());
        let mut request = self.agent().get(&url);
        if let Some(authorization) = &self.authorization {
            request = request.header("Authorization", authorization);
        }
        if matches!(service, Service::Upload) {
            request = request.header("Git-Protocol", "version=2");
        }
        Self::answered(request.call())
    }

    /// Sends a request of `length` bytes to a service and hands back its answer.
    pub(super) fn send(
        &self,
        service: Service,
        body: &mut dyn Read,
        length: u64,
    ) -> Result<Box<dyn Read>, RemoteError> {
        if !self.is_web() {
            return self.local(service, false, body);
        }
        let name = service.name();
        let url = format!("{}/{name}", self.address);
        let mut request = self
            .agent()
            .post(&url)
            .header("Content-Type", format!("application/x-{name}-request"))
            .header("Accept", format!("application/x-{name}-result"))
            .header("Content-Length", length.to_string());
        if let Some(authorization) = &self.authorization {
            request = request.header("Authorization", authorization);
        }
        if matches!(service, Service::Upload) {
            request = request.header("Git-Protocol", "version=2");
        }
        Self::answered(request.send(ureq::SendBody::from_reader(body)))
    }

    /// The same service run on a folder, as a server would run it.
    #[cfg(not(target_os = "ios"))]
    fn local(
        &self,
        service: Service,
        advertise: bool,
        body: &mut dyn Read,
    ) -> Result<Box<dyn Read>, RemoteError> {
        use std::process::{Command, Stdio};

        if !std::path::Path::new(&self.address).join("HEAD").is_file() {
            return Err(RemoteError::Gone);
        }
        let failed = |_| RemoteError::Failed;
        let mut command = Command::new("git");
        command
            .args(["-c", "uploadpack.allowFilter=true"])
            .arg(service.name().trim_start_matches("git-"))
            .arg("--stateless-rpc");
        if advertise {
            command.arg("--advertise-refs");
        }
        if matches!(service, Service::Upload) {
            command.env("GIT_PROTOCOL", "version=2");
        }
        let mut input = Vec::new();
        body.read_to_end(&mut input).map_err(failed)?;
        let mut child = command
            .arg(&self.address)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(failed)?;
        let mut stdin = child.stdin.take().ok_or(RemoteError::Failed)?;
        let done = std::thread::scope(|scope| {
            scope.spawn(move || std::io::Write::write_all(&mut stdin, &input));
            child.wait_with_output()
        })
        .map_err(failed)?;
        // A refused push still says why in what it printed.
        if done.stdout.is_empty() && !done.status.success() {
            return Err(RemoteError::Failed);
        }
        Ok(Box::new(std::io::Cursor::new(done.stdout)))
    }

    #[cfg(target_os = "ios")]
    fn local(&self, _: Service, _: bool, _: &mut dyn Read) -> Result<Box<dyn Read>, RemoteError> {
        Err(RemoteError::Failed)
    }
}
