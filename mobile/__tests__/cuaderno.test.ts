import type { Calendar, HealthFinding, Notebook, RetiredPlace, VoiceView, WhereWeAreView, WorkMetrics, WorkView } from '@engine/bindings';

import { calendarOf, readZoneFrom } from '@ui/rules/time';

import { dayAt, nowIso, nowSeconds, pinClock, today, zoneSeconds } from '../src/model/clock';
import { dayMonth, decisionCount, decisionRows, decisionTabs, deliveryMonths, filterDecisions, placesOf, unitOf, whereCard } from '../src/model/cuaderno';
import { healthMeta, healthRows, healthTitle } from '../src/model/health';
import { craftRows, dormantRows, latestRhythm, mentionBars } from '../src/model/metrics';
import { gapCards, logRows, parseVoice, passageCards, traitRows } from '../src/model/voice';
import calendarJson from './payloads/calendar-tidewater.json';
import healthJson from './payloads/health-tidewater.json';
import metricsJson from './payloads/metrics-tidewater.json';
import notebookJson from './payloads/notebook-tidewater.json';
import retiredJson from './payloads/retired-tidewater.json';
import voiceJson from './payloads/voice.json';
import whereJson from './payloads/where-tidewater.json';
import treeJson from './payloads/work-notebook.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as the engine's own commands do on the Mac.
const tree = JSON.parse(JSON.stringify(treeJson)) as WorkView;
const book = JSON.parse(JSON.stringify(notebookJson)) as Notebook;
const retired = JSON.parse(JSON.stringify(retiredJson)) as RetiredPlace[];
const calendar = JSON.parse(JSON.stringify(calendarJson)) as Calendar;
const where = JSON.parse(JSON.stringify(whereJson)) as WhereWeAreView;
const metrics = JSON.parse(JSON.stringify(metricsJson)) as WorkMetrics;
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

  it('writes a moment in her own time, so that its first ten characters are her day', () => {
    pinClock('2026-12-12T00:30:00+01:00');
    expect(nowIso()).toBe('2026-12-12T00:30:00+01:00');
    expect(nowIso().slice(0, 10)).toBe(today());
    pinClock('2026-12-11T20:00:00-03:30');
    expect(nowIso()).toBe('2026-12-11T20:00:00-03:30');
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
    expect(Date.parse(nowIso())).toBe(Date.now());
  });

  it('is the one she is in now when she travels with the app open', () => {
    at('2026-12-11T23:30:00Z');
    let zone = 3600;
    readZoneFrom(() => zone);
    expect(today()).toBe('2026-12-12');
    expect(nowIso()).toBe('2026-12-12T00:30:00+01:00');
    zone = -5 * 3600;
    expect(today()).toBe('2026-12-11');
    expect(nowIso()).toBe('2026-12-11T18:30:00-05:00');
    expect(calendarOf(nowSeconds()).day).toBe(11);
  });

  it('is the one of each moment when summer time starts', () => {
    // Madrid, on 28 March 2027 at 01:00 UTC.
    const starts = Date.parse('2027-03-28T01:00:00Z') / 1000;
    readZoneFrom((seconds) => (seconds < starts ? 3600 : 7200));
    at('2027-03-27T22:30:00Z');
    expect(nowIso()).toBe('2027-03-27T23:30:00+01:00');
    at('2027-03-28T22:30:00Z');
    expect(today()).toBe('2027-03-29');
    expect(calendarOf(Date.parse('2027-03-27T22:30:00Z') / 1000).day).toBe(27);
  });
});

