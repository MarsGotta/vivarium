import { libraryCards, position, publishedLine, treeInProgress, unitOf } from '../src/model/library';
import {
  authorOf,
  parseResume,
  parseStatus,
  parseWork,
  worksOf,
  type SpaceStatus,
  type WorkView,
} from '../src/model/payload';
import { ancestorsOf, headingOf, openAtStart, ramasModel, visibleRows } from '../src/model/ramas';
import { readSpace } from '../src/model/reading';
import status from './payloads/space-status.json';
import cuentos from './payloads/work-cuentos.json';
import cuentosResume from './payloads/resume-cuentos.json';
import tidewater from './payloads/work-tidewater.json';
import tidewaterResume from './payloads/resume-tidewater.json';

// The payloads are what the bridge returns for `fixtures/mobile-space`, as JSON text.
const space = parseStatus(JSON.stringify(status));
const tide: WorkView = parseWork(JSON.stringify(tidewater));
const stories: WorkView = parseWork(JSON.stringify(cuentos));
const tideResume = parseResume(JSON.stringify(tidewaterResume));
const storiesResume = parseResume(JSON.stringify(cuentosResume));

describe('the space as the bridge sends it', () => {
  it('reads the works and the author as the Mac does', () => {
    expect(worksOf(space).map((work) => work.id)).toEqual(['cuentos-de-casa', 'tidewater']);
    expect(authorOf(space)).toBe('Lía Montero');
    expect(authorOf({ kind: 'none' } as SpaceStatus)).toBe('');
  });

  it('reads every payload through the bridge reads, nothing else', () => {
    const calls: string[] = [];
    const reading = readSpace({
      spaceStatus: () => (calls.push('status'), JSON.stringify(status)),
      workTree: (id) => (calls.push(`tree:${id}`), JSON.stringify(id === 'tidewater' ? tidewater : cuentos)),
      resume: (id) => (calls.push(`resume:${id}`), JSON.stringify(id === 'tidewater' ? tidewaterResume : cuentosResume)),
    });
    expect(calls).toEqual(['status', 'tree:cuentos-de-casa', 'resume:cuentos-de-casa', 'tree:tidewater', 'resume:tidewater']);
    expect(Object.keys(reading.views)).toEqual(['cuentos-de-casa', 'tidewater']);
  });
});

describe('Biblioteca', () => {
  const works = worksOf(space);
  const views = { tidewater: tide, 'cuentos-de-casa': stories };
  const resumes = { tidewater: tideResume, 'cuentos-de-casa': storiesResume };

  it('draws one card for each tree, with its kit and form, and the cover letter', () => {
    const cards = libraryCards(works, views, resumes);
    const card = cards.find((item) => item.id === 'tidewater');
    expect(card).toMatchObject({ initial: 'T', title: 'Tidewater', kind: 'Narrativa larga · Serie por entregas' });
  });

  it('counts the published parts of the tree for the line and the bar', () => {
    const card = libraryCards(works, views, resumes).find((item) => item.id === 'tidewater');
    const parts = tide.nodes.filter((node) => node.level.id === 'part');
    const done = parts.filter((node) => node.status === 'published');
    expect(card?.total).toBe(parts.length);
    expect(card?.published).toBe(done.length);
    expect(card?.progress).toBe(`Episodio 4 de 4 · ${done.length} de ${parts.length} partes publicadas`);
  });

  it('says where she is among the outermost branches, from the branch the engine says she follows', () => {
    expect(position(tide, tideResume)).toBe('Episodio 4 de 4');
    expect(position(tide, null)).toBeNull();
    expect(position(stories, storiesResume)).toBe('Texto 1 de 1');
  });

  it('agrees the participle with the unit', () => {
    const part = unitOf(tide);
    const text = unitOf(stories);
    expect(part && publishedLine(2, 5, part)).toBe('2 de 5 partes publicadas');
    expect(text && publishedLine(0, 1, text)).toBe('0 de 1 textos publicados');
  });

  it('rings the tree where she wrote last, and the last listed when two were saved together', () => {
    const [first, second] = works;
    if (!first || !second) throw new Error('two works expected');
    const later = { ...first, followed: first.followed && { ...first.followed, at: 200 } };
    const earlier = { ...second, followed: second.followed && { ...second.followed, at: 100 } };
    expect(treeInProgress([later, earlier])?.id).toBe(first.id);
    expect(treeInProgress([first, second])?.id).toBe(second.id);
    expect(libraryCards(works, views, resumes).filter((item) => item.current)).toHaveLength(1);
    expect(treeInProgress([])).toBeNull();
  });

  it('gives a tree whose tree is not read yet a card without a line or a bar', () => {
    const card = libraryCards(works, {}, {}).find((item) => item.id === 'tidewater');
    expect(card).toMatchObject({ progress: '', total: 0 });
  });

  it('leaves out a work whose folder is gone', () => {
    const [first, second] = works;
    if (!first || !second) throw new Error('two works expected');
    const cards = libraryCards([{ ...first, missing: true }, second], views, resumes);
    expect(cards.map((card) => card.id)).toEqual([second.id]);
  });
});

