//! A question about a text that was deleted while it waited: its file is gone, so nobody would be asked, and the other wording
//! would be in no file either. The deletion is then what is asked, and the file comes back with that wording until she says.

use super::free;
use super::join::{Joining, Trees, Unread};
use super::questions::{self, Holding, Question, QuestionKind};

/// The questions of the folder that are sound and would be shown if their files were there, and are not.
fn orphaned(joining: &Joining<'_>, trees: &Trees) -> Vec<Question> {
    let holds = |path: &str| joining.will_hold(trees, path);
    let shown = |holds: &dyn Fn(&str) -> bool| {
        let holding = Holding {
            tip: joining.tip(),
            holds,
        };
        questions::showable(joining.git, joining.in_folder(trees), &holding)
    };
    let there = shown(&holds);
    let sound = shown(&|_| true);
    sound
        .into_iter()
        .map(|(question, _)| question)
        .filter(|question| there.iter().all(|(shown, _)| shown.id != question.id))
        // One already asked as a deletion has its file.
        .filter(|question| question.kind != QuestionKind::Deleted)
        // One about a file this disk cannot hold has no file to bring back.
        .filter(|question| free::holds(&question.path))
        .collect()
}

/// The same matter asked as a deletion: what is left is the other wording.
fn deleted(joining: &Joining<'_>, trees: &Trees, orphan: &Question) -> Question {
    let by_the_copy = !trees.theirs.contains_key(&orphan.path);
    let (asker, asker_id) = if by_the_copy {
        (joining.device.clone(), None)
    } else {
        (
            Some(joining.asker.name.to_owned()),
            Some(joining.asker.id.to_owned()),
        )
    };
    let (base, ours, theirs) = (orphan.base.clone(), None, orphan.theirs.clone());
    let kind = QuestionKind::Deleted;
    Question {
        id: Question::id_of(&orphan.path, kind, [&base, &ours, &theirs]),
        kind,
        asker,
        asker_id,
        base,
        ours,
        theirs,
        ..orphan.clone()
    }
}

/// Brings back the file of each such question, with the question that says why. Where something no version holds is in its
/// place, the other wording goes beside it and there is nothing left to ask; one that cannot be written at all is left as it is.
pub(super) fn keep(joining: &mut Joining<'_>, trees: &Trees) -> Result<(), Unread> {
    for orphan in orphaned(joining, trees) {
        let Some(wording) = joining.read(orphan.theirs.as_ref())? else {
            continue;
        };
        if joining.may_make(trees, &orphan.path) {
            bring_back(joining, trees, &orphan, wording)?;
        } else if joining.set_beside(trees, &orphan.path, &wording).is_ok() {
            joining.set_file(trees, orphan.file(), None)?;
            joining.join.anew = true;
        }
    }
    Ok(())
}

/// The file comes back with the other wording, and the question is now whether to delete it.
fn bring_back(
    joining: &mut Joining<'_>,
    trees: &Trees,
    orphan: &Question,
    wording: Vec<u8>,
) -> Result<(), Unread> {
    let asked = deleted(joining, trees, orphan);
    if !joining.may_make(trees, &asked.file()) {
        return Ok(());
    }
    let told = serde_json::to_vec_pretty(&asked).map_err(|_| Unread)?;
    joining.apart(vec![orphan.path.clone(), orphan.file(), asked.file()]);
    joining.set_file(trees, orphan.path.clone(), Some(wording))?;
    joining.set_file(trees, orphan.file(), None)?;
    joining.set_file(trees, asked.file(), Some(told))?;
    joining.join.questions.push(asked);
    joining.join.anew = true;
    Ok(())
}
