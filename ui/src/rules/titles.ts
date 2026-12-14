// Plain TypeScript, no framework: whether two titles say the same, whatever their case, accents and spacing.

function key(title: string): string {
  return title.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/\s+/g, ' ').trim();
}

/** Whether `heading` and `title` are the same words, compared without case or accents. */
export function sameTitle(heading: string | null, title: string): boolean {
  return heading !== null && key(heading) !== '' && key(heading) === key(title);
}

/**
 * Whether a document's first heading repeats the title its template already shows: the same words («Escaleta»), or the title
 * followed by more («Tono de «Mírame otra vez»» under «Tono»).
 */
export function repeatsTitle(heading: string | null, title: string): boolean {
  return heading !== null && key(title) !== '' && (key(heading) === key(title) || key(heading).startsWith(`${key(title)} `));
}
