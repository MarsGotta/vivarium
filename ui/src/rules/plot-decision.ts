/**
 * The entry a plot decision card writes when the author accepts it on `day`: the card's text with the line that marks
 * her acceptance at the end of its header, as the engine adds it. A text that already says who confirmed it, or has no
 * header, is written as it is.
 */
export function acceptedEntry(text: string, day: string): string {
  if (!text.startsWith('---\n')) return text;
  const end = text.indexOf('\n---\n', 3);
  if (end < 0 || /\nverified:/.test(text.slice(0, end))) return text;
  return `${text.slice(0, end)}\nverified: { by: "human:author", at: "${day}" }${text.slice(end)}`;
}

/** The day the engine stamps an acceptance with: its clock's calendar day, in UTC. */
export function stampDay(now: Date): string {
  return now.toISOString().slice(0, 10);
}
