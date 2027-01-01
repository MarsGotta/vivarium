//! A GIF written again with only what draws it: its frames as they are, how long each stays and
//! whether it repeats. Comments, XMP, plain text, any other application's block and whatever
//! follows the end are left behind, without decoding a pixel.

/// The most frames a moving picture keeps; one with more goes out still.
const MAX_FRAMES: usize = 1000;

const EXTENSION: u8 = 0x21;
const IMAGE: u8 = 0x2c;
const END: u8 = 0x3b;
const CONTROL: u8 = 0xf9;
const APPLICATION: u8 = 0xff;
const REPEATS: [&[u8]; 2] = [b"NETSCAPE2.0", b"ANIMEXTS1.0"];

/// What is left to read of the file.
struct Reading<'a>(&'a [u8]);

impl<'a> Reading<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|taken| taken[0])
    }

    /// The sub-blocks up to the empty one that closes them.
    fn blocks(&mut self) -> Option<Vec<&'a [u8]>> {
        let mut blocks = Vec::new();
        loop {
            let length = usize::from(self.byte()?);
            if length == 0 {
                return Some(blocks);
            }
            blocks.push(self.take(length)?);
        }
    }
}

/// The bytes of the colour table a packed byte announces.
fn table(packed: u8) -> usize {
    if packed & 0x80 == 0 {
        0
    } else {
        3 << ((packed & 0x07) + 1)
    }
}

fn put(out: &mut Vec<u8>, blocks: &[&[u8]]) {
    for block in blocks {
        out.push(u8::try_from(block.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(block);
    }
    out.push(0);
}

/// The control of the next frame or the repeat of them all; any other extension is dropped.
fn extension(reading: &mut Reading, out: &mut Vec<u8>) -> Option<()> {
    let label = reading.byte()?;
    let blocks = reading.blocks()?;
    match (label, blocks.as_slice()) {
        (CONTROL, [control]) if control.len() == 4 => {
            out.extend_from_slice(&[EXTENSION, CONTROL]);
            put(out, &[control]);
        }
        (APPLICATION, [name, rest @ ..]) if REPEATS.contains(name) => {
            if let Some(times) = rest.iter().find(|block| block.len() == 3 && block[0] == 1) {
                out.extend_from_slice(&[EXTENSION, APPLICATION]);
                put(out, &[name, times]);
            }
        }
        _ => {}
    }
    Some(())
}

/// One frame, byte by byte as it was.
fn frame(reading: &mut Reading, out: &mut Vec<u8>) -> Option<()> {
    let place = reading.take(9)?;
    let colours = reading.take(table(place[8]))?;
    let code = reading.byte()?;
    let data = reading.blocks()?;
    out.push(IMAGE);
    out.extend_from_slice(place);
    out.extend_from_slice(colours);
    out.push(code);
    put(out, &data);
    Some(())
}

/// The GIF with nothing but what draws it, or nothing when it cannot be read whole or holds more
/// frames than a picture keeps.
pub(crate) fn drawn_only(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut reading = Reading(bytes);
    let header = reading.take(13)?;
    if !header.starts_with(b"GIF87a") && !header.starts_with(b"GIF89a") {
        return None;
    }
    let mut out = header.to_vec();
    out.extend_from_slice(reading.take(table(header[10]))?);
    let frames = body(&mut reading, &mut out)?;
    out.push(END);
    (frames > 0).then_some(out)
}

/// The blocks up to the end, and how many frames they hold.
fn body(reading: &mut Reading, out: &mut Vec<u8>) -> Option<usize> {
    let mut frames = 0;
    loop {
        match reading.byte()? {
            EXTENSION => extension(reading, out)?,
            IMAGE if frames < MAX_FRAMES => {
                frames += 1;
                frame(reading, out)?;
            }
            END => return Some(frames),
            _ => return None,
        }
    }
}