describe('«Dónde estamos» on top of the Cuaderno', () => {
  it('names the part in progress and the plan in the board’s words', () => {
    const card = whereCard(where, unitOf(tree));
    expect(card.eyebrow).toBe('Dónde estamos · hoy');
    expect(card.title).toBe('5 (I) · Iris');
    expect(card.line).toBe('Una parte al día hasta el 20 · vas al día, sin colchón');
  });

  it('says so, quietly, when no part is in progress and nothing is planned', () => {
    const card = whereCard({ ...where, todayPart: null, plan: null }, null);
    expect(card.title).toBe('Todavía no hay una parte en curso');
    expect(card.line).toBe('');
  });

  it('says a buffer or a delay as the board says it, never as a score', () => {
    const plan = where.plan;
    if (!plan) throw new Error('the fixture plans parts');
    expect(whereCard({ ...where, plan: { ...plan, buffer: 'ahead', bufferParts: 2 } }, unitOf(tree)).line).toContain('con colchón: 2 partes por delante');
    expect(whereCard({ ...where, plan: { ...plan, buffer: 'behind', bufferParts: 1 } }, unitOf(tree)).line).toContain('sin colchón: vas 1 parte por detrás');
  });
});

describe('Decisiones', () => {
  const rows = decisionRows(book, retired, placesOf(tree));

  it('lists the decisions of the notebook with what waits for the text first', () => {
    expect(decisionCount(book)).toBe(5);
    expect(rows.map((row) => row.standing)).toEqual(['pending', 'decided', 'decided', 'retired', 'decided']);
    expect(rows[0]).toMatchObject({
      label: 'Por llevar al texto',
      day: '13 dic',
      text: 'Nora no sabe todavía que Marta se fue del muelle el día 2.',
      where: '8 (I), párrafo 3 lo contradice',
    });
  });

  it('says a decision held in the text with the parts it names', () => {
    const asleep = rows.find((row) => row.text.startsWith('Iris se queda dormida'));
    expect(asleep).toMatchObject({ label: 'Llevada al texto', day: '12 dic', where: '5 (I)' });
  });

  it('counts the segments, and a retired decision is still in «Todas»', () => {
    expect(decisionTabs(rows).map((tab) => tab.label)).toEqual(['Todas · 5', 'Por llevar · 1', 'Decididas · 3']);
    expect(filterDecisions(rows, 'pending')).toHaveLength(1);
    expect(filterDecisions(rows, 'decided')).toHaveLength(3);
    expect(filterDecisions(rows, 'all')).toHaveLength(5);
    expect(rows[3]?.label).toBe('Retirada');
  });

  it('says a day as the board does and leaves her own words alone', () => {
    expect(dayMonth('2026-10-09')).toBe('9 oct');
    expect(dayMonth('sep')).toBe('sep');
    expect(dayMonth(null)).toBeNull();
  });
});

describe('Entregas', () => {
  const nodes = new Map(tree.nodes.map((node) => [node.id, node] as const));
  const words = (id: string) => (id.endsWith('ch-06-nora/part-1.md') || id.endsWith('eve-feast.md') || id.endsWith('ch-07-iris/part-1.md') ? 0 : 20);
  const months = deliveryMonths(calendar, words, (id) => nodes.get(id)?.level.gender ?? 'feminine', '2026-12-15');

  it('lists the planned parts day by day, month by month, and leaves out the published ones', () => {
    expect(months.map((month) => month.title)).toEqual(['Diciembre']);
    expect(months[0]?.rows.map((row) => [row.day, row.weekday, row.name])).toEqual([
      ['15', 'mar', 'Capítulo 5 (I)'],
      ['16', 'mié', 'Capítulo 7 (II)'],
      ['17', 'jue', 'Víspera'],
      ['18', 'vie', 'Capítulo 6 (I)'],
      ['19', 'sáb', 'Capítulo 7 (I)'],
      ['20', 'dom', 'Capítulo 8 (I)'],
    ]);
  });

  it('says today, tells a draft from a part still to write, and draws the dot of each', () => {
    const [first, second, third] = months[0]?.rows ?? [];
    expect(first).toMatchObject({ state: 'Borrador · hoy', dot: 'bor', today: true });
    expect(second).toMatchObject({ state: 'Borrador', dot: 'bor', today: false });
    expect(third).toMatchObject({ state: 'Por escribir', dot: 'no' });
  });

  it('puts the approved parts with no day last, under their own heading', () => {
    const undated: Calendar = { entries: [{ branchId: 'branches/a.md', label: 'A', short: 'A', status: 'approved', date: null }, ...calendar.entries] };
    const all = deliveryMonths(undated, () => 10, () => 'feminine', '2026-12-15');
    expect(all[all.length - 1]).toMatchObject({ title: 'Sin día', rows: [{ name: 'A', state: 'Aprobada', dot: 'pub' }] });
  });
});

