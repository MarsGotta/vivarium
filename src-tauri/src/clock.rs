//! The clock the app reads, so that neither the core nor the engine ever asks for the time. The
//! installed app reads the system's. The debug build alone may fix it with `VIVARIUM_DEBUG_NOW`, an
//! ISO 8601 date and time with its offset such as `2026-12-09T22:30:00+01:00`, so that the checks can
//! say what day it is, like `VIVARIUM_DEBUG_APPEARANCE` does for the appearance.

use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since 1970 at this moment.
pub(crate) fn now() -> u32 {
    told()
        .and_then(|moment| u32::try_from(moment.timestamp()).ok())
        .unwrap_or_else(system)
}

/// The moment it is, as an ISO 8601 instant written in the author's own time: the system's, or the one the
/// debug build was told to read. The engine is handed this and never asks for the time itself. Its first ten
/// characters are the day on her calendar, which is the day the engine writes in her files: in UTC, what she
/// decides just after midnight would carry the day before.
pub(crate) fn iso_now() -> String {
    let seconds = i64::from(now());
    vivarium_engine::instant_text(seconds, offset_at(seconds))
}

/// The author's offset from UTC, in seconds east, at `seconds` since 1970: her Mac's time zone, or the offset
/// `VIVARIUM_DEBUG_NOW` is written with when the debug build was told the moment, so that the checks say what
/// day it is on any Mac. The engine is handed this and never asks for the zone itself.
pub(crate) fn offset_at(seconds: i64) -> i32 {
    told().map_or_else(
        || local_offset(seconds),
        |moment| moment.offset().local_minus_utc(),
    )
}

fn local_offset(seconds: i64) -> i32 {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(seconds, 0)
        .single()
        .map_or(0, |moment| moment.offset().local_minus_utc())
}

fn system() -> u32 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

/// Sets the same clock in the webview before any page script runs.
#[cfg(debug_assertions)]
pub(crate) fn webview<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    let Some(moment) = told() else {
        return builder;
    };
    let millis = moment.timestamp_millis();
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

/// The moment `VIVARIUM_DEBUG_NOW` names, when it is set to one the app can read. Nothing else reads it.
#[cfg(debug_assertions)]
fn told() -> Option<chrono::DateTime<chrono::FixedOffset>> {
    let text = std::env::var("VIVARIUM_DEBUG_NOW").ok()?;
    let moment = chrono::DateTime::parse_from_rfc3339(&text).ok();
    if moment.is_none() {
        eprintln!("VIVARIUM_DEBUG_NOW is not an ISO 8601 date and time with an offset: {text}");
    }
    moment
}

#[cfg(not(debug_assertions))]
fn told() -> Option<chrono::DateTime<chrono::FixedOffset>> {
    None
}
