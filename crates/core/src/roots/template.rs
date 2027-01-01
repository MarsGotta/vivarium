//! `templates/<slug>.md` (P26): what is proposed when a root is made. One file each, copied to the
//! work. A template proposes and never binds: a root keeps what it has whatever its template says.

use crate::front::front_data::{Data, key, read_front, set, write_front};
use crate::front::frontmatter::split;
use crate::roots::properties::{Holds, PROPERTIES, same_property};

/// One property a template proposes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateProperty {
    /// Its name, which joins it to a root's property.
    pub name: String,
    /// What it holds.
    pub holds: Holds,
    /// The grey words under it in a new root.
    pub help: String,
    /// The templates of the roots it takes; none means any.
    pub accepts: Vec<String>,
    /// The options to choose from, when it holds one of them.
    pub options: Vec<String>,
    /// `one`, `two` or `many`, as written.
    pub how_many: Option<String>,
    /// Whether a new root shows it empty; otherwise it waits in «Añadir una propiedad».
    pub shown_at_creation: bool,
}

/// A template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// What a root's `type` says; it never changes.
    pub id: String,
    /// Its name.
    pub title: String,
    /// The group of the sidebar.
    pub group: String,
    /// The name of its icon.
    pub icon: String,
    /// What it proposes, in order.
    pub properties: Vec<TemplateProperty>,
}

impl TemplateProperty {
    /// A property of text with nothing else said, offered later.
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            holds: Holds::Text,
            help: String::new(),
            accepts: Vec::new(),
            options: Vec::new(),
            how_many: None,
            shown_at_creation: false,
        }
    }

    fn read(data: &Data) -> Option<Self> {
        let word = |name: &str| data.get(name).and_then(Data::word);
        Some(Self {
            name: word("name")?,
            holds: Holds::read(word("holds").as_deref().unwrap_or("text")),
            help: word("help").unwrap_or_default(),
            accepts: data.get("accepts").map(Data::words).unwrap_or_default(),
            options: data.get("options").map(Data::words).unwrap_or_default(),
            how_many: word("how-many"),
            shown_at_creation: matches!(data.get("shown-at-creation"), Some(Data::Bool(true))),
        })
    }

    /// The property as the file writes it.
    #[must_use]
    pub fn data(&self) -> Data {
        let mut entries = vec![
            ("name".to_owned(), Data::text(&self.name)),
            ("holds".to_owned(), Data::text(self.holds.word())),
        ];
        if !self.accepts.is_empty() {
            let accepts = self.accepts.iter().map(|one| Data::text(one)).collect();
            entries.push(("accepts".to_owned(), Data::List(accepts)));
        }
        if !self.options.is_empty() {
            let options = self.options.iter().map(|one| Data::text(one)).collect();
            entries.push(("options".to_owned(), Data::List(options)));
        }
        if let Some(how_many) = &self.how_many {
            entries.push(("how-many".to_owned(), Data::text(how_many)));
        }
        if !self.help.is_empty() {
            entries.push(("help".to_owned(), Data::text(&self.help)));
        }
        let shown = Data::Bool(self.shown_at_creation);
        entries.push(("shown-at-creation".to_owned(), shown));
        Data::Map(entries)
    }
}

/// A template file read. None when it names no id.
#[must_use]
pub fn read_template(source: &str) -> Option<Template> {
    let data = read_front(split(source).front)?;
    let word = |name: &str| data.get(name).and_then(Data::word);
    let id = word("x-vivarium-id")?;
    Some(Template {
        title: word("title").unwrap_or_else(|| id.clone()),
        group: word("x-vivarium-group").unwrap_or_default(),
        icon: word("x-vivarium-icon").unwrap_or_default(),
        properties: data
            .get(PROPERTIES)
            .map_or(&[][..], Data::items)
            .iter()
            .filter_map(TemplateProperty::read)
            .collect(),
        id,
    })
}

/// The file of a new template.
#[must_use]
pub fn template_file(template: &Template) -> String {
    let properties = template.properties.iter().map(TemplateProperty::data);
    let entry = |name: &str, value: &str| (name.to_owned(), Data::text(value));
    write_front(&[
        entry("type", "Template"),
        entry("title", &template.title),
        entry("x-vivarium-id", &template.id),
        entry("x-vivarium-group", &template.group),
        entry("x-vivarium-icon", &template.icon),
        (PROPERTIES.to_owned(), Data::List(properties.collect())),
    ])
}

/// The template file with its properties in the order of `names`, those not named after them. Each
/// takes the place, `shown`, of the group it was dragged to. Keys Vivarium does not know stay.
#[must_use]
pub fn arrange_template(source: &str, names: &[(&str, bool)]) -> Option<String> {
    let parts = split(source);
    let data = read_front(parts.front)?;
    let mut left: Vec<Data> = data.get(PROPERTIES)?.items().to_vec();
    let mut ordered = Vec::new();
    for (name, shown) in names {
        let found = left.iter().position(|item| {
            item.get("name")
                .and_then(Data::word)
                .is_some_and(|one| same_property(&one, name))
        });
        if let Some(found) = found {
            ordered.push(shown_as(left.remove(found), *shown));
        }
    }
    ordered.append(&mut left);
    let front = set(parts.front, &[key(PROPERTIES)], &Data::List(ordered))?;
    Some(format!("{}{front}{}", parts.bom, parts.body))
}

fn shown_as(item: Data, shown: bool) -> Data {
    let Data::Map(mut entries) = item else {
        return item;
    };
    match entries
        .iter_mut()
        .find(|(name, _)| name == "shown-at-creation")
    {
        Some((_, value)) => *value = Data::Bool(shown),
        None => entries.push(("shown-at-creation".to_owned(), Data::Bool(shown))),
    }
    Data::Map(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn property(name: &str, holds: Holds) -> TemplateProperty {
        TemplateProperty {
            name: name.to_owned(),
            holds,
            help: "Where: at home, or away".to_owned(),
            accepts: vec!["Place".to_owned()],
            options: vec!["green".to_owned()],
            how_many: Some("one".to_owned()),
            shown_at_creation: false,
        }
    }

    #[test]
    fn a_template_file_reads_as_it_was_written_and_can_be_rearranged() -> Test {
        let template = Template {
            id: "Boat".to_owned(),
            title: "Boat".to_owned(),
            group: "Boats".to_owned(),
            icon: "anchor".to_owned(),
            properties: vec![
                property("Berth", Holds::Root),
                property("Paint", Holds::Text),
            ],
        };
        let file = template_file(&template);
        assert_eq!(read_template(&file).ok_or("none")?, template, "{file}");
        let moved = arrange_template(&file, &[("paint", true)]).ok_or("none")?;
        let read = read_template(&moved).ok_or("none")?;
        assert_eq!(read.properties[0].name, "Paint");
        assert!(read.properties[0].shown_at_creation);
        assert_eq!(read.properties[1], template.properties[0]);
        Ok(())
    }
}
