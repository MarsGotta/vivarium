import type {
  CanonDocument,
  CanonDocumentView,
  MapView,
  RelationScenes,
  RootCatalogue,
  RootMentions,
  RootView,
  Timeline,
  WorkView,
} from '@engine/bindings';

import { episodeRows, reader } from '../src/features/material/canon-model';
import { speak } from '@ui/copy/words';
import { shortDay } from '@ui/rules/dates';
import { chipLabel, rangeLine, storyBands, tellingGroups, weekdayOf } from '../src/features/story/chronology-model';
import { centres, clampScale, edgeSummary, fitCamera, phoneMap, toneOf, typeChoices, zoomAt } from '../src/features/story/maps/map';
import { relationModel } from '../src/features/roots/relation';
import { appearancesOf } from '../src/features/roots/root-card';
import { attempt, readCatalogue, readTimeline, type RootsReads } from '../src/space/roots-reads';
import { rootsList, typePlural } from '../src/features/roots/roots-list';
import canonDocs from './payloads/roots/canon-documents.json';
import canonViews from './payloads/roots/canon-documents-view.json';
import mapAll from './payloads/roots/map-all.json';
import mentions from './payloads/roots/root-mentions.json';
import scenesOf from './payloads/roots/relation-scenes.json';
import views from './payloads/roots/root-views.json';
import rootsJson from './payloads/roots/roots.json';
import timelineJson from './payloads/roots/timeline.json';
import work from './payloads/work-tidewater.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as the desktop's own types describe them.
const catalogue = rootsJson as unknown as RootCatalogue;
const tide = work as unknown as WorkView;
const map = mapAll as unknown as MapView;
const timeline = timelineJson as unknown as Timeline;
const documents = canonDocs as unknown as CanonDocument[];
const NORA = 'roots/characters/nora.md';
const NORA_IRIS = 'roots/relationships/nora-e-iris.md';

const rootView = (id: string) => (views as unknown as Record<string, RootView>)[id] as RootView;
const together = (id: string) => (scenesOf as unknown as Record<string, RelationScenes>)[id] as RelationScenes;

describe('Raíces, the list', () => {
  const list = rootsList(catalogue);

  it('E167 · lists the map alone: the other views stand in the Árbol', () => {
    expect(list.views.map((row) => row.id)).toEqual(['map']);
  });

  it('groups the roots by type as the Mac does, with the glyphs of the boards and the people open', () => {
    const people = list.types.find((row) => row.id === 'Character');
    expect(people).toMatchObject({ label: 'Personajes', icon: 'user', count: 5, open: true });
    expect(list.types.find((row) => row.id === 'navigator:Hilos y arcos')).toMatchObject({ icon: 'git-branch', count: 2, open: false });
    expect(list.types.map((row) => row.label)).toEqual(['Personajes', 'Relaciones', 'Lugares', 'Objetos', 'Secretos', 'Hilos y arcos', 'Eventos']);
  });

  it('filters by name and alias and drops the views while she searches', () => {
    const found = rootsList(catalogue, 'vance');
    expect(found.views).toEqual([]);
    expect(found.types).toHaveLength(1);
    expect(found.types[0]?.roots.map((root) => root.name)).toEqual(['Nora']);
  });

  it('names a type of root by its plural', () => {
    expect(typePlural(catalogue, catalogue.roots[0] as never)).toBeTruthy();
  });
});

describe('a root card', () => {
  // The card's sheet and connections come from the root's properties now (E148): those are in root-page.test.tsx.
  it('draws one bar for each episode, as tall as the share of its chapters that name it', () => {
    const bars = appearancesOf(tide.nodes, (mentions as unknown as Record<string, RootMentions>)[NORA] ?? null);
    expect(bars.map((bar) => bar.label)).toEqual(['1', '2', '3', '4']);
    expect(bars.every((bar) => bar.share >= 0 && bar.share <= 1)).toBe(true);
    expect(bars[0]?.share).toBeGreaterThan(0);
  });
});

