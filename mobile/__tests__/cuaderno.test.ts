import type { HealthFinding, Notebook, RetiredPlace, WorkView } from '@engine/bindings';

import { calendarOf, readZoneFrom } from '@ui/rules/time';

import { dayAt, nowSeconds, pinClock, today, zoneSeconds } from '../src/platform/clock';
import { dayMonth, decisionCount, decisionRows, decisionTabs, filterDecisions, placesOf } from '../src/features/notebook/cuaderno-model';
import { healthMeta, healthRows, healthTitle } from '../src/features/story/health-model';
import { exampleMeta, gapCards, logRows, parseVoice, passageMeta, traitLine, traitName } from '../src/features/voice/voice-model';
import healthJson from './payloads/health-tidewater.json';
import notebookJson from './payloads/notebook-tidewater.json';
import retiredJson from './payloads/retired-tidewater.json';
import voiceJson from './payloads/voice.json';
import treeJson from './payloads/work-notebook.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as the engine's own commands do on the Mac.
const tree = JSON.parse(JSON.stringify(treeJson)) as WorkView;
const book = JSON.parse(JSON.stringify(notebookJson)) as Notebook;
const retired = JSON.parse(JSON.stringify(retiredJson)) as RetiredPlace[];
const findings = JSON.parse(JSON.stringify(healthJson)) as HealthFinding[];
const voice = parseVoice(JSON.stringify(voiceJson));

describe('the author’s clock', () => {
  afterEach(() => pinClock(null));

  it('pins «hoy» to the day a board draws, in her own offset', () => {
    pinClock('2026-12-15T09:41:00+01:00');
    expect(nowSeconds()).toBe(Date.parse('2026-12-15T08:41:00Z') / 1000);
    expect(zoneSeconds()).toBe(3600);
    expect(today()).toBe('2026-12-15');
    // Late at night in her zone is still her day, not the UTC one.
    expect(dayAt(Date.parse('2026-12-15T23:30:00Z') / 1000, 3600)).toBe('2026-12-16');
  });

  it('reads the device when nothing is pinned or the text is not a moment', () => {
    pinClock('mañana');
    expect(Math.abs(nowSeconds() - Date.now() / 1000)).toBeLessThan(2);
  });

});

describe('the author’s time zone, asked of the device', () => {
  const at = (iso: string) => jest.useFakeTimers({ now: Date.parse(iso) });
  afterEach(() => {
    readZoneFrom(null);
    jest.useRealTimers();
  });

  it('is JavaScript’s own before the bridge says it', () => {
    at('2026-12-11T23:30:00Z');
    expect(zoneSeconds()).toBe(-new Date().getTimezoneOffset() * 60);
    expect(today()).toBe(dayAt(nowSeconds(), zoneSeconds()));
    expect(nowSeconds() * 1000).toBe(Date.now());
  });

  it('is the one she is in now when she travels with the app open', () => {
    at('2026-12-11T23:30:00Z');
    let zone = 3600;
    readZoneFrom(() => zone);
    expect(today()).toBe('2026-12-12');
    zone = -5 * 3600;
    expect(today()).toBe('2026-12-11');
    expect(calendarOf(nowSeconds()).day).toBe(11);
  });

  it('is the one of each moment when summer time starts', () => {
    // Madrid, on 28 March 2027 at 01:00 UTC.
    const starts = Date.parse('2027-03-28T01:00:00Z') / 1000;
    readZoneFrom((seconds) => (seconds < starts ? 3600 : 7200));
    at('2027-03-27T22:30:00Z');
    expect(today()).toBe('2027-03-27');
    at('2027-03-28T22:30:00Z');
    expect(today()).toBe('2027-03-29');
    expect(calendarOf(Date.parse('2027-03-27T22:30:00Z') / 1000).day).toBe(27);
  });
});

describe('Decisiones', () => {
  const rows = decisionRows(book, retired, placesOf(tree));

  it('lists the decisions of the notebook with what waits for the text first', () => {
    expect(decisionCount(book)).toBe(5);
    expect(rows.map((row) => row.standing)).toEqual(['pending', 'decided', 'decided', 'retired', 'decided']);
    expect(rows[0]).toMatchObject({
      // P16 names the states of a decision: «Al día», «Falta llevarla al texto», «Retirada».
      label: 'Falta llevarla al texto',
      // Corrected for E114 and P16: a row and its detail say what the desktop's say.
      meta: expect.stringContaining('13 dic · afecta a '),
      still: expect.stringContaining('8 (I), párrafo 3'),
    });
  });

  it('says a decision held in the text with the parts it names', () => {
    const asleep = rows.find((row) => `${row.title} ${row.said}`.includes('Iris se queda dormida'));
    expect(asleep).toMatchObject({ label: 'Al día', meta: '12 dic · afecta a 5 (I)' });
  });

  it('counts the segments, and a retired decision is still in «Todas»', () => {
    // Corrected for P16 (iPhoneDecisiones): the filters carry the desktop's words.
    expect(decisionTabs(rows).map((tab) => tab.label)).toEqual(['Todas · 5', 'Por llevar al texto · 1', 'Retiradas · 1']);
    expect(filterDecisions(rows, 'pending')).toHaveLength(1);
    expect(filterDecisions(rows, 'retired')).toHaveLength(1);
    expect(filterDecisions(rows, 'all')).toHaveLength(5);
    expect(rows[3]?.label).toBe('Retirada');
  });

  it('says a day as the board does and leaves her own words alone', () => {
    expect(dayMonth('2026-10-09')).toBe('9 oct');
    expect(dayMonth('sep')).toBe('sep');
    expect(dayMonth(null)).toBeNull();
  });
});

