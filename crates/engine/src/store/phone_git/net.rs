//! The phone's talk with the copy: git's own protocol over https, written here because an iOS app cannot start a `git` and libgit2
//! can neither bring a space a few files at a time nor be held to our rules. It asks only the copy's own address, follows no
//! redirect, obeys no setting of the repository, and sends the key to nothing else.

mod fetch;
mod link;
mod pkt;
mod push;

use git2::Repository;

use super::super::cloud::{Copy, RemoteError};

/// The arguments of the command, its own settings left out.
struct Asked<'a> {
    flags: Vec<&'a str>,
    words: Vec<&'a str>,
}

fn asked<'a>(args: &[&'a str]) -> Option<(&'a str, Asked<'a>)> {
    let mut args = args;
    while let ["-c", _, rest @ ..] = args {
        args = rest;
    }
    let (command, args) = args.split_first()?;
    let (flags, words) = args.iter().copied().partition(|arg| arg.starts_with('-'));
    Some((*command, Asked { flags, words }))
}

/// Answers a git command that talks to the copy, as the Mac's git would.
pub(in crate::store) fn talk(
    root: &std::path::Path,
    copy: &Copy,
    args: &[&str],
    input: Option<&[u8]>,
) -> Result<Vec<u8>, RemoteError> {
    let (command, asked) = asked(args).ok_or(RemoteError::Failed)?;
    let repo: Repository = super::open(root).ok_or(RemoteError::Failed)?;
    let link = link::Link::to(copy)?;
    match command {
        "ls-remote" => fetch::heads(&link),
        "fetch" => fetch::fetch(&repo, &link, &asked, input.unwrap_or_default()),
        "push" => push::push(&repo, &link, asked.words.get(1).ok_or(RemoteError::Failed)?),
        _ => Err(RemoteError::Failed),
    }
}

#[cfg(test)]
mod tests;