describe('a relation', () => {
  const model = relationModel({ view: rootView(NORA_IRIS), together: together(NORA_IRIS), nodes: tide.nodes, canon: [], back: 'Relaciones' });

  it.each([
    ['Entrada', 'Entradas', 'feminine', 'publicada'],
    ['Tema', 'Temas', 'masculine', 'publicado'],
  ] as const)('E149 · a published text whose level is «%s» is said as its level', (singular, plural, gender, said) => {
    speak({ narrative: false, shortTexts: false }, [{ singular, plural, gender }]);
    const nodes = tide.nodes.map((node) => ({ ...node, firm: true, status: 'published' as const, level: { ...node.level, gender } }));
    const published = relationModel({ view: rootView(NORA_IRIS), together: together(NORA_IRIS), nodes, canon: [], back: 'Relaciones' });
    speak(null, []);
    expect(published.latest.map((scene) => scene.state)).toEqual(published.latest.map(() => said));
    expect(published.latest.length).toBeGreaterThan(0);
  });

  it('joins the two people with the words between them', () => {
    expect(model.label).toBe('la marea entre ellas');
    expect(model.members?.map((member) => member.name)).toEqual(['Iris', 'Nora']);
    expect(model.names).toBe('Iris · Nora');
  });

  it('counts where they are together and lists the last scenes, newest first', () => {
    expect(model.tally).toMatch(/^\d+ escenas en \d+ capítulos$/);
    expect(model.latest.length).toBeLessThanOrEqual(3);
    expect(model.latest[0]?.title).toContain('·');
    expect(model.bars.length).toBeGreaterThan(0);
  });

  it('adds the canon row only when a transcript has a line between them', () => {
    expect(model.canon).toBeNull();
    const canon = relationModel({
      view: rootView(NORA_IRIS),
      together: together(NORA_IRIS),
      nodes: tide.nodes,
      canon: [{ total: 1, hits: [{ documentTitle: 'T1E5' } as never] }],
      back: 'Relaciones',
    });
    expect(canon.canon).toBe('Canon · T1E5');
  });
});

describe('the map', () => {
  const choices = { mode: 'around' as const, centre: NORA, suggestions: false, filters: new Map<string, boolean>() };

  it('puts the root in the middle, the people on the near circle and the rest on the far one, as the board draws', () => {
    const drawn = phoneMap(map, choices);
    const centre = drawn.nodes.find((node) => node.kind === 'centre');
    expect(centre).toMatchObject({ id: NORA, x: 196.5, w: 64 });
    const near = drawn.nodes.filter((node) => node.kind === 'person');
    expect(near.map((node) => node.name).sort()).toEqual(['Iris', 'Marta']);
    for (const node of near) expect(Math.hypot(node.x - (centre?.x ?? 0), node.y - (centre?.y ?? 0))).toBeCloseTo(107, 0);
    expect(drawn.nodes.filter((node) => node.kind === 'place').map((node) => node.name).sort()).toEqual(['Casa de Nora', 'Quién escribió las cartas']);
  });

  it('draws relations solid and links dotted, and the scenes\' suggestions only when asked', () => {
    const plain = phoneMap(map, choices);
    expect(plain.edges.filter((edge) => edge.relation)).toHaveLength(2);
    expect(plain.edges.some((edge) => edge.kind === 'suggested')).toBe(false);
    const asked = phoneMap(map, { ...choices, suggestions: true });
    expect(asked.edges.filter((edge) => edge.kind === 'suggested').map((edge) => edge.label)).toEqual(expect.arrayContaining(['2 escenas']));
  });

  it('draws everything the kit shows in «Todo», placed by the desktop rules and never beyond the room', () => {
    const all = phoneMap(map, { ...choices, mode: 'all', centre: null });
    expect(all.nodes.length).toBeGreaterThan(8);
    const fit = fitCamera(all.bounds, { width: 393, height: 560 });
    expect(fit.scale).toBeLessThanOrEqual(1);
    expect(fit.scale).toBeGreaterThanOrEqual(0.5);
  });

  it('draws who tells a chapter apart from the others, as the Mac does', () => {
    const told = phoneMap({ ...map, narrator: NORA }, { ...choices, mode: 'chapter', centre: null });
    expect(told.nodes.filter((node) => node.kind === 'centre').map((node) => [node.id, node.w])).toEqual([[NORA, 64]]);
  });

  it('gives each person the same tone every time and lists the types to filter', () => {
    expect(toneOf(map, NORA)).toBe(toneOf(map, NORA));
    expect(new Set(['Nora', 'Iris', 'Marta', 'Tomás'].map((name) => toneOf(map, map.nodes.find((node) => node.root.name === name)?.root.id ?? ''))).size).toBeGreaterThan(1);
    expect(typeChoices(map, new Map([['Place', false]])).find((choice) => choice.id === 'Place')?.on).toBe(false);
    expect(centres(map)[0]?.name).toBeTruthy();
  });

  it('pinches around the point between the fingers and never past what a thumb can read', () => {
    const camera = { x: 10, y: 20, scale: 1 };
    const zoomed = zoomAt(camera, 2, { x: 100, y: 100 });
    // The map point under the fingers stays under them.
    expect((100 - zoomed.x) / zoomed.scale).toBeCloseTo((100 - camera.x) / camera.scale);
    expect(clampScale(50)).toBe(2.5);
    expect(clampScale(0.01)).toBe(0.3);
  });

  it('says what a line is in the sheet: its words and the scenes the two share', () => {
    expect(edgeSummary('amigos', 6)).toBe('amigos · 6 escenas juntas');
    expect(edgeSummary(null, 1)).toBe('1 escena en común');
    expect(edgeSummary('amigos', null)).toBe('amigos');
  });
});

