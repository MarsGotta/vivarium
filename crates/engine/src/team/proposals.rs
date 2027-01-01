//! What the assistants propose for the author to decide: the runs that make proposals, the cards of changes
//! and the marks of a document's view.

mod canon;
mod changes;
mod faults;
mod mark_run;
mod migration;
mod paragraphs;
mod presence;
mod propagate;
mod view_marks;

pub(crate) use canon::{
    Attributions, Scope as CanonScope, Writer as CanonWriter, prompt as canon_prompt,
};
pub(crate) use changes::{
    At, DELIVERY, Looker, NoteEdit, OUTLINE, Said, SceneEdit, ShownProperty, Taken, TemplateChange,
    TreeSetting, block_saying, names_of, only_written, remember, revision, said_in, spread_files,
};
pub(crate) use changes::{
    ChangeBlock, ChangeCard, ChangeItem, NewProperty, PartEdit, ProposedChange, RootEdit,
};
pub(crate) use faults::{
    Check, Seen, asks_again, decided as fault_decided, noted as fault_noted, prose as fault_prose,
    spliced, warned as fault_warned,
};
pub(crate) use mark_run::{
    Ask as MarksAsk, Outcome as MarksOutcome, Scope as MarksScope, Tally as MarksTally,
    Writer as MarksWriter, asked, call, tools,
};
#[cfg(test)]
pub(crate) use mark_run::{
    example_prompt as marks_example_prompt, prompt as marks_prompt, serving as marks_serving,
};
#[cfg(test)]
pub(crate) use migration::KnownBy;
pub(crate) use migration::{
    Group as MigrationGroup, Item as MigrationItem, Proposal as MigrationProposal,
    Scope as MigrationScope, Writer as MigrationWriter, prompt as migration_prompt,
};
pub(crate) use paragraphs::{Held, accepted, declarations, dismiss, find, held, keep, set_aside};
pub use paragraphs::{
    ParagraphChange, ParagraphProposal, ProposalKind, ViewDocument, ViewMarksOutcome,
    ViewMarksReading,
};
#[cfg(test)]
pub(crate) use presence::checking as presence_checking;
pub(crate) use presence::{
    Outcome as PresenceOutcome, Presence, Scope as PresenceScope, Writer as PresenceWriter,
};
pub(crate) use propagate::{Given as PropagateGiven, scope as propagate_scope};
pub(crate) use view_marks::{
    Target as MarksTarget, applied as applied_marks, capitalized, head_name,
    judged as judged_marks, judged_example, name_of as view_name, reader as marks_reader,
    rewrite_space_document, source_of as marked_source,
};
