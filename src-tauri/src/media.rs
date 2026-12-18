//! Showing the pictures, sounds and films of the author's documents to the webview.
//!
//! The webview asks for `vivarium-media://localhost/<path in the space>`, and the engine answers for
//! the path: only a media file inside the open space is sent, never a hidden folder, a link out of
//! the space or any other kind of file. This module only speaks HTTP for it: the whole file, or the
//! part a player asks for. Nothing here decides what may be shown.

use tauri::http::{Request, Response, StatusCode, header};
use tauri::{Manager, Runtime};
use vivarium_engine::Engine;

/// The scheme the webview loads media through.
pub(crate) const SCHEME: &str = "vivarium-media";

/// Serves the media scheme with the engine the app manages.
pub(crate) fn register<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.register_asynchronous_uri_scheme_protocol(SCHEME, |context, request, responder| {
        let engine = Engine::clone(&context.app_handle().state::<Engine>());
        tauri::async_runtime::spawn_blocking(move || responder.respond(answer(&engine, &request)));
    })
}

/// The answer to one request: 200 with the file, 206 with the part asked for, and 404 for anything
/// that is not shown.
pub(crate) fn answer(engine: &Engine, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Some(path) = decode(request.uri().path().trim_start_matches('/')) else {
        return status(StatusCode::NOT_FOUND);
    };
    let range = request
        .headers()
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .and_then(byte_range);
    // A small picture is asked for by `?thumb=<size>`; what cannot be scaled is sent as the file it is.
    let thumbnail =
        thumb_size(request.uri().query()).and_then(|size| engine.media_thumbnail(&path, size).ok());
    match thumbnail.map_or_else(|| engine.media_slice(&path, range), Ok) {
        Ok(slice) => {
            let end = slice.start + slice.bytes.len() as u64;
            // Whatever is not the whole file is a partial answer, whether or not a range was asked for.
            let partial = slice.start > 0 || end < slice.total;
            let mut reply = headers(Response::builder(), slice.mime).status(if partial {
                StatusCode::PARTIAL_CONTENT
            } else {
                StatusCode::OK
            });
            if partial {
                reply = reply.header(
                    header::CONTENT_RANGE,
                    format!("bytes {}-{}/{}", slice.start, end - 1, slice.total),
                );
            }
            reply
                .body(slice.bytes)
                .unwrap_or_else(|_| status(StatusCode::NOT_FOUND))
        }
        Err(_) => status(StatusCode::NOT_FOUND),
    }
}

/// What every answer says about itself. A media file is shown as a picture, a sound or a film and never
/// as a page: the policy lets a vector drawing show as an image and nothing else, runs no script in it,
/// gives it no origin to call the app from, and forbids guessing another type. No other site may read it.
fn headers(reply: tauri::http::response::Builder, mime: &str) -> tauri::http::response::Builder {
    reply
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, "no-cache")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; img-src 'self'; media-src 'self'; style-src 'unsafe-inline'; sandbox",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
}

/// The size a `thumb=<size>` query asks for.
fn thumb_size(query: Option<&str>) -> Option<u32> {
    query?
        .split('&')
        .find_map(|pair| pair.strip_prefix("thumb="))?
        .parse()
        .ok()
}

fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut reply = Response::new(Vec::new());
    *reply.status_mut() = code;
    reply
}

/// The first and last byte of a `bytes=a-b` or `bytes=a-` request; a suffix range gets the whole file.
fn byte_range(value: &str) -> Option<(u64, Option<u64>)> {
    let (first, last) = value.strip_prefix("bytes=")?.split_once('-')?;
    let first = first.trim().parse().ok()?;
    let last = last.trim();
    Some((
        first,
        if last.is_empty() {
            None
        } else {
            last.parse().ok()
        },
    ))
}

