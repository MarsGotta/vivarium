import type { Preparation } from '@engine/bindings';

import { metaLine, parsePart, prepareLine, saveStateWord, type PartRecord , metaParts } from '../src/features/writing/part';

const record = (over: Partial<PartRecord> = {}): PartRecord => ({
  id: 'branches/ep1/ch-08-nora/part-3.md',
  label: 'Parte (III)',
  reference: 'la parte (III)',
  gender: 'feminine',
  parent: '8 · Nora',
  status: 'draft',
  locked: false,
  blocksJson: '[]',
  words: 1240,
  verse: false,
  readingMinutes: 6,
  revision: 'r',
  modifiedAt: 1,
  preparationJson: undefined,
  catalogueJson: undefined,
  ...over,
});

describe('the line under the part\'s title', () => {
  const line = (over: Partial<PartRecord>, planned: string | null = null) => metaLine({ part: parsePart(record(over)), minutes: 6, planned });

  it('says the state, how long it reads, who narrates and the planned day, as the Mac\'s header does', () => {
    expect(line({ narrator: 'Nora' }, '2026-12-11')).toBe('Borrador · 6 min de lectura · Narra Nora · Prevista vie 11 dic');
  });

  it('leaves out who narrates and the planned day when the work has none, and never says a number of words', () => {
    expect(line({})).toBe('Borrador · 6 min de lectura');
    expect(line({ status: 'none' })).toBe('6 min de lectura');
    expect(line({})).not.toMatch(/palabra/);
  });

  it('agrees the state with the level\'s noun, and says the day a published part came out', () => {
    expect(line({ status: 'approved', gender: 'masculine' })).toBe('Aprobado · 6 min de lectura');
    expect(line({ status: 'published', narrator: 'Nora', publishedOn: '2026-12-13' }, '2026-12-11')).toBe('Publicada · 13 dic · 6 min de lectura');
  });

  it('says the desktop\'s two save states', () => {
    expect(saveStateWord('saved')).toBe('Guardado');
    expect(saveStateWord('unsaved')).toBe('Sin guardar');
  });
});

describe('opening a part', () => {
  it('reads the engine\'s payloads and ignores a state it does not know', () => {
    const part = parsePart(record({ status: 'odd', blocksJson: '[{"kind":"fixed","id":"b0","text":"x","reason":"html"}]' }));
    expect(part.status).toBe('none');
    expect(part.parent).toBe('8 · Nora');
    expect(part.blocks).toHaveLength(1);
    expect(parsePart(record({ parent: undefined })).parent).toBeNull();
  });
});

describe('the Preparar line', () => {
  const context: Preparation = {
    plan: 'La cena en el faro. Nora no cuenta nada.',
    part_item: 'La cena en el faro, con subtexto en cada réplica.',
    plan_label: 'Plan del episodio',
    roots: [],
    practice: null,
    practice_now: 'Practicar subtexto.',
    moves_unread: false,
  };

  it('folds the plan, who comes out and what to practise into one line', () => {
    const line = prepareLine(parsePart(record({ preparationJson: JSON.stringify(context) })), [], true);
    expect(line).toBe('La cena en el faro · Practicar practicar subtexto');
  });

  it('names the plan in the line of a part with nothing to say while the work keeps plans, as the Mac does', () => {
    const bare = parsePart(record({ preparationJson: JSON.stringify({ ...context, plan: null, part_item: null, practice: null, practice_now: null, roots: [] }) }));
    expect(prepareLine(bare, [], true)).toBe('Plan, quién sale y qué practicar');
    expect(prepareLine(bare, [], false)).toBe('Quién sale y qué practicar');
  });

  it('draws nothing when the engine has no context or the part is no longer being written', () => {
    expect(prepareLine(parsePart(record()), [], true)).toBeNull();
    expect(prepareLine(parsePart(record({ status: 'published', preparationJson: JSON.stringify(context) })), [], true)).toBeNull();
  });
});

describe('the sentence cutter Hermes lacks', () => {
  it('cuts the plan into sentences when the engine has no Intl.Segmenter', () => {
    const intl = Intl as unknown as { Segmenter?: unknown };
    const real = intl.Segmenter;
    intl.Segmenter = undefined;
    try {
      jest.isolateModules(() => {
        require('../src/platform/segmenter');
        const { firstSentences } = require('@ui/rules/documents/preparation') as typeof import('@ui/rules/documents/preparation');
        expect(intl.Segmenter).not.toBe(real);
        expect(firstSentences('La cena en el faro. Nora no cuenta nada. Clara espera.', 2)).toBe('La cena en el faro. Nora no cuenta nada.');
        expect(firstSentences('Sin punto final', 1)).toBe('Sin punto final');
      });
    } finally {
      intl.Segmenter = real;
    }
  });
});

describe('the line under a title', () => {
  it('E153 · gives the number that places a text on its own, and not the one of a chapter', () => {
    const part = { status: 'draft', gender: 'masculine', narrator: null, publishedOn: null } as const;
    expect(metaParts({ part, minutes: 4, planned: null, number: '3.2' })).toEqual({ state: 'Borrador', line: '4 min de lectura · 3.2' });
    expect(metaParts({ part, minutes: 4, planned: null, number: '8 (III)' }).line).toBe('4 min de lectura');
  });
});
