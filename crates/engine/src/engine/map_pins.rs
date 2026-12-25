//! Where the author put the nodes of the map: her own choice, kept in `.vivarium/map-pins.json` by root.
//!
//! The map is laid out from the links, the same every time for the same roots. A node the author moves stays where she
//! put it: this file is not a cache (nothing rebuilds it), so it goes through the store and the versions like her other
//! choices, and «Reordenar» clears it. The layout itself stays in the interface; the engine only keeps the points.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::store::{self, Directory};

pub(crate) const AT: &str = ".vivarium/map-pins.json";
/// How far from the middle of the map a pinned node may be: past it a point is a mistake, not a choice.
const FARTHEST: f64 = 100_000.0;

/// A node of the map the author put in place, in the map's own coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapPin {
    /// The root, by its id.
    pub root: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    pins: BTreeMap<String, Point>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Point {
    x: f64,
    y: f64,
}

fn read(work: &Directory) -> (File, Option<String>) {
    match work.read(&PathBuf::from(AT)) {
        Ok(bytes) => (
            serde_json::from_slice(&bytes).unwrap_or_default(),
            Some(store::hash(&bytes)),
        ),
        Err(_) => (File::default(), None),
    }
}

fn save(
    store: &mut store::Store,
    work: &Directory,
    file: &File,
    base: Option<&str>,
) -> Result<(), EngineError> {
    let bytes =
        serde_json::to_vec_pretty(file).map_err(|error| EngineError::Io(error.to_string()))?;
    let at = PathBuf::from(AT);
    match base {
        Some(base) => store.write_inside(work, &at, &bytes, base)?,
        None => store.create_inside(work, &at, &bytes, true)?,
    }
    store.versioned_paths(work.path(), &[&at]);
    Ok(())
}

fn pins(file: &File) -> Vec<MapPin> {
    file.pins
        .iter()
        .map(|(root, point)| MapPin {
            root: root.clone(),
            x: point.x,
            y: point.y,
        })
        .collect()
}

impl Engine {
    /// The nodes of the map the author put in place.
    ///
    /// # Errors
    /// If the work is not open.
    pub fn map_pins(&self, work_id: &str) -> Result<Vec<MapPin>, EngineError> {
        let directory = Directory::open(&lock(&self.state).work(work_id)?)?;
        Ok(pins(&read(&directory).0))
    }

    /// Keeps a node of the map where the author put it.
    ///
    /// # Errors
    /// If the root is not a root file of the work, the point is not a point of the map, or the file cannot be written.
    pub fn pin_map_node(
        &self,
        work_id: &str,
        root_id: &str,
        x: f64,
        y: f64,
    ) -> Result<Vec<MapPin>, EngineError> {
        if !on_the_map(x) || !on_the_map(y) {
            return Err(EngineError::Invalid("not a point of the map".to_owned()));
        }
        let mut state = lock(&self.state);
        let directory = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&directory)?;
        if !is_root_file(root_id) {
            return Err(EngineError::Invalid("not a root of the work".to_owned()));
        }
        directory
            .open_regular(Path::new(root_id))
            .map_err(|_| EngineError::NotFound(root_id.to_owned()))?;
        let (mut file, base) = read(&directory);
        // A root that is gone leaves no pin behind.
        file.pins
            .retain(|root, _| directory.open_regular(Path::new(root)).is_ok());
        file.pins.insert(
            root_id.to_owned(),
            Point {
                x: x.round(),
                y: y.round(),
            },
        );
        save(&mut state.store, &directory, &file, base.as_deref())?;
        Ok(pins(&file))
    }

    /// Lets the map put every node where its links put it: «Reordenar».
    ///
    /// # Errors
    /// If the work is not open or the file cannot be written.
    pub fn clear_map_pins(&self, work_id: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let directory = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&directory)?;
        let (file, base) = read(&directory);
        if base.is_none() || file.pins.is_empty() {
            return Ok(());
        }
        save(
            &mut state.store,
            &directory,
            &File::default(),
            base.as_deref(),
        )
    }
}

fn on_the_map(coordinate: f64) -> bool {
    coordinate.is_finite() && coordinate.abs() <= FARTHEST
}

/// A root file by its id: `roots/<folder>/<name>.md`, relative, with no way out of the work.
fn is_root_file(id: &str) -> bool {
    id.strip_prefix("roots/").is_some_and(|rest| {
        rest.ends_with(".md")
            && !id.contains(['\\', '\0'])
            && id.split('/').all(|part| !part.is_empty() && part != "..")
    })
}