/// A path as the interface wrote it: every byte `%XX` decoded, and valid UTF-8.
pub(crate) fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let pair = text.get(at + 1..at + 3)?;
            out.push(u8::from_str_radix(pair, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_decoded_and_bad_escapes_are_refused() {
        assert_eq!(decode("a%20b/%C3%B1.png").as_deref(), Some("a b/ñ.png"));
        assert_eq!(decode("%2e%2e/x.png").as_deref(), Some("../x.png"));
        assert_eq!(decode("%zz"), None);
        assert_eq!(decode("%C3"), None);
        assert_eq!(decode("a%2"), None);
    }

    #[test]
    fn every_answer_carries_the_policy_and_opens_the_file_to_no_other_site()
    -> Result<(), tauri::http::Error> {
        let reply = headers(Response::builder(), "image/svg+xml").body(Vec::<u8>::new())?;
        let said =
            |name: header::HeaderName| reply.headers().get(name).and_then(|v| v.to_str().ok());
        let policy = said(header::CONTENT_SECURITY_POLICY).unwrap_or_default();
        assert!(policy.contains("default-src 'none'"), "{policy}");
        assert!(policy.split("; ").any(|part| part == "sandbox"), "{policy}");
        assert_eq!(said(header::X_CONTENT_TYPE_OPTIONS), Some("nosniff"));
        assert_eq!(said(header::CONTENT_TYPE), Some("image/svg+xml"));
        assert_eq!(said(header::ACCESS_CONTROL_ALLOW_ORIGIN), None);
        Ok(())
    }

    #[test]
    fn a_thumbnail_is_asked_for_by_its_size() {
        assert_eq!(thumb_size(Some("thumb=128")), Some(128));
        assert_eq!(thumb_size(Some("a=1&thumb=64")), Some(64));
        assert_eq!(thumb_size(Some("thumb=big")), None);
        assert_eq!(thumb_size(None), None);
    }

    #[test]
    fn a_range_names_its_first_and_last_byte() {
        assert_eq!(byte_range("bytes=0-1"), Some((0, Some(1))));
        assert_eq!(byte_range("bytes=500-"), Some((500, None)));
        assert_eq!(byte_range("bytes=-500"), None);
        assert_eq!(byte_range("items=1-2"), None);
    }

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn get(
        engine: &Engine,
        uri: &str,
        range: Option<&str>,
    ) -> Result<Response<Vec<u8>>, tauri::http::Error> {
        let mut request = Request::builder().uri(uri);
        if let Some(range) = range {
            request = request.header(header::RANGE, range);
        }
        Ok(answer(engine, &request.body(Vec::new())?))
    }

    fn space() -> Result<(tempfile::TempDir, Engine), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let path = dir.path();
        std::fs::write(
            path.join("vivarium.yml"),
            "vivarium: 1\nkind: author-space\n",
        )?;
        std::fs::create_dir_all(path.join("w/a.assets"))?;
        std::fs::create_dir_all(path.join(".vivarium"))?;
        std::fs::write(
            path.join("w/a.assets/p.png"),
            (0..100u8).collect::<Vec<_>>(),
        )?;
        std::fs::write(path.join(".vivarium/p.png"), b"secret")?;
        let (events, _inbox) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-17T10:00:00Z".to_owned())?;
        engine.open_space(path);
        Ok((dir, engine))
    }

    #[test]
    fn a_media_file_of_the_space_is_sent_whole_or_in_parts() -> Test {
        let (_dir, engine) = space()?;
        let whole = get(&engine, "vivarium-media://localhost/w/a.assets/p.png", None)?;
        assert_eq!(whole.status(), StatusCode::OK);
        assert_eq!(whole.body().len(), 100);
        assert_eq!(whole.headers()[header::CONTENT_TYPE], "image/png");
        let uri = "vivarium-media://localhost/w/a.assets/p.png";
        let part = get(&engine, uri, Some("bytes=10-19"))?;
        assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(part.headers()[header::CONTENT_RANGE], "bytes 10-19/100");
        assert_eq!(part.body().as_slice(), &(10..20u8).collect::<Vec<_>>()[..]);
        Ok(())
    }

    /// A 3 by 2 PNG.
    const PICTURE: [u8; 77] = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 3, 0, 0, 0, 2, 8, 6,
        0, 0, 0, 157, 116, 102, 26, 0, 0, 0, 20, 73, 68, 65, 84, 120, 156, 99, 180, 169, 136, 250,
        207, 0, 5, 76, 48, 6, 136, 6, 0, 47, 106, 2, 17, 102, 50, 212, 170, 0, 0, 0, 0, 73, 69, 78,
        68, 174, 66, 96, 130,
    ];

    #[test]
    fn a_thumbnail_is_sent_for_a_picture_and_kept_in_the_cache() -> Test {
        let (dir, engine) = space()?;
        std::fs::write(dir.path().join("w/a.assets/q.png"), PICTURE)?;
        let uri = "vivarium-media://localhost/w/a.assets/q.png?thumb=64";
        let small = get(&engine, uri, None)?;
        assert_eq!(small.status(), StatusCode::OK);
        assert_eq!(small.headers()[header::CONTENT_TYPE], "image/png");
        let cached = std::fs::read_dir(dir.path().join(".vivarium/cache/thumbs"))?.count();
        assert_eq!(cached, 1);
        // What cannot be scaled is sent as the file it is.
        let plain = get(
            &engine,
            "vivarium-media://localhost/w/a.assets/p.png?thumb=64",
            None,
        )?;
        assert_eq!(plain.body().len(), 100);
        Ok(())
    }

    #[test]
    fn nothing_outside_the_shown_files_is_sent() -> Test {
        let (_dir, engine) = space()?;
        for uri in [
            "vivarium-media://localhost/.vivarium/p.png",
            "vivarium-media://localhost/%2e%2evivarium/p.png",
            "vivarium-media://localhost/w/../.vivarium/p.png",
            "vivarium-media://localhost/w/%2e%2e/%2evivarium/p.png",
            "vivarium-media://localhost//etc/hosts.png",
            "vivarium-media://localhost/%2Fetc%2Fpasswd.png",
            "vivarium-media://localhost/w/a.assets/missing.png",
            "vivarium-media://localhost/vivarium.yml",
            "vivarium-media://localhost/",
        ] {
            assert_eq!(
                get(&engine, uri, None)?.status(),
                StatusCode::NOT_FOUND,
                "{uri}"
            );
        }
        Ok(())
    }
}
