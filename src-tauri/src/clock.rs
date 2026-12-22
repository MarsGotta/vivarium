//! The clock the app reads, so that neither the core nor the engine ever asks for the time. The
//! installed app reads the system's. The debug build alone may fix it with `VIVARIUM_DEBUG_NOW`, an
//! ISO 8601 date and time with its offset such as `2026-12-09T22:30:00+01:00`, so that the checks can
//! say what day it is, like `VIVARIUM_DEBUG_APPEARANCE` does for the appearance.

use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since 1970 at this moment.
pub(crate) fn now() -> u32 {
    fixed().unwrap_or_else(system)
}

/// The moment it is, as an ISO 8601 instant written in the author's own time: the system's, or the one the
/// debug build was told to read. The engine is handed this and never asks for the time itself. Its first ten
/// characters are the day on her calendar, which is the day the engine writes in her files: in UTC, what she
/// decides just after midnight would carry the day before.
pub(crate) fn iso_now() -> String {
    let seconds = i64::from(now());
    iso(seconds, offset_at(seconds))
}

/// `seconds` since 1970 as an instant written `offset` seconds east of UTC.
fn iso(seconds: i64, offset: i32) -> String {
    chrono::DateTime::from_timestamp(seconds, 0)
        .zip(chrono::FixedOffset::east_opt(offset))
        .map_or_else(String::new, |(at, zone)| {
            at.with_timezone(&zone)
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
        })
}

/// The author's offset from UTC, in seconds east, at `seconds` since 1970: her Mac's time zone, or the offset
/// `VIVARIUM_DEBUG_NOW` is written with when the debug build was told the moment, so that the checks say what
/// day it is on any Mac. The engine is handed this and never asks for the zone itself.
pub(crate) fn offset_at(seconds: i64) -> i32 {
    fixed_offset().unwrap_or_else(|| local_offset(seconds))
}

fn local_offset(seconds: i64) -> i32 {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(seconds, 0)
        .single()
        .map_or(0, |moment| moment.offset().local_minus_utc())
}

#[cfg(not(debug_assertions))]
fn fixed_offset() -> Option<i32> {
    None
}

/// The offset `VIVARIUM_DEBUG_NOW` is written with, when it is set to a moment the app can read.
#[cfg(debug_assertions)]
fn fixed_offset() -> Option<i32> {
    let text = std::env::var("VIVARIUM_DEBUG_NOW").ok()?;
    instant(&text)?;
    let (_, rest) = text.split_once('T')?;
    let split = rest.find(['Z', '+', '-'])?;
    i32::try_from(utc_offset(&rest[split..])?).ok()
}

fn system() -> u32 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

#[cfg(not(debug_assertions))]
fn fixed() -> Option<u32> {
    None
}

/// Sets the same clock in the webview before any page script runs.
#[cfg(debug_assertions)]
pub(crate) fn webview<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    let Some(seconds) = fixed() else {
        return builder;
    };
    let millis = u64::from(seconds) * 1000;
    builder.append_invoke_initialization_script(format!(
        r#"
        ;(() => {{
            const now = {millis};
            const NativeDate = globalThis.Date;
            globalThis.Date = new Proxy(NativeDate, {{
                apply: () => new NativeDate(now).toString(),
                construct: (target, args, newTarget) =>
                    Reflect.construct(target, args.length ? args : [now], newTarget),
                get: (target, key, receiver) =>
                    key === 'now' ? () => now : Reflect.get(target, key, receiver)
            }});
        }})();
        "#
    ))
}

/// The moment `VIVARIUM_DEBUG_NOW` names, when it is set to one the app can read.
#[cfg(debug_assertions)]
fn fixed() -> Option<u32> {
    let text = std::env::var("VIVARIUM_DEBUG_NOW").ok()?;
    let moment = instant(&text);
    if moment.is_none() {
        eprintln!("VIVARIUM_DEBUG_NOW is not an ISO 8601 date and time with an offset: {text}");
    }
    moment
}

/// `2026-12-09T22:30:00+01:00`, or `…Z`, as seconds since 1970.
#[cfg(debug_assertions)]
fn instant(text: &str) -> Option<u32> {
    let (date, rest) = text.split_once('T')?;
    let split = rest.find(['Z', '+', '-'])?;
    let (clock, offset) = rest.split_at(split);
    let seconds = days_since_1970(date)? * 86_400 + time_of_day(clock)? - utc_offset(offset)?;
    u32::try_from(seconds).ok()
}

/// How many days after 1970-01-01 a `YYYY-MM-DD` date falls (the civil calendar, proleptic).
#[cfg(debug_assertions)]
fn days_since_1970(date: &str) -> Option<i64> {
    let mut parts = date.splitn(3, '-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_day = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    Some(era * 146_097 + of_day - 719_468)
}

/// Seconds into the day of `HH:MM:SS`; a fraction of a second is left out.
#[cfg(debug_assertions)]
fn time_of_day(clock: &str) -> Option<i64> {
    let mut parts = clock.splitn(3, ':');
    let hours: i64 = parts.next()?.parse().ok()?;
    let minutes: i64 = parts.next()?.parse().ok()?;
    let seconds: i64 = parts.next()?.split('.').next()?.parse().ok()?;
    ((0..24).contains(&hours) && (0..60).contains(&minutes) && (0..61).contains(&seconds))
        .then_some(hours * 3600 + minutes * 60 + seconds)
}

/// Seconds east of UTC that `Z`, `+HH:MM` or `-HH:MM` name.
#[cfg(debug_assertions)]
fn utc_offset(offset: &str) -> Option<i64> {
    if offset == "Z" {
        return Some(0);
    }
    let sign = if offset.starts_with('-') { -1 } else { 1 };
    let (hours, minutes) = offset.get(1..)?.split_once(':')?;
    let (hours, minutes): (i64, i64) = (hours.parse().ok()?, minutes.parse().ok()?);
    Some(sign * (hours * 3600 + minutes * 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moment_is_written_with_the_day_on_the_authors_calendar() {
        // 2026-12-11T23:30:00Z: half past midnight of the 12th in Madrid, the evening of the 11th in Bogotá.
        let moment = 1_797_031_800;
        assert_eq!(iso(moment, 3_600), "2026-12-12T00:30:00+01:00");
        assert_eq!(iso(moment, 0), "2026-12-11T23:30:00+00:00");
        assert_eq!(iso(moment, -18_000), "2026-12-11T18:30:00-05:00");
    }
}
