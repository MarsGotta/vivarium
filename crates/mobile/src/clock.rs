//! The clock the engine is handed on a phone, on the author's own calendar.
//!
//! The device is asked for its time zone each time, through Foundation, as the phone's own calendar is. The app's
//! JavaScript keeps the zone it started in for as long as it is open (React Native 0.88 never tells Hermes that it
//! changed), so the app reads it from here too.

use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// What a screenshot launch pins the clock to, so that «hoy» is the day of a board: seconds since 1970 and her offset then.
static PINNED: Mutex<Option<(u32, i32)>> = Mutex::new(None);

/// Pins the clock the engine reads to `now`, `zone` seconds east of UTC, or lets it follow the device's again when there
/// is no `now`. Only screenshot launches and tests call it.
#[uniffi::export]
pub fn pin_clock(now: Option<u32>, zone: i32) {
    *PINNED.lock().unwrap_or_else(PoisonError::into_inner) = now.map(|now| (now, zone));
}

fn pinned() -> Option<(u32, i32)> {
    *PINNED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Seconds since 1970 at this moment.
pub(crate) fn now() -> i64 {
    let device = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
            .unwrap_or(0)
    };
    pinned().map_or_else(device, |(now, _)| i64::from(now))
}

/// The moment it is, as an ISO 8601 instant in the author's own time: its first ten characters are the day on her
/// calendar, which is the day the engine writes in her files.
pub(crate) fn iso_now() -> String {
    let seconds = now();
    vivarium_engine::instant_text(seconds, offset_at(seconds))
}

/// The author's offset from UTC at `seconds` since 1970, in seconds east, in the time zone the device is in now.
#[uniffi::export]
#[must_use]
pub fn zone_at(seconds: u32) -> i32 {
    device_offset_at(i64::from(seconds))
}

/// The offset of the clock the engine reads at `seconds`: the device's, moved by as much as a pinned zone differs from it,
/// so that a moment of the other half of the year keeps its own.
pub(crate) fn offset_at(seconds: i64) -> i32 {
    let moved = pinned().map_or(0, |(now, zone)| zone - device_offset_at(i64::from(now)));
    device_offset_at(seconds) + moved
}

#[cfg(target_vendor = "apple")]
fn device_offset_at(seconds: i64) -> i32 {
    use objc2_foundation::NSTimeZone;

    objc2::rc::autoreleasepool(|_| {
        // Foundation keeps the zone it read first until it is told to look again: she may have travelled since.
        NSTimeZone::resetSystemTimeZone();
        offset_in(&NSTimeZone::systemTimeZone(), seconds)
    })
}

/// The offset of a zone at a moment, with its summer time.
#[cfg(target_vendor = "apple")]
fn offset_in(zone: &objc2_foundation::NSTimeZone, seconds: i64) -> i32 {
    #[allow(clippy::cast_precision_loss)]
    let date = objc2_foundation::NSDate::dateWithTimeIntervalSince1970(seconds as f64);
    i32::try_from(zone.secondsFromGMTForDate(&date)).unwrap_or(0)
}

/// Nothing else runs this app: UTC, so that the crate builds.
#[cfg(not(target_vendor = "apple"))]
fn device_offset_at(_seconds: i64) -> i32 {
    0
}

#[cfg(all(test, target_vendor = "apple"))]
mod tests {
    use objc2_foundation::{NSString, NSTimeZone};

    use super::*;

    #[test]
    fn a_zone_says_its_winter_and_its_summer_time() -> Result<(), &'static str> {
        let zone = |name: &str| NSTimeZone::timeZoneWithName(&NSString::from_str(name));
        let (winter, summer) = (1_797_377_400, 1_783_209_600); // 15 December and 5 July 2026
        let madrid = zone("Europe/Madrid").ok_or("no Madrid")?;
        assert_eq!(offset_in(&madrid, winter), 3_600);
        assert_eq!(offset_in(&madrid, summer), 7_200);
        let bogota = zone("America/Bogota").ok_or("no Bogotá")?;
        assert_eq!(offset_in(&bogota, summer), -18_000);
        Ok(())
    }
}
