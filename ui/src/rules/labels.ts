// Plain TypeScript, no framework: how a label is cut when its row is short.

/** A label cut at its first «…» quotation: what comes before it, what it quotes and what follows. Null when it quotes nothing whole. */
export function quotedParts(label: string): { readonly before: string; readonly quoted: string; readonly after: string } | null {
  const open = label.indexOf('«');
  const close = open < 0 ? -1 : label.indexOf('»', open + 1);
  if (open < 0 || close < 0) return null;
  return { before: label.slice(0, open), quoted: label.slice(open + 1, close), after: label.slice(close + 1) };
}

/** The longest start of `text` that, closed with «…», fits `room`: it never ends in a space («las…», not «las …»). */
export function cutToFit(text: string, room: number, measure: (text: string) => number): string {
  if (measure(text) <= room) return text;
  let low = 0;
  let high = text.length;
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (measure(`${text.slice(0, middle).trimEnd()}…`) <= room) low = middle;
    else high = middle - 1;
  }
  return `${text.slice(0, low).trimEnd()}…`;
}

/** How a label is shown in `room`: cut once, at its end; with a quotation, what follows it goes first, then the quoted words. */
export function fitLabel(label: string, room: number, measure: (text: string) => number): { readonly before: string; readonly quoted: string; readonly after: string; readonly marks: boolean } {
  const parts = quotedParts(label);
  if (!parts) return { before: cutToFit(label, room, measure), quoted: '', after: '', marks: false };
  const head = measure(`${parts.before}«`) + measure('»');
  const after = cutToFit(parts.after, room - head - measure(parts.quoted), measure);
  const left = room - head - measure(after === parts.after ? parts.after : after);
  const quoted = cutToFit(parts.quoted, left, measure);
  return { before: parts.before, quoted, after: quoted === parts.quoted ? after : '', marks: true };
}
