//! Owns the restricted Claude run and holds every proposal until the integrity audit passes.

mod message;
mod scope;

pub(crate) use scope::Kept;
pub(crate) use scope::ProseProposal;
pub(crate) use scope::Scope;
pub(crate) use scope::TurnRecord;

use std::io;
use std::sync::Arc;
use std::time::Duration;

use message::{briefed, message};
use scope::{Live, complete};
use tokio_util::sync::CancellationToken;

use crate::base::assistants::Model;
use crate::base::locks::lock;
use crate::kit::payload::RootType;
use crate::store::ReviewIntegrity;
use crate::team::assistants::{self, Assistant, Follows, Ran, Reply, Task, Turn as Asked};
use crate::team::chat::{
    ChatBranch, ChatScreen, ChatStage, ChatUpdate, ChatWriting, Conversation, citations,
};
use crate::team::drafts::DraftProposal;
use crate::team::event::{TeamEvent, Tell};
use crate::team::memory;
use crate::team::payload::ReviewStage;
use crate::team::runs::{self, MonitoredRun};
use crate::team::tools::Vivarium;

/// What a turn needs besides the conversation: the integrity audit, the work's root types and the
/// panel the author has open.
pub(crate) struct Turn {
    pub(crate) audit: Arc<ReviewIntegrity>,
    pub(crate) root_types: Arc<[RootType]>,
    pub(crate) panel: Option<String>,
    pub(crate) screen: Option<ChatScreen>,
}

pub(crate) fn start(
    server: Vivarium,
    assistant: Assistant,
    tell: Tell,
    mut conversation: Conversation,
    context: Turn,
    keep: impl FnOnce(&mut Conversation, Kept) + Send + 'static,
) -> io::Result<MonitoredRun> {
    let ran = assistant.ran();
    let turn = conversation
        .turns
        .last()
        .ok_or_else(|| io::Error::other("no chat turn"))?;
    let Turn {
        audit,
        root_types,
        panel,
        screen,
    } = context;
    let scope = Arc::new(Scope::new(turn, root_types, (&conversation.id, &ran)));
    let work_id = server.work.clone();
    runs::spawn(
        "vivarium-chat",
        scope.stop.clone(),
        move |running, runtime| {
            publish(&tell, &work_id, conversation.clone());
            // Worked out here and not before the run starts, so a long work never holds the author up.
            let screen = (panel.as_deref(), screen.as_ref());
            let sent = message(&server, &scope, &mut conversation, screen);
            let ask = Ask {
                audit: &audit,
                turn: Asked {
                    prompt: sent.prompt,
                    system: Some(sent.stable).filter(|text| !text.is_empty()),
                    tuning: Vec::new(),
                },
                follows: sent.follows,
                task: Task::Chat,
            };
            let cited = server.clone();
            let stage = runtime.block_on(run(server, &assistant, &scope, &ask, || {
                writing(&tell, &work_id, &conversation, &lock(&scope.live));
            }));
            named(&ran, &scope);
            let kept = complete(&scope, &mut conversation, (stage, ran));
            look_up(&cited, &mut conversation, &kept);
            keep(&mut conversation, kept);
            running.store(false, std::sync::atomic::Ordering::Release);
            publish(&tell, &work_id, conversation);
        },
    )
}

/// Looks up what a reply that ended well quotes, before it is kept.
fn look_up(server: &Vivarium, conversation: &mut Conversation, kept: &Kept) {
    let Some(turn) = conversation
        .turns
        .last_mut()
        .filter(|turn| turn.stage == ChatStage::Done)
    else {
        return;
    };
    // What she quoted is looked for in the part she asked about, wherever it has gone.
    turn.follow(&super::moves(server.directory()));
    let cards: Vec<&str> = kept
        .prose
        .iter()
        .map(|card| card.replacement.as_str())
        .collect();
    citations::settle(server.directory(), &server.kit, conversation, &cards);
}

/// What one run asks of the assistant: the audit that watches it, the message and the system prompt.
struct Ask<'a> {
    audit: &'a Arc<ReviewIntegrity>,
    /// What it is told, with no model flags yet: who answers decides them.
    turn: Asked,
    /// Where it stands in its conversation, for a chat; a draft has no conversation.
    follows: Option<Follows>,
    /// Whose model and effort the run asks for: the chat's, or the draft's.
    task: Task,
}

/// What a draft is asked, before and after the material of the work.
pub(crate) struct DraftAsk {
    pub(crate) opening: String,
    pub(crate) rules: String,
}

