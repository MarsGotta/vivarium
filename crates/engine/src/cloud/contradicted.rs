//! A question both devices answered, each with another result: the two answers are hers and they contradict, so it is asked
//! again, between the two. It needs no state of its own: the base holds the question, neither side does, and its file differs.

use vivarium_core::JoinSide;

use super::join::{Joining, Trees, Unread, past_states, texts};
use super::questions::{FOLDER, Question, QuestionKind};
use super::things;

/// Asks again about what was answered two ways. No clock decides: the same result closes the question, and a result one side
/// made on top of the other's is no contradiction.
pub(super) fn reopen(joining: &mut Joining<'_>, trees: &Trees) -> Result<(), Unread> {
    let answered = trees.base.iter().filter(|(path, _)| {
        path.starts_with(FOLDER)
            && !trees.ours.contains_key(*path)
            && !trees.theirs.contains_key(*path)
    });
    for (file, id) in answered {
        let read = joining.read(Some(id))?;
        let question = read.as_deref().and_then(Question::read);
        if let Some(question) = question.filter(|question| question.file() == *file) {
            joining.ask_again(trees, &question)?;
        }
    }
    Ok(())
}

impl Joining<'_> {
    fn ask_again(&mut self, trees: &Trees, answered: &Question) -> Result<(), Unread> {
        let path = answered.path.as_str();
        let results = [trees.ours.get(path), trees.theirs.get(path)];
        if results[0] == results[1] || self.asked_about(trees, path) || self.built_on(path, results)
        {
            return Ok(());
        }
        match results {
            [Some(ours), Some(theirs)] => self.between(trees, answered, [ours, theirs]),
            _ => self.kept_or_not(trees, answered, results),
        }
    }

    /// Whether a question about the file is there already: a newer one, or one this join has just made.
    fn asked_about(&self, trees: &Trees, path: &str) -> bool {
        let new = self.join.questions.iter();
        let there = self.in_folder(trees);
        new.chain(&there).any(|question| question.path == path)
    }

    /// Whether one side has had the other's result since they were one: it went on from there.
    fn built_on(&self, path: &str, [ours, theirs]: [Option<&String>; 2]) -> bool {
        let [Some(base), Some(here), Some(there)] = self.versions() else {
            return false;
        };
        let had = |from: &str, result: Option<&String>| {
            let past = past_states(self.git(), from, base, path);
            result.is_some_and(|result| past.iter().any(|(id, _)| id == result))
        };
        had(here, theirs) || had(there, ours)
    }

    /// Two texts: the passages the two answers say differently, over what the question started from.
    fn between(
        &mut self,
        trees: &Trees,
        answered: &Question,
        [ours, theirs]: [&String; 2],
    ) -> Result<(), Unread> {
        let path = answered.path.as_str();
        let (mine, other) = (self.need(Some(ours))?, self.need(Some(theirs))?);
        let started = self.read(answered.base.as_ref())?;
        let over = |base: Option<&[u8]>| texts(path, base, &mine, &other);
        let (base, joined) = match over(started.as_deref()) {
            Some(joined) if joined.whole().is_none() => (answered.base.as_ref(), Some(joined)),
            _ => (None, over(None)),
        };
        let (kind, held) = match joined {
            // The two say the same, each written its own way.
            Some(joined) if joined.whole().is_some() => return Ok(()),
            Some(joined) => (
                QuestionKind::Passages,
                joined.settled(JoinSide::Ours).into_bytes(),
            ),
            None => (QuestionKind::Whole, mine.clone()),
        };
        self.ask(path, kind, [base, Some(ours), Some(theirs)]);
        self.set_file(trees, path.to_owned(), Some(held))
    }

    /// One answer kept it and the other did not: it stays until she says.
    fn kept_or_not(
        &mut self,
        trees: &Trees,
        answered: &Question,
        [ours, theirs]: [Option<&String>; 2],
    ) -> Result<(), Unread> {
        let path = answered.path.as_str();
        let other = if ours.is_some() {
            &trees.ours
        } else {
            &trees.theirs
        };
        for (file, id) in other
            .iter()
            .filter(|(file, _)| things::goes_with(file, path))
        {
            self.keep(trees, file, id)?;
        }
        let ids = [answered.base.as_ref(), ours, theirs];
        self.ask_about_whole(path, ids);
        Ok(())
    }
}
