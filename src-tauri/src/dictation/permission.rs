//! macOS's permission for the microphone. The first dictation asks for it, and macOS shows the reason the
//! app declares in `Info.plist` (NSMicrophoneUsageDescription).
#![allow(unsafe_code)]

use std::sync::mpsc;

use block2::RcBlock;
use objc2::{runtime::AnyClass, runtime::Bool};
use objc2_avf_audio::{AVAudioApplication, AVAudioApplicationRecordPermission};
use vivarium_engine::DictationFailure;

/// Waits for the author's answer when macOS has not asked yet. Macs without `AVAudioApplication` leave the
/// question to the first read of the microphone, which macOS asks then.
pub(super) fn ensure() -> Result<(), DictationFailure> {
    if AnyClass::get(c"AVAudioApplication").is_none() {
        return Ok(());
    }
    // SAFETY: both calls are class and instance methods of a framework class checked to exist above,
    // with no arguments and plain return values.
    let current = unsafe { AVAudioApplication::sharedInstance().recordPermission() };
    if current == AVAudioApplicationRecordPermission::Granted {
        return Ok(());
    }
    if current == AVAudioApplicationRecordPermission::Denied {
        return Err(DictationFailure::PermissionDenied);
    }
    let (answer, reply) = mpsc::channel();
    let block = RcBlock::new(move |granted: Bool| {
        let _ = answer.send(granted.as_bool());
    });
    // SAFETY: the block is retained by the call, and it only sends on a channel.
    unsafe { AVAudioApplication::requestRecordPermissionWithCompletionHandler(&block) };
    match reply.recv() {
        Ok(true) => Ok(()),
        Ok(false) => Err(DictationFailure::PermissionDenied),
        Err(_) => Err(DictationFailure::Failed),
    }
}
