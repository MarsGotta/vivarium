//! A card that changes a property by the name the root's page shows it with. Only a text one: the
//! rest are changed by the author in the page.

use vivarium_core::{
    Data, Holds, Property, PropertyValue, mark_new, put_value, read_front, replace_value,
    same_property, split,
};

use crate::base::error::EngineError;
use crate::roots;

/// The text property called `name` and where its value that says `quote` is; none where the
/// property says nothing yet and nothing is quoted.
fn find(source: &str, name: &str, quote: &str) -> Result<(Property, Option<usize>), EngineError> {
    let turned = roots::turned(source);
    let found = read_front(split(&turned).front)
        .map_or_else(Vec::new, |data| vivarium_core::properties_of(&data));
    let property = found
        .iter()
        .find(|one| same_property(&one.name, name))
        .ok_or_else(|| no_property(name, &found))?;
    if property.holds != Holds::Text {
        return Err(of_another_kind(&property.name, &property.holds));
    }
    let said = |value: &PropertyValue| value.words().join(" · ") == quote;
    let at = property.values.iter().rposition(said);
    if at.is_none() && !(quote.is_empty() && property.values.is_empty()) {
        return Err(EngineError::Invalid(format!(
            "«{}» does not say that: quote one of its values whole, as read_root gives it",
            property.name
        )));
    }
    Ok((property.clone(), at))
}

fn no_property(name: &str, found: &[Property]) -> EngineError {
    let texts: Vec<&str> = found
        .iter()
        .filter(|one| one.holds == Holds::Text)
        .map(|one| one.name.as_str())
        .collect();
    let can = if texts.is_empty() {
        "it has no text property to change".to_owned()
    } else {
        format!("the ones that can be changed here: {}", texts.join(", "))
    };
    EngineError::Invalid(format!("the root has no property called «{name}»: {can}"))
}

fn of_another_kind(name: &str, holds: &Holds) -> EngineError {
    let kind = match holds {
        Holds::List => "a list",
        Holds::Option => "one of its options",
        Holds::Root => "other roots",
        Holds::Moment => "a moment",
        Holds::WhoKnows => "who knows it",
        Holds::TextPerRoot => "a text for each root",
        _ => "something Vivarium does not change from a card",
    };
    EngineError::Invalid(format!(
        "«{name}» holds {kind}: the author changes it in the root's page"
    ))
}

/// The name the card shows for the property.
pub(crate) fn name(source: &str, name: &str, quote: &str) -> Result<String, EngineError> {
    find(source, name, quote).map(|(property, _)| property.name)
}

/// The file with the quoted value said anew, everything else as it was.
pub(crate) fn splice(
    source: &str,
    (name, quote): (&str, &str),
    replacement: &str,
) -> Result<String, EngineError> {
    let (property, at) = find(source, name, quote)?;
    let turned = roots::turned(source);
    let parts = split(&turned);
    let value = match at.and_then(|at| property.values.get(at)) {
        Some(old) => PropertyValue {
            value: Data::text(replacement),
            ..old.clone()
        },
        None => PropertyValue::of_words(replacement),
    };
    let front = match at {
        Some(at) => replace_value(parts.front, &property.name, at, &value),
        None => put_value(parts.front, &property.name, &value),
    };
    let front = front
        .filter(|_| !replacement.contains('\0'))
        .ok_or_else(|| EngineError::Invalid("the property cannot be written".to_owned()))?;
    Ok(format!("{}{}{}", parts.bom, mark_new(&front), parts.body))
}