describe('Ramas', () => {
  const summary = worksOf(space).find((work) => work.id === 'tidewater');
  if (!summary) throw new Error('tidewater expected');

  it('opens the way down to the branch she follows and no further', () => {
    const open = openAtStart(tide.nodes, tideResume);
    const followed = tideResume.follow?.branchId ?? '';
    expect([...open]).toEqual(ancestorsOf(tide.nodes, followed));
    expect(open.has(followed)).toBe(false);
  });

  it('lists a branch only when everything above it is open', () => {
    const closed = visibleRows(tide.nodes, new Set(), unitOf(tide));
    expect(closed.every((row) => row.depth === 0)).toBe(true);
    expect(closed.map((row) => row.label)).toEqual(['1 · Primera marea', '2 · El pregón', '3 · La fiesta', '4 · El temporal']);
    const open = openAtStart(tide.nodes, tideResume);
    const rows = visibleRows(tide.nodes, open, unitOf(tide));
    expect(rows.map((row) => row.label).slice(-3)).toEqual(['4 · El temporal', 'Capítulo 7', 'Parte (I)']);
  });

  it('says a state for a leaf and a count for a closed branch, and draws the open outermost one in bold', () => {
    const rows = visibleRows(tide.nodes, openAtStart(tide.nodes, tideResume), unitOf(tide));
    const byLabel = (label: string) => rows.find((row) => row.label === label);
    expect(byLabel('1 · Primera marea')).toMatchObject({ meta: '3 partes', container: true, open: false, strong: false });
    expect(byLabel('4 · El temporal')).toMatchObject({ meta: null, open: true, strong: true });
    expect(byLabel('Parte (I)')).toMatchObject({ meta: 'borrador', container: false });
  });

  it('shows the follow card, the outline line and the heading from the payloads', () => {
    const model = ramasModel(tide, summary, tideResume, openAtStart(tide.nodes, tideResume));
    expect(model.title).toBe('Tidewater');
    expect(model.follow).toMatchObject({ eyebrow: 'Sigues con', title: 'Capítulo 7 (I)', line: null });
    expect(model.outline).toMatchObject({ name: 'Escaleta', meta: '4 episodios · 5 de 8 partes publicadas' });
    expect(model.heading).toBe('Episodios y partes');
    expect(headingOf(stories)).toBe('Textos');
  });

  it('quotes the first line of «Dónde estamos» when the work has it', () => {
    const withState = { ...summary, whereWeAre: 'La cena en el faro se tuerce.\nSegunda línea.' };
    expect(ramasModel(tide, withState, tideResume, new Set()).follow?.line).toBe('La cena en el faro se tuerce.');
    const marked = { ...summary, whereWeAre: '**14 de diciembre.** Falta la [cena](../cena.md).\nY algo más.' };
    expect(ramasModel(tide, marked, tideResume, new Set()).follow?.line).toBe('14 de diciembre. Falta la cena.');
  });

  it('draws no follow card for a work she has not written in', () => {
    expect(ramasModel(tide, { ...summary, followed: null }, tideResume, new Set()).follow).toBeNull();
  });

  it('says which text waits for her choice, on its row or on the closed branch that hides it', () => {
    const part = 'branches/ep1-first-tide/ch-01-nora/part-1.md';
    const [chapter, episode] = ancestorsOf(tide.nodes, part) as [string, string];
    const marked = (open: ReadonlySet<string>, waiting = part) =>
      visibleRows(tide.nodes, open, unitOf(tide), (id) => id === waiting)
        .filter((row) => row.waits)
        .map((row) => [row.id, row.meta]);
    expect(marked(new Set())).toEqual([[episode, 'Hay que elegir']]);
    expect(marked(new Set([episode]))).toEqual([[chapter, 'Hay que elegir']]);
    expect(marked(new Set([episode, chapter]))).toEqual([[part, 'Hay que elegir']]);
    // A branch whose own text waits says so open too: no row inside it would.
    expect(marked(new Set([episode]), episode)).toEqual([[episode, 'Hay que elegir']]);
    expect(visibleRows(tide.nodes, new Set(), unitOf(tide)).some((row) => row.waits)).toBe(false);
  });

  it('says the outline waits when both devices changed it', () => {
    const model = ramasModel(tide, summary, tideResume, new Set(), (id) => id === 'outline.md');
    expect(model.outline?.waits).toBe(true);
    expect(model.rows.some((row) => row.waits)).toBe(false);
  });

  it('says a branch that holds nothing is still to write', () => {
    const empty = tide.nodes.map((node) => (node.label === 'Capítulo 7' ? { ...node, container: true } : node));
    const trimmed = empty.filter((node) => node.parentId !== empty.find((other) => other.label === 'Capítulo 7')?.id);
    const rows = visibleRows(trimmed, openAtStart(trimmed, null), unitOf(tide));
    expect(rows.find((row) => row.label === '4 · El temporal')?.meta).toBe('por escribir');
  });
});
