//! The Cuaderno and the pages of Tú, for the invented space of the phone.

use vivarium_mobile::Space;

use super::{Made, fixture, path_of, sample};

pub(super) fn samples() -> Made {
    let dir = fixture("mobile-space")?;
    let space = Space::open(path_of(&dir))?;
    let work = || "tidewater".to_owned();
    Ok(vec![
        sample("notebook-tidewater.json", space.notebook(work()))?,
        sample("retired-tidewater.json", space.retired_everywhere(work()))?,
        sample("metrics-tidewater.json", space.work_metrics(work()))?,
        sample("health-tidewater.json", space.project_health(work()))?,
        sample("voice.json", space.voice())?,
        sample("where-tidewater.json", space.where_we_are_view(work()))?,
    ])
}
