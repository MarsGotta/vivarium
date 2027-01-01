//! The discoveries of a work said in words: parts by their label and people by their name.

use serde_json::{Value, json};

use crate::story::discoveries::{
    Discoveries, DiscoveryClaim, DiscoveryMoment, DiscoverySecret, Stands,
};
use crate::team::tools::calls::can_read;
use crate::team::tools::story::Ctx;

/// The words for the positions and ids the views draw with.
struct Words<'a> {
    ctx: &'a Ctx<'a>,
    all: &'a Discoveries,
}

pub(crate) fn told(ctx: &Ctx<'_>, all: &Discoveries) -> Value {
    let words = Words { ctx, all };
    let open = |secret: &DiscoverySecret| !ctx.never.contains(&secret.id);
    let about = |at: u32| all.secrets.get(at as usize).filter(|one| open(one));
    json!({
        "partBeingWritten": words.part(all.here),
        "moments": all.moments.iter()
            .filter_map(|moment| Some(words.moment(moment, about(moment.secret)?)))
            .collect::<Vec<_>>(),
        "facts": all.secrets.iter().filter(|secret| open(secret))
            .map(|secret| words.secret(secret))
            .collect::<Vec<_>>(),
        "toLookAt": all.looks.iter()
            .filter_map(|look| Some(json!({
                "what": look.kind, "about": about(look.secret)?.name,
                "who": look.who.as_deref().map(|who| words.person(who)),
                "in": words.part(Some(look.at)), "andIn": words.part(look.other),
            })))
            .collect::<Vec<_>>(),
    })
}

impl Words<'_> {
    fn part(&self, at: Option<u32>) -> Option<&str> {
        let part = self.all.parts.get(at? as usize)?;
        Some(&part.label)
    }

    /// Whether this run may read the words of the part at `at`.
    fn readable(&self, at: Option<u32>) -> bool {
        at.and_then(|at| self.all.parts.get(at as usize))
            .is_none_or(|part| can_read(self.ctx.server, self.ctx.work, &part.id))
    }

    fn person<'a>(&'a self, id: &'a str) -> &'a str {
        if id == vivarium_core::READER {
            return "the reader";
        }
        self.all
            .people
            .iter()
            .find(|person| person.id == id)
            .map_or(id, |person| &person.name)
    }

    fn moment(&self, moment: &DiscoveryMoment, secret: &DiscoverySecret) -> Value {
        let who: Vec<&str> = moment
            .who
            .iter()
            .filter(|who| !self.ctx.never.contains(*who))
            .map(|who| self.person(who))
            .collect();
        json!({
            "when": moment.when, "part": self.part(moment.at), "who": who,
            "learns": verb(moment.know), "about": secret.name,
            "stillToHappen": moment.pending, "wasIn": moment.was,
        })
    }

    fn secret(&self, secret: &DiscoverySecret) -> Value {
        json!({
            "id": secret.id, "name": secret.name, "inOneLine": secret.line,
            "whenKnownItBreaks": secret.consequence,
            "clues": secret.clues.iter().filter(|clue| self.readable(clue.part))
                .map(|clue| json!({ "part": self.part(clue.part), "text": clue.text }))
                .collect::<Vec<_>>(),
            "who": secret.claims.iter()
                .filter(|claim| !self.ctx.never.contains(&claim.who))
                .map(|claim| self.claim(claim))
                .collect::<Vec<_>>(),
            "trail": secret.trail.iter().filter(|trace| self.readable(Some(trace.at)))
                .map(|trace| json!({ "does": trace.kind, "part": self.part(Some(trace.at)), "sentence": trace.sentence }))
                .collect::<Vec<_>>(),
            "firstNamedIn": self.part(secret.named),
            "notNamedSince": self.part(secret.unnamed),
            "somethingStillToCome": secret.open,
        })
    }

    fn claim(&self, claim: &DiscoveryClaim) -> Value {
        let from = if claim.always {
            Some("before the work")
        } else {
            self.part(claim.since)
        };
        let mut told = json!({ "who": self.person(&claim.who) });
        match claim.know {
            Some(know) => told["now"] = json!(verb(know)),
            None => told["now"] = json!("does not know yet"),
        }
        if let Some(from) = from {
            told["from"] = json!(from);
        }
        if let Some(planned) = &claim.planned {
            told["planned"] = json!({
                "learns": verb(planned.know),
                "in": self.part(planned.at).unwrap_or("no part yet"),
            });
        }
        if let Some(believes) = &claim.believes {
            told["believesUntilThen"] = json!(believes);
        }
        if let Some(sentence) = claim
            .sentence
            .as_ref()
            .filter(|_| self.readable(claim.since))
        {
            told["shownBy"] = json!(sentence);
        }
        told
    }
}

fn verb(know: Stands) -> &'static str {
    match know {
        Stands::Knows => "knows",
        Stands::Suspects => "suspects",
    }
}
