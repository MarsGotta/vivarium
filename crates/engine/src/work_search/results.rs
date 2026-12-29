//! The sentences of the work that say what was asked, and how they are handed out: the report, a page of
//! them, and what became of one.

use vivarium_core::{Phrase, Sentence, TextOffsets};

use super::PAGE;
use super::gather::{Doc, Gathered, Passage};
use super::types::{
    SearchArea, SearchAreaResults, SearchContext, SearchCounts, SearchGroup, SearchPage,
    SearchRange, SearchRecheck, SearchReport, SearchResult, SearchSpot, SearchUnread,
    SearchWordCount,
};

/// One sentence found: which file, which passage of it and which sentences.
struct Hit {
    doc: usize,
    passage: usize,
    sentence: Sentence,
}

/// Everything one search found.
pub(crate) struct Found {
    docs: Vec<Doc>,
    hits: Vec<Hit>,
    unread: Vec<SearchUnread>,
}

fn hits_in(doc: usize, of: &Doc, phrase: &Phrase) -> Vec<Hit> {
    let at = |head: bool| {
        of.passages
            .iter()
            .enumerate()
            .filter(move |(_, passage)| passage.head == head)
            .flat_map(move |(index, passage)| {
                let found = passage.text.find(phrase).into_iter();
                found.map(move |sentence| Hit {
                    doc,
                    passage: index,
                    sentence,
                })
            })
    };
    let mut hits: Vec<Hit> = at(false).collect();
    if hits.is_empty() {
        hits.extend(at(true).next());
    }
    hits
}

fn hits_of(docs: &[Doc], phrase: &Phrase) -> Vec<Hit> {
    docs.iter()
        .enumerate()
        .flat_map(|(index, doc)| hits_in(index, doc, phrase))
        .collect()
}

