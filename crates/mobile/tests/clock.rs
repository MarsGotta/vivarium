//! The phone's clock follows the device's time zone. A test program of its own, because it changes the zone of the whole process,
//! which `TZ` sets for Foundation as the phone's settings do.
#![cfg(target_vendor = "apple")]

use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use vivarium_mobile::{Space, pin_clock, zone_at};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WINTER: u32 = 1_797_377_400; // 2026-12-15T23:30:00Z
const SUMMER: u32 = 1_783_209_600; // 2026-07-05T00:00:00Z

/// The part she would write today, which the fixture leaves empty.
const PART: &str = "branches/ep3-harvest-festival/ch-05-iris/part-3.md";

static ZONE: Mutex<()> = Mutex::new(());

/// The zone of the process for as long as the guard is held.
fn alone() -> MutexGuard<'static, ()> {
    ZONE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn arrive_in(zone: &str, _alone: &MutexGuard<'static, ()>) {
    // SAFETY: the tests of this program hold `ZONE` for as long as they run, so nothing reads the environment meanwhile.
    unsafe { std::env::set_var("TZ", zone) };
}

/// Copies a text of the fixture as last saved on a summer day, with a line in today's part, saved the last of all that night.
fn copy_text(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut text = fs::read(from)?;
    let mut seconds = SUMMER - 3_600;
    if to.ends_with(PART) {
        text.extend("\nIris deja la llave en el muelle.\n".as_bytes());
        seconds = SUMMER;
    }
    fs::write(to, text)?;
    let saved = UNIX_EPOCH + Duration::from_secs(u64::from(seconds));
    fs::File::options()
        .write(true)
        .open(to)?
        .set_modified(saved)
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            copy_text(&entry.path(), &target)?;
        }
    }
    Ok(())
}

#[test]
fn a_time_zone_that_changes_while_the_app_is_open_is_the_one_used_next() {
    let alone = alone();
    arrive_in("Europe/Madrid", &alone);
    assert_eq!(zone_at(WINTER), 3_600);
    assert_eq!(zone_at(SUMMER), 7_200, "summer time");
    arrive_in("America/Bogota", &alone);
    assert_eq!(zone_at(WINTER), -18_000);
}

#[test]
fn where_she_left_a_part_in_summer_is_said_in_summer_time() -> Tested {
    let alone = alone();
    arrive_in("Europe/Madrid", &alone);
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    pin_clock(Some(WINTER), 3_600);
    let view = space.where_we_are_view("tidewater".to_owned());
    pin_clock(None, 0);
    let view: Value = serde_json::from_str(&view?)?;
    assert_eq!(view["today"]["date"], "2026-12-16");
    assert_eq!(
        view["todayPart"]["leftAt"]["time"], "2:00",
        "{}",
        view["todayPart"]
    );
    Ok(())
}

/// At any hour one of the two ends of the world is on another day than UTC.
#[test]
fn a_decision_is_dated_on_her_own_calendar() -> Tested {
    let alone = alone();
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    for (zone, offset, title) in [
        ("Pacific/Kiritimati", 50_400, "Este"),
        ("Etc/GMT+12", -43_200, "Oeste"),
    ] {
        arrive_in(zone, &alone);
        let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())?;
        let entry: Value = serde_json::from_str(
            &space.create_decision("tidewater".to_owned(), title.to_owned())?,
        )?;
        let here = vivarium_engine::instant_text(now, offset);
        assert_eq!(entry["date"].as_str(), here.get(..10), "{zone}");
    }
    Ok(())
}

/// A screenshot of a board reads «hoy» as the day the board draws, in what the engine writes as in what the page shows.
#[test]
fn a_pinned_clock_dates_what_she_writes() -> Tested {
    let alone = alone();
    arrive_in("Europe/Madrid", &alone);
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    pin_clock(Some(WINTER), 3_600);
    let entry = space.create_decision("tidewater".to_owned(), "La llave".to_owned());
    pin_clock(None, 0);
    let entry: Value = serde_json::from_str(&entry?)?;
    assert_eq!(entry["date"], "2026-12-16");
    Ok(())
}