pub(crate) fn start_draft(
    server: Vivarium,
    assistant: Assistant,
    branch: ChatBranch,
    audit: Arc<ReviewIntegrity>,
    asked: DraftAsk,
    keep: impl FnOnce(ChatStage, Option<DraftProposal>) -> Box<dyn FnOnce()> + Send + 'static,
) -> io::Result<MonitoredRun> {
    let scope = Arc::new(Scope::bare(Some(branch), Arc::from([]), true));
    runs::spawn(
        "vivarium-draft",
        scope.stop.clone(),
        move |running, runtime| {
            // A draft gets the fixed layer the chat gets, worked out before the run starts.
            let layer = memory::fixed_layer(server.directory());
            let material = briefed(&server, &scope).unwrap_or_default().whole();
            let prompt = format!("{}\n\n{material}\n\n{}", asked.opening, asked.rules);
            let ask = Ask {
                audit: &audit,
                turn: Asked {
                    prompt,
                    system: layer,
                    tuning: Vec::new(),
                },
                follows: None,
                task: Task::Draft,
            };
            let mut stage = runtime.block_on(run(server, &assistant, &scope, &ask, || {}));
            named(&assistant.ran(), &scope);
            let proposal = if stage == ChatStage::Done {
                lock(&scope.live).draft.take()
            } else {
                None
            };
            if stage == ChatStage::Done && proposal.is_none() {
                stage = ChatStage::Error;
            }
            let publish = keep(stage, proposal);
            running.store(false, std::sync::atomic::Ordering::Release);
            publish();
        },
    )
}

/// Writes down the model that answered. Only Claude Code names it: what a turn of Codex shows is just its
/// own name.
fn named(ran: &Ran, scope: &Scope) {
    if ran.tool() == Model::Claude {
        ran.reported(lock(&scope.live).model.as_deref());
    }
}

fn publish(tell: &Tell, work_id: &str, conversation: Conversation) {
    tell(TeamEvent::ChatUpdated(Box::new(ChatUpdate {
        work_id: work_id.to_owned(),
        conversation,
    })));
}

fn writing(tell: &Tell, work_id: &str, conversation: &Conversation, live: &Live) {
    let Some(mut turn) = conversation.turns.last().cloned() else {
        return;
    };
    live.show(&mut turn);
    tell(TeamEvent::ChatWriting(Box::new(ChatWriting {
        work_id: work_id.to_owned(),
        conversation_id: conversation.id.clone(),
        turn,
    })));
}

async fn run(
    server: Vivarium,
    assistant: &Assistant,
    scope: &Arc<Scope>,
    ask: &Ask<'_>,
    report: impl Fn(),
) -> ChatStage {
    let audit = ask.audit;
    if let Err(stage) = runs::first_look(audit, &scope.stop) {
        return interrupted(stage);
    }
    let lost = CancellationToken::new();
    let reply = replied(&server, assistant, scope, ask, &lost);
    let told = async {
        tokio::select! {
            biased;
            stage = reply => stage,
            () = progress(scope, &report) => ChatStage::Error,
        }
    };
    let stage = match runs::held(audit, &lost, &scope.stop, told).await {
        Ok(ChatStage::Done) => ChatStage::Done,
        // Whatever it was doing when she stopped it, such as asking which program is there, it was stopped.
        Ok(_) if scope.stop.is_cancelled() => ChatStage::Stopped,
        Ok(stage) => stage,
        Err(stage) => interrupted(stage),
    };
    scope.stop.cancel();
    if !runs::unchanged(audit) {
        return ChatStage::IntegrityError;
    }
    stage
}

/// The reply of whoever does the task. The composer and the draft say who it is: she needs no notice.
async fn replied(
    server: &Vivarium,
    assistant: &Assistant,
    scope: &Arc<Scope>,
    ask: &Ask<'_>,
    lost: &CancellationToken,
) -> ChatStage {
    let settled = assistant.settle(&scope.stop, false).await;
    let tool = match settled {
        Ok((Model::Claude, _)) => "claude",
        _ => "codex",
    };
    let reply = async {
        match settled {
            Ok((tool, _)) => answer(server, (assistant, tool), scope, ask, lost).await,
            Err(ReviewStage::Cancelled) => ChatStage::Stopped,
            Err(ReviewStage::Error) => ChatStage::Error,
            Err(_) => ChatStage::Disconnected,
        }
    };
    let stage = assistants::timed(tool, "chat", reply).await;
    if matches!(stage, ChatStage::Disconnected | ChatStage::Error) {
        assistant.programs().forget_connected();
    }
    stage
}

async fn answer(
    server: &Vivarium,
    (assistant, tool): (&Assistant, Model),
    scope: &Arc<Scope>,
    ask: &Ask<'_>,
    lost: &CancellationToken,
) -> ChatStage {
    let turn = Asked {
        tuning: assistant.tuning_for(ask.task, tool),
        ..ask.turn.clone()
    };
    let reply = Reply {
        server,
        scope,
        follows: ask.follows.as_ref(),
        lost,
    };
    assistant
        .programs()
        .chat_reply(tool, &turn, reply, |output| scope.output(output))
        .await
}

async fn progress(scope: &Scope, report: &impl Fn()) {
    let mut last = 0;
    loop {
        tokio::time::sleep(Duration::from_millis(75)).await;
        let sequence = lock(&scope.live).sequence;
        if sequence != last {
            last = sequence;
            report();
        }
    }
}

/// How a reply ends whose run was cut short.
fn interrupted(stage: ReviewStage) -> ChatStage {
    match stage {
        ReviewStage::Cancelled => ChatStage::Stopped,
        ReviewStage::IntegrityError => ChatStage::IntegrityError,
        _ => ChatStage::Error,
    }
}
