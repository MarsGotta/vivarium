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

/** Reapply the source separators lost by the textarea's newline normalization. */
export function restoreLineEndings(source: string, edited: string): string {
  if (!source.includes('\r')) return edited;
  const endings = source.match(/\r\n?|\n/g) ?? [];
  const normalized = source.replace(/\r\n?/g, '\n');
  let start = 0;
  while (start < normalized.length && normalized[start] === edited[start]) start++;
  let oldEnd = normalized.length;
  let newEnd = edited.length;
  while (oldEnd > start && newEnd > start && normalized[oldEnd - 1] === edited[newEnd - 1]) {
    oldEnd--;
    newEnd--;
  }
  const first = newlineCount(normalized.slice(0, start));
  const last = first + newlineCount(normalized.slice(start, oldEnd));
  let changed = first;
  let suffix = last;
  let prefix = 0;
  return edited.replace(/\n/g, (_line: string, offset: number) => {
    if (offset < start) return endings[prefix++];
    if (offset >= newEnd) return endings[suffix++];
    return endings[Math.min(changed++, last - 1)] ?? endings[first];
  });
}

function newlineCount(text: string): number {
  return text.match(/\n/g)?.length ?? 0;
}
