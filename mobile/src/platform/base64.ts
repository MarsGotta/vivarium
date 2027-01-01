// Bytes to text and back for the Keychain, which keeps strings. Plain, because Hermes' own `btoa` takes only Latin-1 strings.
const ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';

export function toBase64(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let out = '';
  for (let at = 0; at < bytes.length; at += 3) {
    const [a = 0, b = 0, c = 0] = [bytes[at], bytes[at + 1], bytes[at + 2]];
    const word = (a << 16) | (b << 8) | c;
    out += ALPHABET[(word >> 18) & 63] + ALPHABET[(word >> 12) & 63];
    out += at + 1 < bytes.length ? ALPHABET[(word >> 6) & 63] : '=';
    out += at + 2 < bytes.length ? ALPHABET[word & 63] : '=';
  }
  return out;
}

export function fromBase64(text: string): ArrayBuffer {
  const clean = text.replace(/=+$/, '');
  const bytes = new Uint8Array(Math.floor((clean.length * 3) / 4));
  let at = 0;
  for (let index = 0; index < clean.length; index += 4) {
    let word = 0;
    let count = 0;
    for (let offset = 0; offset < 4 && index + offset < clean.length; offset += 1) {
      word = (word << 6) | ALPHABET.indexOf(clean.charAt(index + offset));
      count += 1;
    }
    word <<= 6 * (4 - count);
    for (let byte = 0; byte < count - 1; byte += 1) {
      bytes[at] = (word >> (16 - 8 * byte)) & 255;
      at += 1;
    }
  }
  return bytes.buffer.slice(0, at) as ArrayBuffer;
}
