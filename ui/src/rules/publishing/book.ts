// The words of «Publicar la obra…» that depend on the counts and on what the work calls its texts.
import { bookCopy } from '../../copy/book';
import { es, fill } from '../../copy/es';
import { leftWords, publishWords } from '../phrases';
import type { BookReceipt, BookSummary, ErrorCode } from '../../engine/bindings';

export function countedLine(summary: BookSummary): string {
  const feminine = summary.gender === 'feminine';
  const form = summary.installments
    ? feminine ? bookCopy.publishedFeminine : bookCopy.published
    : feminine ? bookCopy.approvedFeminine : bookCopy.approved;
  return fill(form, { done: String(summary.done), total: String(summary.total), plural: summary.plural });
}

const named = (summary: BookSummary, count: number): string => (count === 1 ? summary.noun : summary.plural);

export function onlyHint(summary: BookSummary): string {
  return fill(bookCopy.onlyHint, { count: String(summary.done), noun: named(summary, summary.done) });
}

export function everythingHint(summary: BookSummary): string {
  const { written, drafts } = summary;
  return fill(bookCopy.everythingHint, { count: String(written), noun: named(summary, written), drafts: String(drafts) });
}

const counted = (count: number, one: string, many: string): string => (count === 1 ? one : fill(many, { count: String(count) }));

export function staysLine(summary: BookSummary): string {
  return fill(bookCopy.stays, {
    comments: counted(summary.comments, bookCopy.comment, bookCopy.comments),
    blocks: counted(summary.onlyMe, bookCopy.onlyMe, bookCopy.onlyMes),
  });
}

export function changedLine(summary: BookSummary): string | null {
  const count = summary.changed.length;
  if (count === 0) return null;
  return fill(count === 1 ? bookCopy.changedOne : bookCopy.changed, { count: String(count), noun: summary.noun, plural: summary.plural });
}

/** The check for what can be left out all at once, and what there is of it: «2 tablas y 4 imágenes». */
export function asideOf({ tables, pictures, charts }: BookSummary): { label: string; count: string } | null {
  const counts = [{ kind: 'table', count: tables }, { kind: 'image', count: pictures }, { kind: 'chart', count: charts }] as const;
  const held = counts.filter(({ count }) => count > 0);
  if (held.length === 0) return null;
  const onlyTables = pictures === 0 && charts === 0;
  return { label: onlyTables ? bookCopy.tables : bookCopy.drawn, count: onlyTables ? String(tables) : leftWords([...held]) };
}

/** What to say of the files that could not be saved: which, why, and which one is there. */
export function failureOf(receipt: BookReceipt): { heading: string; why: string; kept: string | null } | null {
  const [first] = receipt.failed;
  if (!first) return null;
  const single = first.name.endsWith('.pdf') ? bookCopy.failedPdf : bookCopy.failedHtml;
  const kept = receipt.files[0];
  return {
    heading: receipt.failed.length > 1 ? bookCopy.failedBoth : single,
    why: bookCopy.why[first.why],
    kept: kept ? fill(bookCopy.otherSaved, { name: kept, folder: receipt.folder ?? '' }) : null,
  };
}

const REFUSALS: Partial<Record<ErrorCode, string>> = { externalEditConflict: es.publish.outside, saveFailed: es.publish.failed };

/** Why the work was not marked as published, in the words the publishing of one text says the same with. */
export function markRefused(code: ErrorCode | null, recordUnread: boolean): string {
  if (recordUnread) return bookCopy.markUnreadRecord;
  return publishWords({ label: bookCopy.work, level: { gender: 'feminine' } }, (code && REFUSALS[code]) || es.publish.unread);
}
