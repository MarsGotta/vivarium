//! The download of the model over HTTPS: one request per file, from the byte the file already holds.

use std::{io, time::Duration};

use vivarium_engine::{Opened, Transport};

pub(super) struct Http {
    agent: ureq::Agent,
}

impl Http {
    /// `https_only` refuses any other scheme, on a redirect as much as on the first request.
    pub(super) fn new(https_only: bool) -> Self {
        let config = ureq::Agent::config_builder()
            .https_only(https_only)
            .timeout_connect(Some(Duration::from_secs(20)))
            // A stalled connection ends the download, which the author resumes from the same byte.
            .timeout_recv_body(Some(Duration::from_secs(15)))
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Transport for Http {
    fn open(&self, url: &str, from: u32) -> io::Result<Opened> {
        let mut request = self.agent.get(url);
        if from > 0 {
            request = request.header("Range", format!("bytes={from}-"));
        }
        let response = request.call().map_err(io::Error::other)?;
        // A server that ignores the range answers 200 with the whole file: the file starts over.
        let from = if response.status().as_u16() == 206 {
            from
        } else {
            0
        };
        Ok(Opened {
            body: Box::new(response.into_body().into_reader()),
            from,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_download_refuses_plain_http() {
        let refused = Http::new(true).open("http://127.0.0.1:9/model.onnx", 0);
        let message = refused.err().map(|error| error.to_string());
        assert!(
            message.is_some_and(|text| text.to_lowercase().contains("https")),
            "a plain http address is refused for its scheme, before any connection"
        );
    }
}
