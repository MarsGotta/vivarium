//! Git's packet lines: four hexadecimal digits of length and what they measure.

use std::io::Read;

use super::super::super::cloud::RemoteError;

/// The end of a message.
pub(super) const FLUSH: &[u8] = b"0000";
/// What parts a command from its arguments.
pub(super) const DELIMITER: &[u8] = b"0001";

/// The most one packet holds, its length included.
const MOST: usize = 65_520;

pub(super) fn line(out: &mut Vec<u8>, text: &str) {
    out.extend(format!("{:04x}", text.len() + 4).into_bytes());
    out.extend(text.as_bytes());
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Packet {
    /// A flush or a delimiter.
    Mark,
    Data(Vec<u8>),
}

impl Packet {
    /// The line it says, without its end.
    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Packet::Data(bytes) => std::str::from_utf8(bytes)
                .ok()
                .map(|text| text.trim_end_matches('\n')),
            Packet::Mark => None,
        }
    }
}

fn filled(from: &mut dyn Read, into: &mut [u8]) -> Result<bool, RemoteError> {
    let mut read = 0;
    while read < into.len() {
        match from.read(&mut into[read..]) {
            Ok(0) if read == 0 => return Ok(false),
            Ok(0) | Err(_) => return Err(RemoteError::Offline),
            Ok(more) => read += more,
        }
    }
    Ok(true)
}

/// The next packet; none when there is nothing more. One that is cut short is a talk that was cut.
pub(super) fn next(from: &mut dyn Read) -> Result<Option<Packet>, RemoteError> {
    let mut head = [0_u8; 4];
    if !filled(from, &mut head)? {
        return Ok(None);
    }
    let length = std::str::from_utf8(&head)
        .ok()
        .and_then(|head| usize::from_str_radix(head, 16).ok())
        .filter(|length| *length <= MOST)
        .ok_or(RemoteError::Failed)?;
    if length < 4 {
        return Ok(Some(Packet::Mark));
    }
    let mut data = vec![0_u8; length - 4];
    if !data.is_empty() && !filled(from, &mut data)? {
        return Err(RemoteError::Offline);
    }
    Ok(Some(Packet::Data(data)))
}
