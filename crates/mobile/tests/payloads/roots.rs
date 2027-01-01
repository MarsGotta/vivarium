//! What the screens of Raíces and of the story read, for the invented space of the phone.

use serde_json::{Map, Value};
use vivarium_mobile::{MobileError, Space};

use super::{Made, fixture, path_of, sample};

const WORK: &str = "tidewater";

type Views = Map<String, Value>;

/// What the screens of a root read, by the id of the root.
#[derive(Default)]
struct PerRoot {
    views: Views,
    relations: Views,
    scenes: Views,
    mentions: Views,
}

fn put(
    into: &mut Views,
    id: &str,
    json: Result<String, MobileError>,
) -> Result<(), Box<dyn std::error::Error>> {
    into.insert(id.to_owned(), serde_json::from_str(&json?)?);
    Ok(())
}

impl PerRoot {
    fn read(&mut self, space: &Space, root: &Value) -> Result<(), Box<dyn std::error::Error>> {
        let Some(id) = root["id"].as_str() else {
            return Ok(());
        };
        let (work, own) = (|| WORK.to_owned(), || id.to_owned());
        put(&mut self.views, id, space.root(work(), own()))?;
        put(&mut self.relations, id, space.root_relations(work(), own()))?;
        put(&mut self.mentions, id, space.root_mentions(work(), own()))?;
        if root["typeId"] == "Relationship" {
            put(&mut self.scenes, id, space.relation_scenes(work(), own()))?;
        }
        Ok(())
    }
}

fn per_root(space: &Space, catalogue: &Value) -> Made {
    let mut maps = PerRoot::default();
    for root in catalogue["roots"].as_array().into_iter().flatten() {
        maps.read(space, root)?;
    }
    let named = [
        ("roots/root-views.json", maps.views),
        ("roots/root-relations.json", maps.relations),
        ("roots/relation-scenes.json", maps.scenes),
        ("roots/root-mentions.json", maps.mentions),
    ];
    let made = named.map(|(name, map)| (name.to_owned(), Value::Object(map)));
    Ok(made.into())
}

fn canon(space: &Space) -> Made {
    let listed = sample(
        "roots/canon-documents.json",
        space.canon_documents(WORK.to_owned()),
    )?;
    let mut views = Views::new();
    for id in listed
        .1
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|document| document["id"].as_str())
    {
        put(
            &mut views,
            id,
            space.canon_document(WORK.to_owned(), id.to_owned()),
        )?;
    }
    let views = (
        "roots/canon-documents-view.json".to_owned(),
        Value::Object(views),
    );
    Ok(vec![listed, views])
}

/// Everything the page of Nora reads beside the root itself.
fn page_of_nora(space: &Space) -> Result<(String, Value), Box<dyn std::error::Error>> {
    let (work, nora) = (|| WORK.to_owned(), || "roots/characters/nora.md".to_owned());
    let read = [
        ("properties", space.root_properties(work(), nora())?),
        ("page", space.root_page(work(), nora())?),
        ("used", space.used_properties(work())?),
        ("templates", space.templates(work())?),
        ("species", space.species(work())?),
    ];
    let mut page = Views::new();
    for (name, json) in read {
        page.insert(name.to_owned(), serde_json::from_str(&json)?);
    }
    Ok(("roots/pages.json".to_owned(), Value::Object(page)))
}

pub(super) fn samples() -> Made {
    let dir = fixture("mobile-space")?;
    let space = Space::open(path_of(&dir))?;
    let work = || WORK.to_owned();
    let catalogue = sample("roots/roots.json", space.roots(work()))?;
    let mut made = per_root(&space, &catalogue.1)?;
    made.push(catalogue);
    made.push(sample(
        "roots/map-all.json",
        space.work_map(work(), None, None),
    )?);
    made.push(sample(
        "roots/timeline.json",
        space.work_timeline(work(), None, None),
    )?);
    made.push(page_of_nora(&space)?);
    made.extend(canon(&space)?);
    Ok(made)
}
