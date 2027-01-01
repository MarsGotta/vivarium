import type { DocumentViewData, WhereWeAreView, WorkView } from '@engine/bindings';

import { readZoneFrom } from '@ui/rules/time';

import { dayAt, pinClock } from '../src/platform/clock';
import { dropAt, endOf, gapBefore, hideLabel, shownUnits, toOpen } from '../src/features/documents/outline/outline';
import { dialValueAt, guideModel, noteText, parseView, practiceName, toneModel, whereModel, zeedModel } from '../src/features/documents/docs';
import { unitOf } from '../src/features/library/library-model';
import guideJson from './payloads/doc-guide.json';
import outlineJson from './payloads/doc-outline-tidewater.json';
import toneJson from './payloads/doc-tone-tidewater.json';
import zeedJson from './payloads/doc-zeed-tidewater.json';
import whereJson from './payloads/where-docs.json';
import treeJson from './payloads/work-docs.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as the engine's own commands do on the Mac.
const read = (json: unknown): DocumentViewData => parseView(JSON.stringify(json));
const tree = JSON.parse(JSON.stringify(treeJson)) as WorkView;
const where = JSON.parse(JSON.stringify(whereJson)) as WhereWeAreView;

// Tuesday 15 December 2026 at 09:41 in Madrid, the day the boards draw.
const NOW = Date.UTC(2026, 11, 15, 8, 41) / 1000;
const SAVED = Date.UTC(2026, 9, 3, 12, 0) / 1000;

describe('the Semilla', () => {
  const data = read(zeedJson);
  if (data.view.kind !== 'zeed') throw new Error('not a Semilla');
  const model = zeedModel(data.view.zeed, SAVED, NOW);

  it('says the work in one sentence, with the roots it names, and the question', () => {
    expect(model.eyebrow).toBe('Temporada 2');
    expect(model.title).toBe('Tidewater');
    expect(model.premise.filter((segment) => segment.root).map((segment) => segment.text)).toEqual(['Nora', 'Iris']);
    expect(model.question).toBe('¿Leerá Iris las cartas de Nora?');
    expect(model.updated).toBe('Actualizada el 3 oct · la IA la lee antes de proponer nada');
  });

  it('draws the two people with what each wants and fears', () => {
    expect(model.people.map((person) => person.name)).toEqual(['Nora', 'Iris']);
    expect(model.people[0]?.role).toBe('la que guarda');
    expect(model.people[0]?.line).toBe('Quiere que nadie lea las cartas. Le cuesta mentir a Iris sin que se le note.');
    expect(model.swap).toBe('En la temporada 1 era al revés');
  });

  it('counts what was decided and keeps what is kept for the end as a card of its own', () => {
    expect(model.decisionsCount).toBe('5 decididas · 1 propuesta');
    expect(model.decisions.map((card) => card.kind)).toEqual(['decided', 'decided', 'keptForEnd', 'decided', 'decided', 'proposed']);
    const kept = model.decisions.find((card) => card.kind === 'keptForEnd');
    expect(kept?.foot).toBe('la IA no lo adelanta');
    expect(model.decisions[0]).toMatchObject({ title: 'Solo lo que ellas leen', foot: '3 oct' });
    expect(model.decisions.at(-1)?.kind).toBe('proposed');
  });

  it('leaves what it does not recognise under «Sin clasificar», as she wrote it', () => {
    expect(model.notes.map((note) => noteText(note).text)).toContain('Una nota que la vista no reconoce: el faro no se enciende en todo el episodio 4.');
  });
});

describe('the Tono', () => {
  const data = read(toneJson);
  if (data.view.kind !== 'tone') throw new Error('not a Tono');
  const model = toneModel(data.view.tone, 'Tidewater', 'Lía Montero', SAVED, NOW);

  it('names the three layers, the first being this work', () => {
    expect(model.layers.map((layer) => layer.title)).toEqual(['Esta obra', 'Tu voz', 'El oficio']);
    expect(model.layers[1]?.line).toBe('La de Lía en cualquier historia');
  });

  it('puts each dial where the text says, on its scale', () => {
    expect(model.dials.map((dial) => [dial.name, dial.value, dial.percent])).toEqual([
      ['Distancia', 2, 20],
      ['Lo dicho y lo callado', 8, 80],
      ['Ritmo', 6, 60],
      ['Humor', 3, 30],
    ]);
    expect(model.dials[0]?.text).toBe('Pegada a quien mira. Nunca sabe más que el personaje.');
  });

  it('gives the value a touch makes: the nearest step of the scale, never outside it', () => {
    expect(dialValueAt(0, 200, 10)).toBe(0);
    expect(dialValueAt(100, 200, 10)).toBe(5);
    expect(dialValueAt(139, 200, 10)).toBe(7);
    expect(dialValueAt(-40, 200, 10)).toBe(0);
    expect(dialValueAt(400, 200, 10)).toBe(10);
  });

  it('says how each head narrates, with its example as written, and what Comprobar finds of each «nunca»', () => {
    expect(model.heads.map((head) => head.name)).toEqual(['Iris', 'Nora', 'Tomás', 'Marta']);
    expect(model.heads[1]?.example).toBe('Abrió. Cerró. Volvió a abrir.');
    expect(model.never?.map((rule) => rule.found)).toEqual(['1 aviso', null, '1 aviso']);
    expect(model.yes?.map((rule) => rule.found)).toEqual([null, null, null]);
  });
});

