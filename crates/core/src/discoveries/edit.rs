//! The changes the views make to «Quién lo sabe»: each touches only the values of one person in
//! one property of one root's header. A branch is written as the header holds it, relative to the
//! root.

use super::Know;
use crate::front_data::{Data, read_front};
use crate::properties::{
    Planned, PropertyValue, append_value, properties_of, remove_value, replace_value, same_property,
};

/// The values of the property `name`, with their positions.
fn values(front: &str, name: &str) -> Vec<PropertyValue> {
    read_front(front)
        .map(|data| properties_of(&data))
        .unwrap_or_default()
        .into_iter()
        .find(|one| same_property(&one.name, name))
        .map(|one| one.values)
        .unwrap_or_default()
}

fn word(value: &PropertyValue) -> Option<Know> {
    value.words().first().and_then(|word| Know::read(word))
}

fn theirs(value: &PropertyValue, who: &str) -> bool {
    value.who.as_deref() == Some(who)
}

/// Whether the value holds `know` of `who` still to come: planned so, or a bare «not yet», which
/// waits for them to know.
fn waits(value: &PropertyValue, who: &str, know: Know) -> bool {
    if !theirs(value, who) {
        return false;
    }
    match &value.planned {
        Some(planned) => Know::read(&planned.value) == Some(know),
        None => know == Know::Knows && word(value).is_none() && value.since.is_none(),
    }
}

/// What a person who waits for nothing yet says in the file.
fn not_yet(who: &str) -> PropertyValue {
    let mut value = PropertyValue::of_words("not-yet");
    value.who = Some(who.to_owned());
    value
}

fn planned(know: Know, within: Option<&str>) -> Planned {
    Planned {
        value: know.word().to_owned(),
        within: within.map(str::to_owned),
        was: None,
    }
}

/// Plans that `who` comes to `know` in `within`, or leaves where undecided. It moves the value that
/// already waits for that; else it goes on what they are now, and else it is a value of its own.
#[must_use]
pub fn place(
    front: &str,
    name: &str,
    who: &str,
    know: Know,
    within: Option<&str>,
) -> Option<String> {
    let found = values(front, name);
    let waiting = found.iter().position(|value| waits(value, who, know));
    let bare = found
        .iter()
        .rposition(|value| theirs(value, who) && value.planned.is_none());
    match waiting.or(bare) {
        Some(index) => {
            let mut value = found[index].clone();
            value.planned = Some(planned(know, within));
            replace_value(front, name, index, &value)
        }
        None => {
            let mut value = not_yet(who);
            value.planned = Some(planned(know, within));
            append_value(front, name, &value)
        }
    }
}

/// Someone new who has something to find out, not decided where.
#[must_use]
pub fn add_pending(front: &str, name: &str, who: &str) -> Option<String> {
    let mut value = not_yet(who);
    value.planned = Some(planned(Know::Knows, None));
    append_value(front, name, &value)
}

/// Takes out what is still to come for `who`. What they already know or suspect stays, and a value
/// that only waited goes with it.
#[must_use]
pub fn remove_pending(front: &str, name: &str, who: &str) -> Option<String> {
    let mut next = front.to_owned();
    for index in (0..values(front, name).len()).rev() {
        let value = values(&next, name).get(index)?.clone();
        if !theirs(&value, who) {
            continue;
        }
        if word(&value).is_none() {
            next = remove_value(&next, name, index)?;
        } else if value.planned.is_some() {
            let mut kept = value;
            kept.planned = None;
            next = replace_value(&next, name, index, &kept)?;
        }
    }
    Some(next)
}

/// What was waiting for `know` waits now for the other, where it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub from: Know,
    pub to: Know,
}

/// Turns «se entera» into «empieza a sospecharlo», or back.
#[must_use]
pub fn stage(front: &str, name: &str, who: &str, turn: Stage) -> Option<String> {
    let found = values(front, name);
    let index = found
        .iter()
        .position(|value| waits(value, who, turn.from))?;
    let mut value = found[index].clone();
    let within = value.planned.as_ref().and_then(|one| one.within.clone());
    value.planned = Some(planned(turn.to, within.as_deref()));
    replace_value(front, name, index, &value)
}

/// What `who` thinks until then, on the value that waits or on the last of theirs.
#[must_use]
pub fn believes(front: &str, name: &str, who: &str, words: &str) -> Option<String> {
    let found = values(front, name);
    let index = found
        .iter()
        .position(|value| theirs(value, who) && value.planned.is_some())
        .or_else(|| found.iter().rposition(|value| theirs(value, who)))?;
    let mut value = found[index].clone();
    value.believes = Some(words.trim())
        .filter(|words| !words.is_empty())
        .map(str::to_owned);
    replace_value(front, name, index, &value)
}

/// What waited for it no longer does: knowing ends every wait, suspecting only that of suspecting.
fn settled(value: &PropertyValue, who: &str, know: Know) -> bool {
    theirs(value, who) && (know == Know::Knows || waits(value, who, Know::Suspects))
}

fn drop_waits(front: &str, name: &str, who: &str, know: Know) -> Option<String> {
    let mut next = front.to_owned();
    for index in (0..values(front, name).len()).rev() {
        let value = values(&next, name).get(index)?.clone();
        if !settled(&value, who, know) || (value.planned.is_none() && word(&value).is_some()) {
            continue;
        }
        next = if word(&value).is_none() {
            remove_value(&next, name, index)?
        } else {
            let mut kept = value;
            kept.planned = None;
            replace_value(&next, name, index, &kept)?
        };
    }
    Some(next)
}

