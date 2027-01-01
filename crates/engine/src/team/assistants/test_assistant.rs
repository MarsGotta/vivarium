//! Starts the fake assistant used by the desktop journeys, only in their debug build.

use std::io::Write;
use std::net::SocketAddr;
use std::process::{Command, Stdio};

use crate::team::tools;

pub(crate) fn launch(address: SocketAddr, token: &str) {
    let Some(program) = std::env::var_os("VIVARIUM_DEBUG_MCP_AGENT") else {
        return;
    };
    let Ok(mut child) = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    if let Some(mut input) = child.stdin.take() {
        let configuration = serde_json::json!({
            "url": format!("http://{address}{}", tools::PATH),
            "port": address.port(),
            "token": token,
        });
        let _ = input.write_all(configuration.to_string().as_bytes());
    }
    let _ = child.wait();
}