it('names each person by the same two letters as the Mac: of the whole name, the first word and the last', () => {
  const zeed = read(zeedJson).view;
  const tone = read(toneJson).view;
  if (zeed.kind !== 'zeed' || tone.kind !== 'tone') throw new Error('other views');
  const people = zeed.zeed.people.map((person, at) => ({ ...person, name: ['Marta del Faro', 'Iris'][at] ?? person.name }));
  expect(zeedModel({ ...zeed.zeed, people }, SAVED, NOW).people.map((person) => person.initials)).toEqual(['MF', 'I']);
  const heads = [{ ...tone.tone.heads[0]!, name: 'Nora', fullName: 'Nora Vance' }];
  expect(toneModel({ ...tone.tone, heads }, 'Tidewater', 'Lía Montero', SAVED, NOW).heads).toEqual([expect.objectContaining({ name: 'Nora', initials: 'NV' })]);
});

describe('the Guía de práctica', () => {
  const data = read(guideJson);
  if (data.view.kind !== 'guide') throw new Error('not a guide');
  const model = guideModel(data.view.guide, 'Lía Montero', SAVED, NOW);

  it('says what she practises now, with the examples and how many of the last parts name it', () => {
    expect(model.space).toBe('Lía Montero · para todas tus obras');
    expect(model.main).toMatchObject({ eyebrow: 'Ahora practicas · desde el 5 oct', title: 'Subtexto en el diálogo', not: '—Estoy molesta porque llegaste tarde.' });
    expect(model.main?.worked).toBe('Lo trabajaste en 6 de las últimas 9 partes');
    expect(model.also[0]?.workedShort).toBe('3 de 9');
  });

  it('lists the checks with their state and what is already hers with its months', () => {
    expect(model.checklist?.items.map((item) => item.checked)).toEqual([true, false, false, false]);
    expect(model.settled.map((item) => [item.title, item.range])).toEqual([
      ['Una sola cabeza por parte', 'oct – nov'],
      ['Fechas y horas que no se contradicen', 'sep – oct'],
    ]);
    expect(model.quote?.who).toBe('Una lectora, sobre 4 (I) · 7 oct');
  });

  it('keeps the capital of a root of the work at the start of what settled', () => {
    if (data.view.kind !== 'guide') throw new Error('not a guide');
    const settled = [{ ...data.view.guide.settled[0]!, text: 'Iris ya no lo explica.' }];
    expect(guideModel({ ...data.view.guide, settled }, 'Lía Montero', SAVED, NOW, ['Iris Calloway']).settled[0]?.line).toBe('Asentado: Iris ya no lo explica');
  });
});

describe('the year of a view', () => {
  afterEach(() => readZoneFrom(null));

  it('is the one on her calendar on New Year’s Eve, not UTC’s', () => {
    // The days of both texts, said with their year.
    const dated = (json: unknown) => parseView(JSON.stringify(json).replaceAll('"year":null', '"year":2026'));
    const zeed = dated(zeedJson);
    const guide = dated(guideJson);
    if (zeed.view.kind !== 'zeed' || guide.view.kind !== 'guide') throw new Error('not the views');
    // Half past midnight on 1 January 2027 in Madrid, still 2026 in UTC.
    const midnight = Date.UTC(2026, 11, 31, 23, 30) / 1000;
    readZoneFrom(() => 3600);
    expect(zeedModel(zeed.view.zeed, SAVED, midnight).decisions[0]?.foot).toBe('3 oct 2026');
    expect(guideModel(guide.view.guide, 'Lía Montero', SAVED, midnight).main?.eyebrow).toBe('Ahora practicas · desde el 5 oct 2026');
    readZoneFrom(() => -5 * 3600);
    expect(zeedModel(zeed.view.zeed, SAVED, midnight).decisions[0]?.foot).toBe('3 oct');
  });
});

