// Plain TypeScript, no framework: what is said before a part is marked as published, on both apps (Publicar).
import { es, fill } from '../../copy/es';
import type { LastReading } from '../../engine/bindings';
import { countLine } from '../language/norm';
import { joinWith } from '../phrases';
import { changedLine, type OpenComments } from '../review/review';

/** How many facts are named before it says how many more there are. */
const MOST_FACTS = 3;

/** «Unos 6 minutos de lectura». */
export function readingLine(minutes: number): string {
  return minutes === 1 ? es.publish.oneMinute : fill(es.publish.reading, { minutes: String(minutes) });
}

/** The facts that leave the part and turn firm with it; null when there are none. */
export function factsLine(facts: readonly string[]): string | null {
  if (facts.length === 0) return null;
  const shown = facts.slice(0, MOST_FACTS);
  const more = facts.length > shown.length ? [fill(es.publish.moreFacts, { count: String(facts.length - shown.length) })] : [];
  return fill(facts.length === 1 ? es.publish.oneFact : es.publish.facts, { count: String(facts.length), list: [...shown, ...more].join('; ') });
}

/** «1 falta y 1 comentario de historia»: what «Revisar» would show; null when nothing is left. */
export function openLine({ misspelled, slips }: { readonly misspelled: number; readonly slips: number }, comments: readonly OpenComments[]): string | null {
  const words = [
    ...(misspelled ? [countLine(misspelled, es.norm.misspelled)] : []),
    ...(slips ? [countLine(slips, es.norm.slips)] : []),
    ...comments.map((group) => {
      const says = group.own ? es.publish.openOwn : es.publish.openComments;
      return fill(group.count === 1 ? says.one : says.many, { n: String(group.count), label: group.label.toLowerCase() });
    }),
  ];
  return words.length ? fill(es.publish.open, { list: joinWith(words, es.review.and) }) : null;
}

/** «Has cambiado 2 párrafos desde la última lectura. No impide publicar.» */
export function sinceLine(last: LastReading | null): string {
  return [changedLine(last), es.publish.notBlocking].filter(Boolean).join(' ');
}
