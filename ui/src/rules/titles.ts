// Plain TypeScript, no framework: whether two titles say the same, whatever their case, accents and spacing.

function key(title: string): string {
  return title.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/\s+/g, ' ').trim();
}

/** Whether `heading` and `title` are the same words, compared without case or accents. */
export function sameTitle(heading: string | null, title: string): boolean {
  return heading !== null && key(heading) !== '' && key(heading) === key(title);
}
