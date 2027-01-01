//! What the engine tells the windows: every event with its name and what it carries, by the domain that says it.

use std::sync::mpsc;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use vivarium_engine::{
    BringInEvent, CloudEvent, EngineEvent, LanguageEvent, Level, LibraryEvent, Line, RootsEvent,
    StoryEvent, TeamEvent, WritingEvent,
};

use crate::zoom;

/// Takes the events to the windows, on a thread of its own, for as long as there is an engine.
pub(crate) fn forward(handle: AppHandle, inbox: mpsc::Receiver<EngineEvent>) {
    std::thread::spawn(move || {
        for event in inbox {
            match event {
                EngineEvent::Writing(event) => writing(&handle, event),
                EngineEvent::Team(event) => team(&handle, event),
                EngineEvent::Story(event) => story(&handle, event),
                EngineEvent::Roots(event) => roots(&handle, event),
                EngineEvent::Cloud(event) => cloud(&handle, event),
                EngineEvent::Library(event) => library(&handle, event),
                EngineEvent::Language(event) => language(&handle, event),
                EngineEvent::BringIn(BringInEvent::Migration(folder)) => {
                    say(&handle, "migration-changed", folder);
                }
            }
        }
    });
}

/// A window that is not told shows something old until it reads again: it loses nothing, and the record says why.
fn say(handle: &AppHandle, name: &str, what: impl Serialize + Clone) {
    if handle.emit(name, what).is_err() {
        let line = Line::new("app", "window-not-told").id("event", name);
        vivarium_engine::note(Level::Warn, line);
    }
}

fn writing(handle: &AppHandle, event: WritingEvent) {
    match event {
        WritingEvent::PartChangedOutside(change) => say(handle, "branch-changed-outside", change),
        WritingEvent::FilesChangedOutside(notice) => say(handle, "outside-files", notice),
        WritingEvent::TakenBack { work_id, id } => say(handle, "outside-taken-back", (work_id, id)),
        WritingEvent::VersionsChanged => say(handle, "versions-changed", ()),
    }
}

fn team(handle: &AppHandle, event: TeamEvent) {
    match event {
        TeamEvent::CommentCreated(created) => say(handle, "comment-created", created),
        TeamEvent::ReviewProgress(progress) => say(handle, "review-progress", progress),
        TeamEvent::ChatUpdated(update) => say(handle, "chat-updated", update),
        TeamEvent::ChatWriting(reply) => say(handle, "chat-writing", reply),
        TeamEvent::DraftUpdated(update) => say(handle, "draft-updated", update),
        TeamEvent::AgentHeard => say(handle, "agent-heard", ()),
        TeamEvent::ClaudeStandsIn => say(handle, "claude-stands-in", ()),
        TeamEvent::TrayChanged(work) => say(handle, "tray-changed", work),
        TeamEvent::TrayOffered(offer) => say(handle, "tray-offered", offer),
    }
}

fn story(handle: &AppHandle, event: StoryEvent) {
    match event {
        StoryEvent::MentionRules(work) => say(handle, "mention-rules-changed", work),
        StoryEvent::Graph(work) => say(handle, "graph-changed", work),
        StoryEvent::Readings(work) => say(handle, "readings-changed", work),
    }
}

fn roots(handle: &AppHandle, event: RootsEvent) {
    match event {
        RootsEvent::Written { root, revision } => say(handle, "root-written", (root, revision)),
        RootsEvent::Revised { work, roots } => say(handle, "roots-revised", (work, roots)),
        RootsEvent::Relisted { work } => say(handle, "roots-relisted", work),
    }
}

fn cloud(handle: &AppHandle, event: CloudEvent) {
    match event {
        CloudEvent::Changed => say(handle, "cloud-changed", ()),
        CloudEvent::GithubSignIn(state) => say(handle, "github-sign-in", state),
        CloudEvent::Arrived { device, paths } => say(handle, "cloud-arrived", (device, paths)),
    }
}

fn library(handle: &AppHandle, event: LibraryEvent) {
    match event {
        LibraryEvent::Appearance(appearance) => say(handle, "appearance-changed", appearance),
        LibraryEvent::Text(text) => {
            let size = text.size;
            say(handle, "text-changed", text);
            zoom::follow(handle, size);
        }
        LibraryEvent::Space => say(handle, "space-changed", ()),
    }
}

fn language(handle: &AppHandle, event: LanguageEvent) {
    match event {
        LanguageEvent::SpellingSettings => say(handle, "spelling-settings-changed", ()),
        LanguageEvent::Speech(event) => say(handle, "speech-phase", event),
        LanguageEvent::Dictation(event) => say(handle, "dictation", event),
        LanguageEvent::DictationModel(model) => say(handle, "dictation-model", model),
        LanguageEvent::DictationSettings(settings) => say(handle, "dictation-settings", settings),
    }
}
