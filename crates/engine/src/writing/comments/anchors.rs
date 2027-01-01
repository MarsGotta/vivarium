//! Where each comment is in the text: placed from its quote and context, followed through her edits and kept beside the leaves.

use std::collections::BTreeMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};
use vivarium_core::{CommentProse, CommentSpan, Document, Quote};

use crate::base::error::EngineError;
use crate::store::{Store, hash};
use crate::writing::comments::{
    AcceptedSplice, Comment, CommentPlacement, CommentRange, CommentStatus, Review,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Context {
    pub(super) prefix: String,
    pub(super) suffix: String,
    pub(super) revision: String,
    pub(super) range: Range<usize>,
    // An outside edit cannot distinguish placements that already shared this context.
    #[serde(default)]
    pub(super) unique: bool,
    // The range counts the words of headings, lists, quotes and tables, which earlier files left out:
    // a range without this was counted in the prose before them and is carried over when it is read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) rich: bool,
}

impl Context {
    /// The comment's words between those that stood around them when its place was kept.
    fn around(&self, comment: &Comment) -> Quote {
        Quote {
            quote: comment.quote.clone(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
        }
    }
}

/// A null context is a permanent detachment. Imported comments retain their original
/// quote context in the leaves; tracked placements follow the editor in this sidecar.
pub(super) type Tracking = BTreeMap<String, Option<Context>>;

#[derive(Default, Serialize, Deserialize)]
pub(super) struct TrackingFile {
    pub(super) anchors: Tracking,
    pub(super) pending: Option<PendingTracking>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct PendingTracking {
    pub(super) target: String,
    pub(super) anchors: Tracking,
}

impl TrackingFile {
    pub(super) fn at_revision(self, revision: &str) -> Tracking {
        match self.pending {
            Some(pending) if pending.target == revision => pending.anchors,
            _ => self.anchors,
        }
    }
}

impl Review {
    /// Where one comment of the part is in the text now; nowhere when it is detached or the part has none by that id.
    pub(crate) fn ranges(&self, document: &Document, id: &str) -> Vec<CommentRange> {
        self.comment(id).map_or_else(Vec::new, |comment| {
            let prose = CommentProse::new(document);
            self.ranges_in(&prose, comment, &prose_revision(document.body()))
        })
    }

    pub(super) fn ranges_in(
        &self,
        prose: &CommentProse<'_>,
        comment: &Comment,
        body: &str,
    ) -> Vec<CommentRange> {
        self.resolve(prose, comment, body)
            .map_or_else(Vec::new, |range| {
                prose
                    .spans(range)
                    .into_iter()
                    .map(CommentRange::from)
                    .collect()
            })
    }

    pub(crate) fn track_open(
        &mut self,
        store: &mut Store,
        document: &Document,
    ) -> Result<(), EngineError> {
        self.anchors = self.placements_at(document);
        self.save_tracking(store)
    }

    pub(crate) fn stage_revision(
        &mut self,
        store: &mut Store,
        document: &Document,
        target: &str,
    ) -> Result<(), EngineError> {
        let anchors = self.placements_at(document);
        self.stage_tracking(store, target, anchors)
    }

    fn placements_at(&self, document: &Document) -> Tracking {
        let prose = CommentProse::new(document);
        let body = prose_revision(document.body());
        let mut anchors = self.anchors.clone();
        anchors.extend(
            self.comments
                .iter()
                .filter(|comment| comment.status == CommentStatus::Open)
                .map(|comment| {
                    let at = self.resolve(&prose, comment, &body);
                    (comment.id.clone(), context_at(&prose, at, &body))
                }),
        );
        anchors
    }

    pub(crate) fn stage_edits(
        &mut self,
        store: &mut Store,
        document: &Document,
        target: &str,
        placements: Vec<CommentPlacement>,
    ) -> Result<(), EngineError> {
        let prose = CommentProse::new(document);
        let body = prose_revision(document.body());
        let mut anchors = self.anchors.clone();
        for place in placements {
            let Some(comment) = self
                .comments
                .iter()
                .find(|comment| comment.id == place.id && comment.status == CommentStatus::Open)
            else {
                continue;
            };
            if self.anchors.get(&place.id).is_some_and(Option::is_none) {
                continue;
            }
            let at = range_of(&prose, place.ranges).filter(|at| quote_matches(&prose, at, comment));
            anchors.insert(place.id, context_at(&prose, at, &body));
        }
        self.stage_tracking(store, target, anchors)
    }

    pub(crate) fn stage_splice(
        &mut self,
        store: &mut Store,
        before: &Document,
        splice: &AcceptedSplice,
        target: &str,
        accepted: &str,
    ) -> Result<(), EngineError> {
        let old = CommentProse::new(before);
        let next = CommentProse::new(&splice.document);
        let old_body = prose_revision(before.body());
        let next_body = prose_revision(splice.document.body());
        let mut anchors = self.anchors.clone();
        for comment in self
            .comments
            .iter()
            .filter(|comment| comment.status == CommentStatus::Open && comment.id != accepted)
        {
            let range = self
                .resolve(&old, comment, &old_body)
                .and_then(|range| {
                    move_through_splice(range, &splice.replaced, old.len(), next.len())
                })
                .filter(|at| quote_matches(&next, at, comment));
            anchors.insert(comment.id.clone(), context_at(&next, range, &next_body));
        }
        self.stage_tracking(store, target, anchors)
    }

    fn stage_tracking(
        &mut self,
        store: &mut Store,
        target: &str,
        anchors: Tracking,
    ) -> Result<(), EngineError> {
        if anchors != self.anchors {
            let pending = PendingTracking {
                target: target.to_owned(),
                anchors,
            };
            self.tracking.save(
                store,
                &TrackingFile {
                    anchors: self.anchors.clone(),
                    pending: Some(pending),
                },
            )?;
        }
        Ok(())
    }

    pub(crate) fn advance(&mut self, store: &mut Store, target: &str) -> Result<(), EngineError> {
        self.anchors = self
            .tracking
            .decode::<TrackingFile>()?
            .unwrap_or_default()
            .at_revision(target);
        self.revision = target.to_owned();
        self.save_tracking(store)
    }

    pub(super) fn save_tracking(&mut self, store: &mut Store) -> Result<(), EngineError> {
        if !self.anchors.is_empty() || self.tracking.exists() {
            self.tracking.save(
                store,
                &TrackingFile {
                    anchors: self.anchors.clone(),
                    pending: None,
                },
            )?;
        }
        Ok(())
    }

    pub(super) fn resolve(
        &self,
        prose: &CommentProse<'_>,
        comment: &Comment,
        body: &str,
    ) -> Option<Range<usize>> {
        match self
            .anchors
            .get(&comment.id)
            .or_else(|| self.initial_anchors.get(&comment.id))
        {
            Some(Some(context))
                if context.revision == body || context.revision == self.revision =>
            {
                let kept = if context.rich {
                    Some(context.range.clone())
                } else {
                    prose.from_legacy(context.range.clone())
                };
                // Another version may cut the same text into other blocks, and count its range over them.
                let anchor = context.around(comment);
                kept.filter(|range| prose.stands_at(range, &anchor))
                    .or_else(|| prose.resolve_recut(&anchor))
            }
            Some(Some(context)) if context.unique => {
                prose.resolve_tracked(&context.around(comment))
            }
            Some(_) => None,
            None => prose.resolve_whole(&comment.original_anchor()),
        }
    }
}

pub(super) fn range_of(
    prose: &CommentProse<'_>,
    ranges: Vec<CommentRange>,
) -> Option<Range<usize>> {
    let spans = ranges
        .into_iter()
        .map(CommentSpan::from)
        .collect::<Vec<_>>();
    prose.range(&spans)
}

// Anchor coordinates are relative to the prose. The prefix distinguishes these hashes from
// the full-file revisions in older anchors, which are still recognized when the branch opens.
pub(crate) fn prose_revision(body: &str) -> String {
    format!("body:{}", hash(body.as_bytes()))
}

pub(super) fn context_at(
    prose: &CommentProse<'_>,
    range: Option<Range<usize>>,
    revision: &str,
) -> Option<Context> {
    let range = range?;
    let quote = prose.quote(range.clone())?;
    let unique = prose.resolve_tracked(&quote).as_ref() == Some(&range) && !in_a_run(&quote);
    Some(Context {
        prefix: quote.prefix,
        suffix: quote.suffix,
        revision: revision.to_owned(),
        range,
        unique,
        rich: prose.has_rich(),
    })
}

/// Whether a quote is one word, or that word repeated, with the same word right beside it: in a run of
/// one word, the quote moved one word along reads the same and so does its context, so after an edit
/// there is no telling which of them it was on.
fn in_a_run(quote: &vivarium_core::Quote) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let inside = words(&quote.quote);
    let Some(word) = inside.first() else {
        return false;
    };
    let alone = inside.iter().all(|other| other == word);
    // The quote begins and ends where words do, so the word beside it is a whole word.
    let starts_clean = !quote.prefix.ends_with(char::is_alphanumeric)
        || !quote.quote.starts_with(char::is_alphanumeric);
    let ends_clean = !quote.suffix.starts_with(char::is_alphanumeric)
        || !quote.quote.ends_with(char::is_alphanumeric);
    alone
        && ((starts_clean && words(&quote.prefix).last() == Some(word))
            || (ends_clean && words(&quote.suffix).first() == Some(word)))
}

fn quote_matches(prose: &CommentProse<'_>, range: &Range<usize>, comment: &Comment) -> bool {
    prose
        .quote(range.clone())
        .is_some_and(|quote| quote.quote == comment.quote)
}

fn move_through_splice(
    range: Range<usize>,
    replaced: &Range<usize>,
    before: usize,
    after: usize,
) -> Option<Range<usize>> {
    if range.end <= replaced.start {
        return Some(range);
    }
    if range.start >= replaced.end {
        return Some(
            after.checked_sub(before - range.start)?..after.checked_sub(before - range.end)?,
        );
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::CommentLabel;
    use crate::store::Directory;
    use crate::writing::comments::{Proposal, propose_with_id};

    /// tools-edges: a proposal on a word inside a run of the same word, taken away before the editor
    /// first loads the part, detaches instead of moving to the next of them.
    #[test]
    fn a_proposal_inside_a_run_of_one_word_detaches_rather_than_moving_to_the_next()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let branch = folder.path().join("branches/part-2.md");
        std::fs::create_dir_all(branch.parent().ok_or("no folder")?)?;
        let run = vec!["no"; 20].join(" ");
        let head = "---\ntype: Branch\nx-vivarium-level: part\n---\n\n";
        std::fs::write(&branch, format!("{head}Empieza aquí. {run}. Termina.\n"))?;
        let proposal = Proposal {
            quote: "no",
            label: Some(CommentLabel::Gusto),
            root: None,
            within: None,
            place: None,
            rationale: "Sobra uno.",
            proposal: None,
            model: None,
            second_reading: false,
            at: "2026-12-19T10:00:00Z",
        };
        let made = propose_with_id(
            &mut Store::default(),
            &work,
            &branch,
            &proposal,
            "c1".to_owned(),
        )?;
        assert_eq!(made.quote, "no");

        // The word it was on goes, outside Vivarium, before the editor ever opens the part.
        let shorter = vec!["no"; 19].join(" ");
        let source = format!("{head}Empieza aquí. {shorter}. Termina.\n");
        std::fs::write(&branch, &source)?;
        let document = Document::parse(source.clone());
        let review = Review::read_at(&work, &branch, &hash(source.as_bytes()))?;

        let cards = review.cards(&document);
        let card = cards
            .iter()
            .find(|card| card.comment.id == "c1")
            .ok_or("no card")?;
        assert!(
            card.ranges.is_empty(),
            "the comment moved to another word: {:?}",
            card.ranges
        );
        Ok(())
    }

    const LISTED: &str = "Plan de la semana.\n\n1. Comprar las entradas del faro.\n\n   Nora las pide antes del lunes.\n\n2. Avisar a Marta.\n\nMarta abre la puerta del faro y sale al muelle.\n\nDespués vuelve a casa.\n";

    type Test = Result<(), Box<dyn std::error::Error>>;

    /// A part holding `prose` with the comment `c1` on `quote`, and its review as read from disk.
    fn commented(
        prose: &str,
        quote: &str,
    ) -> Result<(tempfile::TempDir, Review, Document), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let branch = folder.path().join("branches/part-2.md");
        std::fs::create_dir_all(branch.parent().ok_or("no folder")?)?;
        let source = format!("---\ntype: Branch\nx-vivarium-level: part\n---\n\n{prose}");
        std::fs::write(&branch, &source)?;
        let proposal = Proposal {
            quote,
            label: None,
            root: None,
            within: None,
            place: None,
            rationale: "Mira esto.",
            proposal: None,
            model: None,
            second_reading: false,
            at: "2026-12-19T10:00:00Z",
        };
        let id = "c1".to_owned();
        propose_with_id(&mut Store::default(), &work, &branch, &proposal, id)?;
        let review = Review::read_at(&work, &branch, &hash(source.as_bytes()))?;
        Ok((folder, review, Document::parse(source)))
    }

    /// Puts the comment's place at `range`, as a version that cut the same unchanged text into other
    /// blocks counted it, with the words that stand around `truly`.
    fn kept_at(
        review: &mut Review,
        document: &Document,
        (truly, range): (Range<usize>, Range<usize>),
        rich: bool,
    ) -> Result<(), &'static str> {
        let quote = CommentProse::new(document)
            .quote(truly)
            .ok_or("no words there")?;
        let context = Context {
            prefix: quote.prefix,
            suffix: quote.suffix,
            revision: prose_revision(document.body()),
            range,
            unique: true,
            rich,
        };
        review.anchors.insert("c1".to_owned(), Some(context));
        Ok(())
    }

    /// Where 0.4.0 kept «abre la puerta» in `LISTED`, and where it is when the text is read now.
    fn listed_places(document: &Document) -> Result<(Range<usize>, Range<usize>), &'static str> {
        let prose = CommentProse::new(document);
        let truly = prose.once("abre la puerta").ok_or("not there once")?;
        let old = 110..124;
        let there = prose.quote(old.clone()).ok_or("no old words")?;
        assert_eq!(there.quote, " la puerta del");
        Ok((truly, old))
    }

    fn found(review: &Review, document: &Document) -> Option<Range<usize>> {
        let prose = CommentProse::new(document);
        let comment = review.comment("c1")?;
        review.resolve(&prose, comment, &prose_revision(document.body()))
    }

    #[test]
    fn a_place_counted_over_other_blocks_of_the_same_text_is_found_by_its_words() -> Test {
        let (_folder, mut review, document) = commented(LISTED, "abre la puerta")?;
        let (truly, old) = listed_places(&document)?;
        kept_at(&mut review, &document, (truly.clone(), old), true)?;

        assert_eq!(found(&review, &document), Some(truly));
        Ok(())
    }

    #[test]
    fn a_place_that_cannot_be_carried_from_the_earlier_count_is_found_by_its_words() -> Test {
        let (_folder, mut review, document) = commented(LISTED, "abre la puerta")?;
        let (truly, _) = listed_places(&document)?;
        kept_at(&mut review, &document, (truly.clone(), 900..914), false)?;

        assert_eq!(found(&review, &document), Some(truly));
        Ok(())
    }

    #[test]
    fn opening_the_part_writes_the_new_place_and_not_a_detachment() -> Test {
        let (folder, mut review, document) = commented(LISTED, "abre la puerta")?;
        let (truly, old) = listed_places(&document)?;
        kept_at(&mut review, &document, (truly.clone(), old), true)?;

        review.track_open(&mut Store::default(), &document)?;

        let branch = folder.path().join("branches/part-2.md");
        let work = Directory::open(folder.path())?;
        let read = Review::read_at(&work, &branch, &hash(document.source().as_bytes()))?;
        let written = read.anchors.get("c1").and_then(Option::as_ref);
        assert_eq!(written.map(|context| context.range.clone()), Some(truly));
        Ok(())
    }

    #[test]
    fn words_twice_with_the_same_words_around_them_stay_detached() -> Test {
        let twin = "Aquella tarde de invierno, mientras llovía, Nora abre la puerta del faro y sale despacio al muelle viejo.";
        let prose = format!("{twin}\n\n{twin}\n");
        let (_folder, mut review, document) = commented(&prose, "Aquella")?;
        let shown = CommentProse::new(&document);
        let first = twin.find("abre la puerta").ok_or("not there")?;
        let truly = first..first + "abre la puerta".len();
        review.comments[0].quote = "abre la puerta".to_owned();
        assert_eq!(shown.once("abre la puerta"), None);
        kept_at(&mut review, &document, (truly, 0..14), true)?;

        assert_eq!(found(&review, &document), None);
        Ok(())
    }

    /// Where the comment is found, and where its words stand in the prose.
    type Seen = (Option<Range<usize>>, Vec<usize>);

    /// Where the comment is now, when 0.4.0 kept it at `range` between `prefix` and `suffix`, over
    /// blocks that it cut otherwise from a file that has not changed.
    fn found_from_0_4_0(
        prose: &str,
        quote: &str,
        (range, prefix, suffix): (Range<usize>, &str, &str),
    ) -> Result<Seen, Box<dyn std::error::Error>> {
        let (_folder, mut review, document) = commented(prose, "a")?;
        review.comments[0].quote = quote.to_owned();
        let context = Context {
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
            revision: prose_revision(document.body()),
            range: range.clone(),
            unique: true,
            rich: true,
        };
        review.anchors.insert("c1".to_owned(), Some(context));
        let shown = CommentProse::new(&document);
        assert!(!quote_matches(&shown, &range, &review.comments[0]));
        let text = shown.quote(0..shown.len()).ok_or("no prose")?.quote;
        let places = text.match_indices(quote).map(|(at, _)| at).collect();
        Ok((found(&review, &document), places))
    }

    #[test]
    fn a_comment_after_a_break_is_not_given_to_the_same_words_before_it() -> Test {
        let prose = "La puerta sigue abierta.\n\n***\n\nNadie contesta.\n\n- Llamar al puerto.\n\n  1. Nadie contesta.\n";
        let kept = (74..88, "\n\n", ".\n\n");

        let (at, places) = found_from_0_4_0(prose, "Nadie contesta", kept)?;

        assert_eq!(places.len(), 2);
        assert_eq!(at, None, "both places have the few words that were kept");
        Ok(())
    }

    #[test]
    fn a_comment_under_an_item_is_not_given_to_the_same_words_at_the_start() -> Test {
        let prose = "Nadie contesta.\n\nLena espera.\n\n1. Nora cierra la puerta del faro y baja al muelle sin decir nada a nadie.\n\n   Nadie contesta.\n\n<!-- -->\n";
        let kept = (107..121, "lle sin decir nada a nadie.\n\n   ", ".\n\n");

        let (at, places) = found_from_0_4_0(prose, "Nadie contesta", kept)?;

        assert_eq!(places.len(), 2);
        assert_eq!(at, places.last().map(|start| *start..*start + 14));
        Ok(())
    }

    #[test]
    fn words_there_once_are_found_when_both_kept_sides_are_cut_otherwise() -> Test {
        let prose = "Plan de la semana.\n\n1. Nora llega al faro.\n\n   Es de noche.\n\n2. Lena sale al muelle.\n\n   Llueve mucho.\n\n3. Marta vuelve.\n\n   Amanece.\n\nMarta abre la puerta del faro y sale al muelle.\n\nDespués vuelve a casa.\n";
        let kept = (
            58..67,
            "lega al faro.\n\n   Es de noche.\n\n",
            " al muelle.\n\n   Llueve mucho.\n\nM",
        );

        let (at, places) = found_from_0_4_0(prose, "Lena sale", kept)?;

        assert_eq!(places.len(), 1);
        assert_eq!(at, places.first().map(|start| *start..*start + 9));
        Ok(())
    }

    #[test]
    fn a_comment_on_a_whole_paragraph_is_not_given_to_another_that_says_the_same() -> Test {
        let prose = "- Escena del faro.\n\n  Pendiente.\n\n  - Falta la luz.\n\n- Escena del muelle.\n\n  Pendiente.\n\nLena espera en el muelle.\n";
        let kept = (3..15, "\n\n", "\n\n");

        let (at, _) = found_from_0_4_0(prose, "  Pendiente.", kept)?;

        assert_eq!(
            at, None,
            "its own paragraph lost the indentation it was kept with"
        );
        Ok(())
    }

    /// The comment on `word`, after `before` in `last`, is found on that word when 0.4.0 kept it at
    /// `range` between `prefix` and `suffix`, over a list that it cut otherwise.
    fn stays_on_its_word(
        last: &str,
        (before, word): (&str, &str),
        (range, prefix, suffix): (Range<usize>, &str, &str),
    ) -> Test {
        let listed = "Plan de la semana.\n\n1. Comprar las entradas del faro.\n\n   Nora las pide antes del lunes.\n\n2. Avisar a Marta.\n\n";
        let (_folder, mut review, document) = commented(&format!("{listed}{last}\n"), "a")?;
        review.comments[0].quote = word.to_owned();
        let context = Context {
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
            revision: prose_revision(document.body()),
            range: range.clone(),
            unique: true,
            rich: true,
        };
        review.anchors.insert("c1".to_owned(), Some(context));
        let shown = CommentProse::new(&document);
        assert!(quote_matches(&shown, &range, &review.comments[0]));
        let text = shown.quote(0..shown.len()).ok_or("no prose")?.quote;
        let start = text.find(&format!("{before}{word}")).ok_or("no words")? + before.len();
        let truly = start..start + word.len();
        assert_ne!(range, truly, "the kept range falls on other letters");
        assert_eq!(found(&review, &document), Some(truly));
        Ok(())
    }

    #[test]
    fn a_comment_on_a_word_is_not_given_to_its_letters_inside_the_next_one() -> Test {
        stays_on_its_word(
            "Marta mira el reloj y sale al muelle.",
            ("mira ", "el"),
            (115..117, "\n\nMarta mira ", " reloj y sale al muelle."),
        )
    }

    #[test]
    fn a_comment_on_an_article_is_not_given_to_the_end_of_another_word() -> Test {
        stays_on_its_word(
            "Marta cruza la plaza y sale al muelle.",
            ("cruza ", "la"),
            (116..118, "\n\nMarta cruza ", " plaza y sale al muelle."),
        )
    }

    #[test]
    fn a_comment_on_the_first_of_two_equal_words_is_not_given_to_the_second() -> Test {
        stays_on_its_word(
            "\u{2014}No. No. Ya no llega \u{2014}dice Nora.",
            ("\u{2014}", "No"),
            (
                107..109,
                "\n\n\u{2014}",
                ". No. Ya no llega \u{2014}dice Nora.",
            ),
        )
    }
}