describe('Métricas', () => {
  it('draws the roots named most as bars of their share of the first, never a score', () => {
    const bars = mentionBars(metrics.roots);
    expect(bars[0]).toMatchObject({ name: 'Nora', count: 20, width: 100 });
    expect(bars.map((bar) => bar.count)).toEqual([...bars.map((bar) => bar.count)].sort((a, b) => b - a));
    expect(bars.length).toBeLessThanOrEqual(6);
    expect(bars.every((bar) => bar.width >= 4 && bar.width <= 100)).toBe(true);
  });

  it('lists the roots that have not appeared for the latest chapters, the longest away first', () => {
    const rows = dormantRows(metrics);
    expect(rows.length).toBeGreaterThan(0);
    expect(rows.map((row) => [row.name, row.meta])).toEqual([
      ['Simón', 'Última vez: Capítulo 4 (I)'],
      ['La boya roja', 'Última vez: Capítulo 5 (I)'],
    ]);
  });

  it('draws the rhythm of the latest part with sentences, a bar for each paragraph', () => {
    const rhythm = latestRhythm(metrics);
    expect(rhythm?.part).toBe('Cap. 8 · Parte (I)');
    expect(rhythm?.bars).toHaveLength(5);
    expect(Math.max(...(rhythm?.bars.map((bar) => bar.height) ?? []))).toBe(100);
  });

  it('marks the paragraphs of a flat stretch and says where it is', () => {
    const row = metrics.parts.find((part) => part.craft.rhythm.length > 0);
    if (!row) throw new Error('the fixture has a part with sentences');
    const flat = { ...row, craft: { ...row.craft, flat: [{ block: 1, first: 2, last: 3, sentences: 7 }] } };
    const rhythm = craftRows({ ...metrics, parts: [flat] })[0];
    expect(rhythm?.bars.map((bar) => bar.flat)).toEqual([false, true, true, false, false]);
    expect(rhythm?.note).toBe('Tramo plano en los párrafos 2 a 3.');
  });
});

describe('Tu voz', () => {
  const kind = voice.kinds[0];
  if (!kind) throw new Error('the voice has a kind of writing');

  it('reads the traits as a title and what follows it', () => {
    expect(traitRows(kind)).toEqual([
      { title: 'Cerca de la cabeza de quien mira', detail: 'Nunca sabe más que el personaje.' },
      { title: 'Diálogo que esquiva', detail: 'Lo importante va en lo que no se contesta.' },
      { title: 'Frases cortas en la tensión', detail: 'Se alargan cuando la escena respira.' },
    ]);
  });

  it('says where a passage was marked and when', () => {
    expect(passageCards(kind, 2026)).toEqual([{ text: 'Fuera, alguien amarraba mal la barca por tercera vez.', meta: 'Capítulo 5 (I) · marcado el 14 dic' }]);
  });

  it('draws the distance with the part she would cut apart', () => {
    const [gap] = gapCards(kind);
    expect(gap).toMatchObject({ title: 'Adverbios en -mente', before: 'Nora respondió rápidamente, ', cut: 'tristemente', after: ', sin mirarla.' });
  });

  it('lists the log newest first with its days short', () => {
    expect(logRows(voice.log, 2026)).toEqual([
      { text: 'Frases cortas cuando Nora tiene miedo', day: '14 dic' },
      { text: 'Esto es: Fuera, alguien amarraba mal la barca por tercera vez', day: '14 dic' },
      { text: 'Declarado: Menos adverbios en -mente', day: '20 sep' },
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