// The redesigned Escaleta (P19, boards iPhoneEscaleta and iPadEscaleta) reads the engine's view directly: what is tested here is what
// the phone adds to the desktop's rules.
describe('the Escaleta', () => {
  const data = read(outlineJson);
  if (data.view.kind !== 'outline' || !data.view.outline) throw new Error('not an Escaleta');
  const outline = data.view.outline;
  const here = outline.stations[outline.here ?? 0];
  if (!here) throw new Error('no station in progress');

  it('says how to open a station and how much is published, in the kit’s words', () => {
    expect(toOpen(outline)).toBe('Toca un episodio para ver sus partes. 7 de 14, publicadas.');
  });

  it('adds between the eve and the first part into the chapter of that part, as the Mac does', () => {
    const units = [
      { id: 'eve', eve: true, group: null, state: 'toWrite' },
      { id: 'part', eve: false, group: 0, state: 'draft' },
    ];
    const station = { id: 'episode', groups: [{ id: 'first' }, { id: 'last' }], units } as unknown as Parameters<typeof gapBefore>[0];
    expect(gapBefore(station, 1)).toEqual({ parent: 'first', before: 'part' });
  });

  it('puts a «+» only before what is not published, in the group the desktop would', () => {
    const gaps = here.units.map((_unit, at) => gapBefore(here, at));
    expect(gaps[0]).toBeNull();
    expect(gaps[1]).toEqual({ parent: here.groups[0]?.id, before: here.units[1]?.id });
    expect(endOf(here)).toBe(here.groups.at(-1)?.id);
    const published = outline.stations[0];
    expect(published?.units.map((_unit, at) => gapBefore(published, at)).every((gap) => gap === null)).toBe(true);
  });

  it('hides what is published from the board when asked, and names the choice by the kit’s gender', () => {
    expect(hideLabel(outline)).toBe('Ocultar publicadas');
    expect(shownUnits(outline.stations[0] as (typeof outline.stations)[number], true)).toEqual([]);
  });

  it('lets go of a card before or after the one under the finger, or at the end of a column', () => {
    const cards = [{ id: 'a', x: 0, y: 0, width: 100, height: 40 }, { id: 'b', x: 0, y: 50, width: 100, height: 40 }];
    const columns = [{ id: 'chapter', x: 0, y: 0, width: 100, height: 400 }];
    expect(dropAt(10, 55, 'a', cards, columns)).toEqual({ kind: 'before', target: 'b' });
    expect(dropAt(10, 85, 'a', cards, columns)).toEqual({ kind: 'after', target: 'b' });
    expect(dropAt(10, 200, 'a', cards, columns)).toEqual({ kind: 'into', target: 'chapter' });
    expect(dropAt(10, 10, 'a', cards, columns)).toBeNull();
    expect(dropAt(500, 10, 'a', cards, columns)).toBeNull();
  });
});

describe('Dónde estamos', () => {
  pinClock('2026-12-15T09:41:00+01:00');
  const model = whereModel(where, unitOf(tree) ?? undefined, 'Tidewater', (place) => place.short);
  afterAll(() => pinClock(null));

  it('counts what is approved in the month, and names the whole work, when it comes out together', () => {
    const view = { ...where, together: true, season: where.season && { ...where.season, whole: 'La obra', published: 7, total: 14 }, week: { parts: 3, days: 30 } };
    const whole = whereModel(view as typeof where, unitOf(tree) ?? undefined, 'Tidewater', (place) => place.short);
    expect(whole.together).toBe(true);
    expect(whole.season?.tally).toMatch(/^7 de 14 \S+ aprobad[ao]s · 3 este mes$/);
  });

  it('names the day and the part that is next, with its words against the usual length', () => {
    expect(model.heading).toBe('Martes 15 de diciembre');
    expect(model.headingShort).toBe('Martes 15');
    expect(model.today?.title).toBe('5 (I) · Iris');
    expect(model.today?.prepare).toBe('Preparar la parte');
  });

  it('draws the week of the plan on the author’s clock and says the buffer calmly', () => {
    expect(model.plan?.days.find((day) => day.state === 'hoy')?.day).toBe(15);
    expect(model.plan?.buffer).toBe('Sin colchón: vas al día');
    expect(model.plan?.bufferShort).toBe('sin colchón');
    expect(dayAt(NOW, 3600)).toBe('2026-12-15');
  });

  it('lists what is pending, each with what it is about, and the note she left', () => {
    expect(model.pending.decisions).toMatchObject({ count: 1, title: 'Decisiones por llevar al texto' });
    expect(model.pending.threads).toMatchObject({ count: 4, title: 'Hilos que se abrieron' });
    expect(model.pending.practice?.short).toBe('Subtexto');
    expect(model.note).toEqual({ text: 'Falta decidir si Marta ya sabe lo de las cartas.', when: '· tu nota al cerrar ayer' });
  });

  it('takes the first word of what she practises for the row of the iPhone', () => {
    expect(practiceName('**Subtexto en el diálogo (desde el 5 de octubre).** Que no digan.')).toBe('Subtexto');
  });
});

it('E149 · the Semilla of a work that is no narrative asks what a reader takes away, and who it is for, with what they know first', () => {
  const zeed = {
    label: null, title: null, premise: [], question: { text: 'Un pan suyo.', answered: null }, peopleHeading: null, swap: null, decisions: [], notes: [],
    people: [{ blockId: 'b1', name: 'Quien nunca ha amasado', role: null, thread: 'a', wants: { label: 'Necesita', text: 'Una receta' }, fears: { label: 'Ya sabe', text: 'Encender el horno' } }],
    links: { outline: null, tone: null, people: 0, peopleLabel: null, peopleRoot: null, peopleIcon: null, watchesDecisions: false },
  };
  const model = zeedModel(zeed as never, 0, 0, { title: 'Pan de casa' });
  expect([model.eyebrow, model.title, model.peopleHeading, model.free]).toEqual(['De qué va', 'Pan de casa', 'Para quién', true]);
  expect(model.people[0]?.line).toBe('Ya sabe encender el horno Necesita una receta');
});
