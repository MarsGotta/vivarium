// Plain TypeScript, no framework: how a label is cut when its row is short.

/** A label cut at its first «…» quotation: what comes before it, what it quotes and what follows. Null when it quotes nothing whole. */
export function quotedParts(label: string): { readonly before: string; readonly quoted: string; readonly after: string } | null {
  const open = label.indexOf('«');
  const close = open < 0 ? -1 : label.indexOf('»', open + 1);
  if (open < 0 || close < 0) return null;
  return { before: label.slice(0, open), quoted: label.slice(open + 1, close), after: label.slice(close + 1) };
}
