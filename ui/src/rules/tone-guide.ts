// Plain TypeScript, no framework: what the Tono's and the practice guide's Vista say of what the engine read (P19,
// DocTono, DocGuia). Every value comes from the text; nothing here guesses one.
import { es, fill } from '../copy/es';
import type { Block, GuideItemView, GuideSettledView, Run, ToneView, ViewDay } from '../engine/bindings';
import type { NewParagraph } from '../state/paragraph-host';
import { viewDay } from './document-views';

/** Where a dial's value puts its thumb and the end of its fill, as a percentage of the track. */
export function dialPercent(value: number, scale: number): number {
  if (scale <= 0) return 0;
  return Math.round((Math.min(Math.max(value, 0), scale) / scale) * 1000) / 10;
}

/** The value a pointer at `x` gives a dial whose track runs from `left` for `width`: the nearest whole step of its scale. */
export function dialAt(x: number, left: number, width: number, scale: number): number {
  if (width <= 0) return 0;
  const share = Math.min(Math.max((x - left) / width, 0), 1);
  return Math.round(share * scale);
}

/** The value one press of an arrow key gives a dial: from no value, its low end. */
export function dialStep(value: number | null, key: string, scale: number): number | null {
  const from = value ?? (key === 'ArrowLeft' || key === 'ArrowDown' ? 1 : -1);
  switch (key) {
    case 'ArrowRight':
    case 'ArrowUp':
      return Math.min(from + 1, scale);
    case 'ArrowLeft':
    case 'ArrowDown':
      return Math.max(from - 1, 0);
    case 'Home':
      return 0;
    case 'End':
      return scale;
    default:
      return null;
  }
}

/** The author's name as the Tono's layer of her voice says it: the first word of the space's name («Lía»). */
export function firstName(space: string): string {
  return space.trim().split(/\s+/)[0] ?? '';
}

function run(text: string, bold = false): Run {
  return { text, bold, italic: false, strike: false, code: false, link: null };
}

let fresh = 0;

function paragraph(runs: Run[]): Block {
  fresh += 1;
  return { kind: 'paragraph', id: `vista-${Date.now().toString(36)}-${fresh}`, runs };
}

/** «Añadir» of a dial the text does not have: a new paragraph after the dials, opening with the dial's name in bold. */
export function dialParagraph(tone: ToneView, name: string): NewParagraph {
  return { after: tone.dialsEnd, start: paragraph([run(`${name}.`, true), run(' ')]) };
}

/** «Añadir lo que te dicen»: a new paragraph where the guide's readers' words go, opening with the quote's first mark. */
export function quoteParagraph(after: string | null): NewParagraph {
  return { after, start: paragraph([run('«')]) };
}

/** «3 avisos» beside a «nunca» rule: how many findings Comprobar reports for it. */
export function foundLine(count: number): string {
  const forms = es.toneView.found;
  if (count === 0) return forms.zero;
  return count === 1 ? forms.one : fill(forms.many, { n: String(count) });
}

/** «Lo trabajaste en 6 de las últimas 9 partes», from the trace the practice log gives; null when it gives none. */
export function workedLine(trace: readonly boolean[] | null, short = false): string | null {
  if (!trace || trace.length === 0) return null;
  const n = String(trace.filter(Boolean).length);
  const of = String(trace.length);
  return fill(short ? es.guideView.workedShort : es.guideView.worked, { n, of });
}

/** The eyebrow of a thing practised now: «Ahora practicas · desde el 24 nov», or «También …» for the others. */
export function practisedSince(item: GuideItemView, first: boolean, year: number): string {
  const copy = es.guideView;
  if (!item.since) return first ? copy.now : copy.also;
  return fill(first ? copy.nowSince : copy.alsoSince, { day: viewDay(item.since, year) });
}

/** «oct – nov»: the months a settled thing was practised in, from what its marker says. */
export function settledRange(item: GuideSettledView): string {
  const month = (day: ViewDay): string => es.versions.shortMonths[day.month - 1] ?? '';
  if (item.from && item.to) {
    const [from, to] = [month(item.from), month(item.to)];
    return from === to ? from : `${from} – ${to}`;
  }
  return item.to ? month(item.to) : '';
}

/** «Asentado: sin avisos en las últimas partes», or «Asentado» when the text says nothing more. */
export function settledLine(item: GuideSettledView): string {
  const text = item.text.trim().replace(/\.$/, '');
  return text ? fill(es.guideView.settledWith, { text }) : es.guideView.settled;
}

/** An example as the head's card shows it: in quotes, unless it already is. */
export function quotedExample(text: string): string {
  const trimmed = text.trim();
  return /^[«“"]/.test(trimmed) ? trimmed : `«${trimmed}»`;
}
