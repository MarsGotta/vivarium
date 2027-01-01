// Plain TypeScript, no framework: how the name of someone is drawn.

/** The two letters a person's avatar shows: the first letters of the first and the last name. */
export function initials(name: string): string {
  const words = name.split(/\s+/).filter((word) => /\p{L}/u.test(word));
  const [first] = words;
  if (!first) return '';
  const last = words.length > 1 ? words[words.length - 1] ?? '' : '';
  return `${[...first][0] ?? ''}${[...last][0] ?? ''}`.toLocaleUpperCase('es');
}
