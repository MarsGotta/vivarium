/** Keep the common lead-in readable while retaining the exact changed bytes. */
export function closeDiff(quote: string, replacement: string): { lead: string; removed: string; added: string } {
  if (replacement.startsWith(quote)) {
    return { lead: quote, removed: '', added: replacement.slice(quote.length) };
  }
  let shared = 0;
  while (shared < quote.length && quote[shared] === replacement[shared]) shared++;
  const leadIn = quote.slice(0, shared);
  const end = Math.max(leadIn.lastIndexOf('; '), leadIn.lastIndexOf('. '), leadIn.lastIndexOf('\n'));
  const boundary = end < 0 ? 0 : end + (leadIn[end] === '\n' ? 1 : 2);
  return { lead: quote.slice(0, boundary), removed: quote.slice(boundary), added: replacement.slice(boundary) };
}

/**
 * What she left in a proposal's field, when it is her wording. Differing from what was proposed only in the line breaks is not:
 * a text field gives back bare newlines for the ones it was given.
 */
export function herWords(left: string, proposed: string): string | null {
  const bare = (text: string): string => text.replace(/\r\n?/g, '\n');
  return bare(left) === bare(proposed) ? null : left;
}