/// Writes that `who` came to `know` in `since`: what waited for it goes, and there is one value per
/// person and branch.
#[must_use]
pub fn happened(front: &str, name: &str, who: &str, know: Know, since: &str) -> Option<String> {
    let waiting = values(front, name)
        .into_iter()
        .find(|value| waits(value, who, know));
    let believed = waiting.as_ref().and_then(|value| value.believes.clone());
    let next = drop_waits(front, name, who, know)?;
    let mut value = PropertyValue::of_words(know.word());
    value.who = Some(who.to_owned());
    value.since = Some(since.to_owned());
    value.believes = believed.filter(|_| know == Know::Suspects);
    let same = values(&next, name)
        .iter()
        .position(|one| theirs(one, who) && one.since.as_deref() == Some(since));
    match same {
        Some(index) => {
            // What is still to come for more than this stays on the value of that branch.
            let held = values(&next, name).get(index)?.clone();
            value.planned = held
                .planned
                .filter(|one| Know::read(&one.value) > Some(know));
            value.believes = value.believes.or(held.believes);
            replace_value(&next, name, index, &value)
        }
        None => append_value(&next, name, &value),
    }
}

/// A moment already written that the author puts elsewhere: the value from `from` holds from `to`.
#[must_use]
pub fn move_to(front: &str, name: &str, who: &str, from: &str, to: &str) -> Option<String> {
    let found = values(front, name);
    let index = found
        .iter()
        .position(|value| theirs(value, who) && value.since.as_deref() == Some(from))?;
    let mut value = found[index].clone();
    value.since = Some(to.to_owned());
    replace_value(front, name, index, &value)
}

/// The values of a property after branches were deleted: what was planned there is undecided again
/// and says where it was, and so is what had happened there.
#[must_use]
pub fn forget(front: &str, name: &str, gone: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut next = front.to_owned();
    for index in 0..values(front, name).len() {
        let mut value = values(&next, name).get(index)?.clone();
        let mut changed = false;
        if let Some(ahead) = &mut value.planned
            && let Some(was) = ahead.within.as_deref().and_then(&gone)
        {
            (ahead.within, ahead.was) = (None, Some(was));
            changed = true;
        }
        if let (Some(was), Some(know)) = (value.since.as_deref().and_then(&gone), word(&value)) {
            value.since = None;
            value.value = Data::text("not-yet");
            value.planned = Some(Planned {
                value: know.word().to_owned(),
                within: None,
                was: Some(was),
            });
            changed = true;
        }
        if changed {
            next = replace_value(&next, name, index, &value)?;
        }
    }
    Some(next)
}

/// Says by hand what `who` holds at the end of a part: knowing ends what was planned, suspecting
/// leaves it, and none takes back what they had by then. `by_then` tells whether what is written as
/// since a branch already holds there.
#[must_use]
pub fn stands(
    front: &str,
    name: &str,
    who: &str,
    (know, since): (Option<Know>, &str),
    by_then: &dyn Fn(Option<&str>) -> bool,
) -> Option<String> {
    let held = |value: &PropertyValue| {
        theirs(value, who) && word(value).is_some() && by_then(value.since.as_deref())
    };
    let found: Vec<PropertyValue> = values(front, name).into_iter().filter(held).collect();
    let has = |wanted: Know| found.iter().any(|value| word(value) == Some(wanted));
    match know {
        Some(Know::Knows) if has(Know::Knows) => remove_pending(front, name, who),
        Some(Know::Knows) => happened(front, name, who, Know::Knows, since),
        Some(Know::Suspects) if !has(Know::Knows) && has(Know::Suspects) => Some(front.to_owned()),
        Some(Know::Suspects) => suspecting(front, name, who, since, &held),
        None => taken_back(front, name, &|value| held(value)),
    }
}

/// Takes out the values `gone` chooses; what one of them still planned stays, waiting.
fn taken_back(front: &str, name: &str, gone: &dyn Fn(&PropertyValue) -> bool) -> Option<String> {
    let mut next = front.to_owned();
    for index in (0..values(front, name).len()).rev() {
        let value = values(&next, name).get(index)?.clone();
        if !gone(&value) {
            continue;
        }
        next = match (&value.planned, value.who.as_deref()) {
            (Some(planned), Some(who)) => {
                let mut waiting = not_yet(who);
                waiting.planned = Some(planned.clone());
                waiting.believes = value.believes.clone();
                replace_value(&next, name, index, &waiting)?
            }
            _ => remove_value(&next, name, index)?,
        };
    }
    Some(next)
}

/// What they knew since a part they now only suspect since that part.
fn suspecting(
    front: &str,
    name: &str,
    who: &str,
    since: &str,
    held: &dyn Fn(&PropertyValue) -> bool,
) -> Option<String> {
    let found = values(front, name);
    let knew = found
        .iter()
        .find(|value| held(value) && word(value) == Some(Know::Knows));
    let since = knew
        .and_then(|value| value.since.clone())
        .unwrap_or_else(|| since.to_owned());
    let suspected = found
        .iter()
        .any(|value| held(value) && word(value) == Some(Know::Suspects));
    let knows = |value: &PropertyValue| held(value) && word(value) == Some(Know::Knows);
    let next = taken_back(front, name, &knows)?;
    if suspected {
        return Some(next);
    }
    let mut value = PropertyValue::of_words(Know::Suspects.word());
    value.who = Some(who.to_owned());
    value.since = Some(since);
    append_value(&next, name, &value)
}