describe('the chronology', () => {
  it('lists the episodes by the day they are dated, with their parts and the threads they plant', () => {
    const bands = storyBands(timeline);
    expect(bands[0]).toMatchObject({ label: '1 · Primera marea', day: '3 oct', weekday: 'vie 1986' });
    expect(bands[0]?.chips.map((chip) => chip.label)).toEqual(['Víspera', '1 (I)', '1 (II)', '2 (I)']);
    expect(bands[0]?.notes).toEqual(expect.arrayContaining(['Hilo que se planta: Las cartas']));
    expect(bands[2]?.chips.every((chip) => chip.state === 'bor')).toBe(true);
    expect(bands[0]?.chips.every((chip) => chip.state === 'pub')).toBe(true);
  });

  it('says days without the engine\'s Intl and the span of the story', () => {
    expect(shortDay('1986-10-03')).toBe('3 oct');
    expect(weekdayOf('1986-10-03')).toBe('vie');
    expect(weekdayOf('1970-01-01')).toBe('jue');
    expect(rangeLine(timeline)).toBe('3 oct 1986 → 22 oct 1986');
  });

  it('lists the telling in the order it is told, an eve under its episode', () => {
    const groups = tellingGroups(timeline);
    expect(groups[0]?.label).toBe('1 · Primera marea');
    expect(groups[0]?.chips.map((chip) => chip.label)).toEqual(['Víspera']);
    expect(chipLabel({ label: 'Parte (III)', groupLabel: '8 · Aida' })).toBe('8 (III)');
  });
});

describe('the canon', () => {
  it('lists the transcripts by season and episode with how much says who speaks', () => {
    expect(episodeRows(documents).map((row) => [row.label, row.share])).toEqual([
      ['T1 · Episodio 5', '100 %'],
      ['T1 · Episodio 6', '86 %'],
      ['T1 · Episodio 7', '33 %'],
    ]);
    const named = episodeRows([{ ...(documents[0] as CanonDocument), title: 'La noche de las luces' }]);
    expect(named[0]?.label).toBe('La noche de las luces');
  });

  it('reads a transcript line by line, the line nobody attributed in its own tone', () => {
    const model = reader((canonViews as unknown as Record<string, CanonDocumentView>)['t1e6.md'] as CanonDocumentView);
    expect(model.heading).toBe('Temporada 1 · Episodio 6');
    expect(model.share).toBe('86 % atribuido');
    expect(model.lines.map((line) => line.who)).toEqual(['IRIS', 'NORA', 'IRIS', 'NORA', 'SIN ATRIBUIR', 'IRIS', 'NORA']);
    expect(model.lines[4]).toMatchObject({ tone: 2, attributed: false });
    expect(model.lines[0]?.tone).toBe(model.lines[2]?.tone);
    expect(model.lines[0]?.tone).not.toBe(model.lines[1]?.tone);
  });
});

describe('the reads', () => {
  it('parse the bridge\'s JSON, and a failed read is no data', () => {
    const reads = {
      roots: () => JSON.stringify(rootsJson),
      workTimeline: () => JSON.stringify(timelineJson),
    } as unknown as RootsReads;
    expect(readCatalogue(reads, 'tidewater').roots).toHaveLength(19);
    expect(readTimeline(reads, 'tidewater').supported).toBe(true);
    expect(attempt(() => readCatalogue({ roots: () => 'not json' } as unknown as RootsReads, 'tidewater'))).toBeNull();
  });
});
