// How the material is named on screen and how a quote of it points back at it.

import { es, fill } from '../../copy/es';
import type { CanonDocument, CanonLineView, CanonSceneView, MaterialUse } from '../../engine/bindings';

const copy = es.material;

/** Whether an id names a thing of the material, and not a transcript of the canon. */
export const isMaterial = (id: string): boolean => id.startsWith('material/');

/** The path of a document inside its work. */
export const pathOfDocument = (id: string): string => (isMaterial(id) ? id : `canon/${id}`);

/** The groups of the list, in their order, each with the things of its kinds. */
export function materialGroups(documents: readonly CanonDocument[]): { readonly label: string; readonly items: readonly CanonDocument[] }[] {
  const of = (...kinds: string[]): CanonDocument[] => documents.filter((item) => kinds.includes(item.kind ?? ''));
  return [
    { label: copy.interviews, items: of('interview', 'transcript') },
    { label: copy.documents, items: of('document', 'web') },
    { label: copy.images, items: of('image') },
  ].filter((group) => group.items.length);
}

const ICONS: Partial<Record<string, string>> = { interview: 'mic', transcript: 'audio-lines', document: 'file-text', web: 'link-2', image: 'image' };

/** The glyph a thing of the material is listed with. */
export const iconOf = (kind: string | null): string => ICONS[kind ?? ''] ?? 'audio-lines';

const pagesText = (count: number): string => (count === 1 ? copy.onePage : fill(copy.pages, { count: String(count) }));

/** «1 subrayado», «2 subrayados»; nothing when there is none. */
export function underlinedWords(count: number): string {
  if (!count) return '';
  return count === 1 ? copy.underlinedOne : fill(copy.underlined, { count: String(count) });
}

/** What the row of the list says beside the title. */
export function rowMeta(document: CanonDocument): string {
  if (document.kind === 'web') return copy.web;
  if (document.minutes) return fill(copy.minutes, { count: String(document.minutes) });
  if (document.pictures.length > 1) return String(document.pictures.length);
  return document.pages ? pagesText(document.pages) : '';
}

/** «4 dic»: the day a thing was added. */
export function shortDay(day: string): string {
  const date = new Date(`${day}T12:00:00`);
  return Number.isNaN(date.getTime()) ? day : new Intl.DateTimeFormat('es', { day: 'numeric', month: 'short' }).format(date).replace('.', '');
}

export function hostOf(origin: string): string {
  return URL.canParse(origin) ? new URL(origin).host : origin;
}

/** «añadida el 4 dic», as an interview or a picture is said; the others «añadido». */
function addedWords(document: CanonDocument): string {
  if (!document.added) return '';
  const feminine = document.kind === 'interview' || document.kind === 'image';
  return fill(feminine ? copy.addedInterview : copy.addedOther, { day: shortDay(document.added) });
}

const linesOf = (count: number): string => (count === 1 ? copy.oneLine : fill(copy.lines, { count: String(count) }));

/** «Entrevista · 12 min · 86 líneas · añadida el 4 dic», or a web page's day and place. */
export function headerOf(document: CanonDocument): string {
  if (document.kind === 'web') return fill(copy.keptOn, { day: shortDay(document.added ?? ''), host: hostOf(document.origin ?? '') });
  const spoken = document.kind === 'interview' || document.kind === 'transcript';
  const counted = (words: string, count: number | null): string => (count ? fill(words, { count: String(count) }) : '');
  return [
    copy.kinds[document.kind as keyof typeof copy.kinds],
    counted(copy.minutes, document.minutes),
    document.pages ? pagesText(document.pages) : '',
    spoken ? linesOf(document.lines) : '',
    document.pages === null ? underlinedWords(document.underlined.length) : '',
    addedWords(document),
  ].filter(Boolean).join(' · ');
}

/** What the source under a quote says: the title, and the time or the page the line is at. */
export function sourceWords(title: string, line: CanonLineView, scenes: readonly CanonSceneView[], paged: boolean): string {
  const scene = line.scene === null ? undefined : scenes[line.scene];
  const page = paged && scene ? fill(copy.page, { page: scene.title.replace(/^\D+/u, '') }) : '';
  return [title, line.time ?? page].filter(Boolean).join(' · ');
}

/** The link a text of the work writes to a line of a document: up to the work's folder and down again. */
export function linkFrom(branch: string, path: string, line: string): string {
  return `${'../'.repeat(branch.split('/').length - 1)}${path}#${line}`;
}

/** «1 cita», «2 datos», or both. */
export function usedWords(quotes: number, facts: number): string {
  const counted = (count: number, one: string, many: string): string => (count === 0 ? '' : count === 1 ? one : fill(many, { count: String(count) }));
  const first = counted(quotes, copy.quote, copy.quotes);
  const second = counted(facts, copy.fact, copy.facts);
  return first && second ? fill(copy.and, { first, second }) : first || second;
}

/** What the box that asks before removing says of what stays. */
export function staysWords(uses: readonly MaterialUse[], title: string): string {
  const quotes = uses.reduce((sum, use) => sum + use.quotes, 0);
  const facts = uses.reduce((sum, use) => sum + use.facts, 0);
  return fill(quotes + facts === 1 ? copy.removeStaysOne : copy.removeStays, { used: usedWords(quotes, facts), title });
}
