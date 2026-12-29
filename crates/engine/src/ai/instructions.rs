//! What the server tells a model about the run it is starting: one short text for each kind, its first
//! line saying what the run is and what to read first. Codex shows only that line up front and at most
//! 512 characters matter to it, so each text stands on its own.

use super::server::Vivarium;
use super::view_marks::Ask;

/// Said by every run: a long answer is not the whole answer until its last page.
macro_rules! pages {
    () => {
        " Long answers come in pages: read on with read_more."
    };
}

const WORK: &str = concat!(
    "Vivarium's tools for the work the author has open: read it with list_branches and read_branch.\nLeave what you notice with propose_comment. Nothing here writes the author's text.",
    pages!()
);
const REVIEW: &str = concat!(
    "Editorial review of one part: start from the part and the context the message carries; read_branch and read_task_context give what it left out.\nStart each lens with begin_lens and leave what you notice with propose_comment. Nothing writes her text.",
    pages!()
);
const CONSISTENCY: &str = concat!(
    "Continuity check of one part: start from the part and the context the message carries, then see what is known there with read_knowledge.\nLeave each contradiction with propose_comment. Nothing writes her text.",
    pages!()
);
const DISCUSSION: &str = concat!(
    "Reply to one comment of the author: read it, its paragraphs and its messages with read_thread first.\nLook before answering, and say it plainly when she is right. Answer once with reply_to_comment.",
    pages!()
);
const CHAT: &str = concat!(
    "A conversation with the author about her work: the message carries the open part and its context; look the rest up with search_work and the reads.\nOffer changes only as cards, with the tools that propose; she decides.",
    pages!()
);
const PREPARE: &str = concat!(
    "The author asked the team to prepare itself: read her notes with read_author_notes first.\nPropose what the team should keep with propose_memory; she decides.",
    pages!()
);
const DRAFT: &str = concat!(
    "Draft one short passage for the author: start from the part and the context the message carries; read_branch and read_task_context (task write) give what it left out.\nHand it over once with propose_draft. Nothing writes her text.",
    pages!()
);
const CLOSE: &str = concat!(
    "Close of one part of the work: start from the part and the context the message carries, and read each root with read_root before you propose on it.\nPropose changes with propose_change and the other tools that propose; the author decides.",
    pages!()
);
const PROPAGATION: &str = concat!(
    "Update the places that still tell a version the author replaced: read each with read_branch or read_root first.\nPropose one change per sentence with propose_change; she decides.",
    pages!()
);
const CANON: &str = concat!(
    "Say who speaks the unmarked lines of one canon document: read it with read_canon first.\nSend them with propose_attribution for the author to confirm.",
    pages!()
);
const MIGRATION: &str = concat!(
    "Bring the author's existing folder into Vivarium: see its files with list_legacy_files, then read_legacy_file.\nSubmit relationships and secrets with propose_group; she decides.",
    pages!()
);
const PRESENCE: &str = concat!(
    "Check who is present in some scenes: see them with list_scenes and read each with read_scene first.\nSubmit who is there, with a quote that shows it, with propose_presence; she decides.",
    pages!()
);
const LESSONS: &str = concat!(
    "Learn a preference of the author from what she rejected: read it with read_rejections first.\nSubmit at most one for each label with propose_preference; she decides.",
    pages!()
);
const MARKS: &str = concat!(
    "Add the view's marks to one document of the author: read it with read_paragraphs first.\nSubmit each block with propose_marks, with nothing else changed; she decides.",
    pages!()
);
const EXAMPLE: &str = concat!(
    "Write one example for a head of the author's tone: read the document with read_paragraphs first.\nSubmit one paragraph with propose_example; she decides.",
    pages!()
);

/// The text of the run `server` serves.
pub(super) fn of(server: &Vivarium) -> &'static str {
    if let Some(scope) = &server.view_marks {
        return match scope.ask {
            Ask::Marks => MARKS,
            Ask::Example { .. } => EXAMPLE,
        };
    }
    if server.lessons.is_some() {
        LESSONS
    } else if server.presence.is_some() {
        PRESENCE
    } else if server.canon.is_some() {
        CANON
    } else if server.migration.is_some() {
        MIGRATION
    } else if server.close.is_some() {
        // A propagation shares the close's scope; only the close proposes changes of voice.
        if server.offers("propose_voice") {
            CLOSE
        } else {
            PROPAGATION
        }
    } else {
        of_editorial(server)
    }
}

/// The text of a chat, a draft, a review or a discussion.
fn of_editorial(server: &Vivarium) -> &'static str {
    if let Some(chat) = server.chat() {
        return match (chat.drafting, chat.prepare) {
            (true, _) => DRAFT,
            (false, true) => PREPARE,
            (false, false) => CHAT,
        };
    }
    match &server.scope {
        Some(scope) if scope.discussion.is_some() => DISCUSSION,
        Some(scope) if scope.consistency_revision.is_some() => CONSISTENCY,
        Some(_) => REVIEW,
        None => WORK,
    }
}
