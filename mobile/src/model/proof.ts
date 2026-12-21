// Small pure helpers of the editor's proof run. The bridge hands Markdown over as bytes (see `crates/mobile/src/lib.rs`), so these
// work on bytes too: a JS string cannot be trusted to keep a leading byte order mark through the native string conversion.

/** The UTF-8 bytes of a string, exactly (a U+FEFF at the start is kept as EF BB BF). */
export function utf8Bytes(text: string): ArrayBuffer {
  const out: number[] = [];
  for (const char of text) {
    const code = char.codePointAt(0) ?? 0;
    if (code < 0x80) out.push(code);
    else if (code < 0x800) out.push(0xc0 | (code >> 6), 0x80 | (code & 63));
    else if (code < 0x10000) out.push(0xe0 | (code >> 12), 0x80 | ((code >> 6) & 63), 0x80 | (code & 63));
    else out.push(0xf0 | (code >> 18), 0x80 | ((code >> 12) & 63), 0x80 | ((code >> 6) & 63), 0x80 | (code & 63));
  }
  return Uint8Array.from(out).buffer;
}

/** Whether two byte buffers hold the same bytes. */
export function sameBytes(a: ArrayBuffer, b: ArrayBuffer): boolean {
  if (a.byteLength !== b.byteLength) return false;
  const x = new Uint8Array(a);
  const y = new Uint8Array(b);
  for (let at = 0; at < x.length; at += 1) if (x[at] !== y[at]) return false;
  return true;
}

/** One char per byte, so that ASCII separators can be searched without decoding the text. */
function binary(bytes: ArrayBuffer): string {
  let text = '';
  for (const byte of new Uint8Array(bytes)) text += String.fromCharCode(byte);
  return text;
}

/** The chunks of a file, split at blank lines, each as bytes-in-chars. */
function chunks(bytes: ArrayBuffer): string[] {
  return binary(bytes).split(/\r?\n\r?\n/);
}

/** The places of the chunks (split at blank lines) in which `after` differs from `before`; every chunk past the end counts. */
export function differingChunks(before: ArrayBuffer, after: ArrayBuffer): number[] {
  const a = chunks(before);
  const b = chunks(after);
  const places: number[] = [];
  for (let at = 0; at < Math.max(a.length, b.length); at += 1) if (a[at] !== b[at]) places.push(at);
  return places;
}

/** The text of one chunk of a file (UTF-8 decoded), or null when there is none there. */
export function chunkText(bytes: ArrayBuffer, at: number): string | null {
  const chunk = chunks(bytes)[at];
  if (chunk === undefined) return null;
  try {
    return decodeURIComponent(chunk.replace(/[^]/g, (char) => `%${char.charCodeAt(0).toString(16).padStart(2, '0')}`));
  } catch {
    return null;
  }
}