describe('Tu voz', () => {
  const kind = voice.kinds[0];
  if (!kind) throw new Error('the voice has a kind of writing');
  afterEach(() => readZoneFrom(null));

  // Boards iPhoneVoz and iPhoneVozIdeal: a trait is its name and the first line of how it is; an old line reads as a name alone.
  it('reads the traits as a name and how each is', () => {
    expect(kind.items.map((item) => [traitName(item), traitLine(item)])).toEqual([
      ['Cerca de la cabeza de quien mira', 'Nunca sabe más que el personaje.'],
      ['Diálogo que esquiva', 'Lo importante va en lo que no se contesta.'],
      ['Frases cortas en la tensión', 'Se alargan cuando la escena respira.'],
    ]);
    const [first] = kind.items;
    expect(first && traitLine({ ...first, change: true })).toBe('Quiero cambiarlo');
    expect(first && traitLine({ ...first, how: '' })).toBeNull();
  });

  it('says where a passage was marked and when', () => {
    expect(kind.passages.map((passage) => passageMeta(passage, 2026))).toEqual(['Capítulo 5 (I) · marcado el 14 dic']);
  });

  it('says the day of her own calendar on which the part that had it changed', () => {
    readZoneFrom(() => 3600);
    // Half past midnight of the 14th for her: the 13th still in UTC.
    const moved = { at: Date.parse('2026-12-14T00:30:00+01:00') / 1000, sentence: null };
    const at = { workId: 'tidewater', branchId: 'part.md', label: 'Capítulo 5 (I)', published: 'feminine' as const, approved: null, moved };
    const said = 'Capítulo 5 (I) · esta frase cambió el 14 dic';
    expect(kind.passages.map((passage) => passageMeta({ ...passage, at }, 2026))).toEqual([said]);
    expect(exampleMeta({ text: 'Nora calla.', label: '', at }, 2026)).toBe(said);
  });

  it('says «publicado» of a part whose noun is masculine', () => {
    const at = { workId: 'tidewater', branchId: 'tema.md', label: 'Tema 3', published: 'masculine' as const, approved: null, moved: null };
    expect(exampleMeta({ text: 'Nora calla.', label: '', at }, 2026)).toBe('Tema 3 · publicado');
  });

  it('draws the distance with the part she would cut apart', () => {
    const [gap] = gapCards(kind);
    expect(gap).toMatchObject({ title: 'Adverbios en -mente', before: 'Nora respondió rápidamente, ', cut: 'tristemente', after: ', sin mirarla.' });
  });

  it('lists the log newest first with its days short', () => {
    expect(logRows(voice.log, 2026)).toEqual([
      { text: 'Frases cortas cuando Nora tiene miedo', day: '14 dic', restore: null },
      { text: 'Esto es: Fuera, alguien amarraba mal la barca por tercera vez', day: '14 dic', restore: null },
      { text: 'Declarado: Menos adverbios en -mente', day: '20 sep', restore: null },
    ]);
  });

  it('leaves polishing the voice off: it needs the Mac', () => {
    expect(voice.polish).toBe(false);
  });
});

describe('Salud', () => {
  it('says each distinct problem once, as the Mac says it, and offers the fixes the phone can make', () => {
    const rows = healthRows(findings, 'Tidewater');
    const alias = rows.find((row) => row.fix?.kind === 'alias');
    expect(alias?.text).toContain('el muelle');
    expect(alias?.fix).toEqual({
      kind: 'alias',
      alias: 'el muelle',
      choices: [
        { root: 'El embarcadero', rootId: 'roots/places/el-embarcadero.md' },
        { root: 'La lonja', rootId: 'roots/places/la-lonja.md' },
      ],
    });
  });

  it('leaves out what lives on the Mac: the connections and the dictation model', () => {
    const live: HealthFinding[] = [
      { kind: 'dictationModelPartial' } as HealthFinding,
      { kind: 'connectionDown', service: 'claude', problem: 'signedOut' } as unknown as HealthFinding,
    ];
    expect(healthRows(live, 'Tidewater')).toEqual([]);
  });

  it('counts in words, in the sheet and in the row of Tú, and says nothing when nothing asks for a fix', () => {
    expect(healthTitle(1)).toBe('Salud · 1 aviso');
    expect(healthTitle(3)).toBe('Salud · 3 avisos');
    expect(healthMeta(1)).toBe('1 aviso');
    expect(healthMeta(0)).toBeUndefined();
  });
});
