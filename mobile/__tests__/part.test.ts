import type { Preparation } from '@engine/bindings';

import { metaLine, minutesLine, parsePart, prepareLine, saveStateWord, thousands, wordsLine, type PartRecord } from '../src/model/part';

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
  readingMinutes: 6,
  revision: 'r',
  modifiedAt: 1,
  preparationJson: undefined,
  catalogueJson: undefined,
  ...over,
});

describe('the line under the part\'s title', () => {
  it('says the state, the words and how long it reads, as the board draws it', () => {
    expect(metaLine('draft', 1240, 6)).toBe('Borrador · 1.240 palabras · unos 6 min');
    expect(metaLine('published', 12, 1)).toBe('Publicada · 12 palabras · 1 min');
    expect(metaLine('none', 1, 1)).toBe('1 palabra · 1 min');
  });

  it('puts the Spanish dot from a thousand on', () => {
    expect([0, 999, 1000, 1240, 12345, 1234567].map(thousands)).toEqual(['0', '999', '1.000', '1.240', '12.345', '1.234.567']);
    expect(wordsLine(1000)).toBe('1.000 palabras');
    expect(minutesLine(0)).toBe('1 min');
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
    const line = prepareLine(parsePart(record({ preparationJson: JSON.stringify(context) })), []);
    expect(line).toBe('La cena en el faro · Practicar practicar subtexto');
  });

  it('draws nothing when the engine has no context or the part is no longer being written', () => {
    expect(prepareLine(parsePart(record()), [])).toBeNull();
    expect(prepareLine(parsePart(record({ status: 'published', preparationJson: JSON.stringify(context) })), [])).toBeNull();
  });
});

describe('the sentence cutter Hermes lacks', () => {
  it('cuts the plan into sentences when the engine has no Intl.Segmenter', () => {
    const intl = Intl as unknown as { Segmenter?: unknown };
    const real = intl.Segmenter;
    intl.Segmenter = undefined;
    try {
      jest.isolateModules(() => {
        require('../src/lib/segmenter');
        const { firstSentences } = require('@ui/rules/preparation') as typeof import('@ui/rules/preparation');
        expect(intl.Segmenter).not.toBe(real);
        expect(firstSentences('La cena en el faro. Nora no cuenta nada. Clara espera.', 2)).toBe('La cena en el faro. Nora no cuenta nada.');
        expect(firstSentences('Sin punto final', 1)).toBe('Sin punto final');
      });
    } finally {
      intl.Segmenter = real;
    }
  });
});