fn number(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

impl Found {
    pub(crate) fn new(gathered: Gathered, phrase: Option<&Phrase>) -> Self {
        let Gathered { docs, unread } = gathered;
        let hits = phrase.map_or_else(Vec::new, |phrase| hits_of(&docs, phrase));
        let mut found = Self { docs, hits, unread };
        found.order_folded_roots();
        found
    }

    /// Roots that fold by type are walked type by type.
    fn order_folded_roots(&mut self) {
        if self.of_area(SearchArea::Roots).count() <= PAGE {
            return;
        }
        let docs = &self.docs;
        let mut order: Vec<&str> = Vec::new();
        for doc in docs
            .iter()
            .filter(|doc| doc.place.area() == SearchArea::Roots)
        {
            let id = doc.group.as_ref().map_or("", |group| group.id.as_str());
            if !order.contains(&id) {
                order.push(id);
            }
        }
        order.sort_unstable();
        self.hits.sort_by_key(|hit| {
            let doc = &docs[hit.doc];
            let id = doc.group.as_ref().map_or("", |group| group.id.as_str());
            let area = SearchArea::ALL
                .iter()
                .position(|area| *area == doc.place.area());
            let kind = (doc.place.area() == SearchArea::Roots)
                .then(|| order.iter().position(|one| *one == id));
            (area, kind)
        });
    }

    fn of_area(&self, area: SearchArea) -> impl Iterator<Item = usize> {
        (0..self.hits.len()).filter(move |&at| self.docs[self.hits[at].doc].place.area() == area)
    }

    fn counts(&self) -> SearchCounts {
        let [branches, roots, tree, notebook, material, conversations] =
            SearchArea::ALL.map(|area| number(self.of_area(area).count()));
        SearchCounts {
            total: number(self.hits.len()),
            branches,
            roots,
            tree,
            notebook,
            material,
            conversations,
        }
    }

    pub(crate) fn report(&self, words: Vec<SearchWordCount>) -> SearchReport {
        SearchReport {
            counts: self.counts(),
            areas: SearchArea::ALL
                .into_iter()
                .filter_map(|area| self.area(area))
                .collect(),
            words,
            unread: self.unread.clone(),
        }
    }

    fn area(&self, area: SearchArea) -> Option<SearchAreaResults> {
        let hits: Vec<usize> = self.of_area(area).collect();
        if hits.is_empty() {
            return None;
        }
        let folds = matches!(area, SearchArea::Branches | SearchArea::Roots) && hits.len() > PAGE;
        Some(SearchAreaResults {
            area,
            count: number(hits.len()),
            groups: if folds {
                self.groups(&hits)
            } else {
                Vec::new()
            },
            results: if folds {
                Vec::new()
            } else {
                hits.iter().take(PAGE).map(|&at| self.result(at)).collect()
            },
        })
    }

    fn groups(&self, hits: &[usize]) -> Vec<SearchGroup> {
        let mut groups: Vec<SearchGroup> = Vec::new();
        for &at in hits {
            let Some(group) = self.docs[self.hits[at].doc].group.as_ref() else {
                continue;
            };
            match groups.iter_mut().find(|held| held.id == group.id) {
                Some(held) => held.count += 1,
                None => groups.push(SearchGroup {
                    count: 1,
                    ..group.clone()
                }),
            }
        }
        groups
    }

    /// Fifty results from `offset` of a place, of one of its groups, or of all.
    pub(crate) fn page(
        &self,
        area: Option<SearchArea>,
        group: Option<&str>,
        offset: usize,
    ) -> SearchPage {
        let asked: Vec<usize> = (0..self.hits.len())
            .filter(|&at| {
                let doc = &self.docs[self.hits[at].doc];
                area.is_none_or(|area| doc.place.area() == area)
                    && group
                        .is_none_or(|group| doc.group.as_ref().is_some_and(|held| held.id == group))
            })
            .collect();
        SearchPage {
            total: number(asked.len()),
            results: asked
                .into_iter()
                .skip(offset)
                .take(PAGE)
                .map(|at| self.result(at))
                .collect(),
        }
    }

    pub(crate) fn count(&self) -> u32 {
        number(self.hits.len())
    }

    /// How many results each of `words` would have on its own, leaving out those with none.
    pub(crate) fn words(&self, words: Vec<String>) -> Vec<SearchWordCount> {
        words
            .into_iter()
            .filter_map(|word| {
                let count = hits_of(&self.docs, &Phrase::parse(&word)?).len();
                (count > 0).then(|| SearchWordCount {
                    word,
                    count: number(count),
                })
            })
            .collect()
    }

    fn result(&self, at: usize) -> SearchResult {
        let hit = &self.hits[at];
        let doc = &self.docs[hit.doc];
        let passage = &doc.passages[hit.passage];
        let whole = passage.text.text();
        let start = hit.sentence.at.start;
        let text = &whole[hit.sentence.at.clone()];
        let offsets = TextOffsets::new(text);
        let (before, after) = beside(doc, hit);
        SearchResult {
            ordinal: number(at),
            place: doc.place.clone(),
            at: moved(&passage.spot, &whole[..start]),
            section: passage
                .section
                .clone()
                .filter(|_| doc.place.area() == SearchArea::Tree),
            text: text.to_owned(),
            matches: hit
                .sentence
                .matches
                .iter()
                .map(|found| SearchRange {
                    start: number(offsets.units_at(found.start - start)),
                    end: number(offsets.units_at(found.end - start)),
                })
                .collect(),
            before,
            after,
        }
    }

    /// What became of `old`, a result of an earlier search, now that the work was read again.
    pub(crate) fn recheck(&self, old: &SearchResult) -> SearchRecheck {
        let (area, id) = (old.place.area(), old.place.id());
        let same_file = |doc: &Doc| doc.place.area() == area && doc.place.id() == id;
        if !self.docs.iter().any(same_file) {
            let unread = self
                .unread
                .iter()
                .any(|one| one.area == area && one.id == id);
            return if unread {
                SearchRecheck::Unread
            } else {
                SearchRecheck::Gone
            };
        }
        let now: Vec<SearchResult> = (0..self.hits.len())
            .filter(|&at| same_file(&self.docs[self.hits[at].doc]))
            .map(|at| self.result(at))
            .collect();
        compare(old, now)
    }
}

/// Where the sentence starts, when the passage starts at `spot` and `lead` stands before it.
fn moved(spot: &SearchSpot, lead: &str) -> SearchSpot {
    let by = number(lead.encode_utf16().count());
    let mut spot = spot.clone();
    if let SearchSpot::Block { offset, .. } | SearchSpot::Message { offset, .. } = &mut spot {
        *offset = offset.saturating_add(by);
    }
    spot
}

/// One sentence of a passage, as the context of another.
fn context(passage: &Passage, last: bool) -> Option<SearchContext> {
    let sentences = passage.text.sentences();
    let at = if last {
        sentences.last()
    } else {
        sentences.first()
    }?
    .clone();
    let whole = passage.text.text();
    Some(SearchContext {
        at: moved(&passage.spot, &whole[..at.start]),
        text: whole[at].to_owned(),
    })
}

/// The sentences before and after a hit in its file. Names and titles are nobody's neighbours.
fn beside(doc: &Doc, hit: &Hit) -> (Option<SearchContext>, Option<SearchContext>) {
    let passage = &doc.passages[hit.passage];
    let sentences = passage.text.sentences();
    let whole = passage.text.text();
    let near = |index: usize| {
        let at = sentences.get(index)?.clone();
        Some(SearchContext {
            at: moved(&passage.spot, &whole[..at.start]),
            text: whole[at].to_owned(),
        })
    };
    let body = |passage: &&Passage| !passage.head;
    if passage.head {
        let after = doc
            .passages
            .iter()
            .filter(body)
            .find_map(|one| context(one, false));
        return (None, after);
    }
    let before = hit
        .sentence
        .sentences
        .start
        .checked_sub(1)
        .and_then(&near)
        .or_else(|| {
            let earlier = doc.passages[..hit.passage].iter().rev().filter(body);
            earlier.into_iter().find_map(|one| context(one, true))
        });
    let after = near(hit.sentence.sentences.end).or_else(|| {
        let later = doc.passages[hit.passage + 1..].iter().filter(body);
        later.into_iter().find_map(|one| context(one, false))
    });
    (before, after)
}

/// Whether two results stand in the same part of their file: the same block, field or message.
fn same_anchor(left: &SearchSpot, right: &SearchSpot) -> bool {
    match (left, right) {
        (SearchSpot::Block { index, .. }, SearchSpot::Block { index: other, .. }) => index == other,
        (SearchSpot::Field { key, .. }, SearchSpot::Field { key: other, .. }) => key == other,
        (SearchSpot::Line { line_id, .. }, SearchSpot::Line { line_id: other, .. }) => {
            line_id == other
        }
        (
            SearchSpot::Message {
                turn_id, speaker, ..
            },
            SearchSpot::Message {
                turn_id: other_turn,
                speaker: other,
                ..
            },
        ) => turn_id == other_turn && speaker == other,
        _ => std::mem::discriminant(left) == std::mem::discriminant(right),
    }
}

/// The same sentence wherever it moved in its file, else the one that took its place.
fn compare(old: &SearchResult, now: Vec<SearchResult>) -> SearchRecheck {
    let index = |spot: &SearchSpot| match spot {
        SearchSpot::Block { index, .. } => *index,
        _ => 0,
    };
    let same = now
        .iter()
        .filter(|one| one.text == old.text)
        .min_by_key(|one| {
            let elsewhere = !same_anchor(&one.at, &old.at);
            (elsewhere, index(&one.at).abs_diff(index(&old.at)))
        });
    if let Some(result) = same {
        return SearchRecheck::Same {
            result: Box::new(result.clone()),
        };
    }
    let text = |context: &Option<SearchContext>| context.as_ref().map(|one| one.text.clone());
    let changed = now.into_iter().find(|one| {
        same_anchor(&one.at, &old.at)
            || (old.before.is_some() && text(&one.before) == text(&old.before))
            || (old.after.is_some() && text(&one.after) == text(&old.after))
    });
    changed.map_or(SearchRecheck::NoLongerSays, |result| {
        SearchRecheck::Changed {
            result: Box::new(result),
        }
    })
}
