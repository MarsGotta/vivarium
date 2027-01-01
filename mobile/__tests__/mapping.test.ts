import { unitCounts, unitOf } from '../src/features/library/library-model';
import { treeInProgress } from '../src/space/trees';
import {
  authorOf,
  parseResume,
  parseStatus,
  parseWork,
  worksOf,
  type BranchNode,
  type SpaceStatus,
  type WorkView,
} from '../src/platform/payload';
import { ancestorsOf } from '@ui/rules/tree/tree';
import { headingOf, openAtStart, ramasModel, visibleRows } from '../src/features/tree/ramas';
import { readSpace } from '../src/space/reading';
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

// The cards of iPhoneBiblioteca and iPadBiblioteca have no cover, bar or count of published parts (E78): their words are the
// desktop's (`ui/src/rules/library`), and what is left here is which tree is which.
describe('Biblioteca', () => {
  const works = worksOf(space);

  it('takes the unit a tree publishes from its kit', () => {
    expect(unitOf(tide)?.id).toBe('part');
    expect(unitOf(stories)?.id).toBeDefined();
    expect(unitCounts(tide).total).toBe(tide.nodes.filter((node) => node.level.id === 'part').length);
  });

  it('rings the tree where she wrote last, and the last listed when two were saved together', () => {
    const [first, second] = works;
    if (!first || !second) throw new Error('two works expected');
    const later = { ...first, followed: first.followed && { ...first.followed, at: 200 } };
    const earlier = { ...second, followed: second.followed && { ...second.followed, at: 100 } };
    expect(treeInProgress([later, earlier])?.id).toBe(first.id);
    expect(treeInProgress([first, second])?.id).toBe(second.id);
    expect(treeInProgress([])).toBeNull();
  });

  it('never takes a tree she put away, or one whose folder is gone, as the one in progress', () => {
    const [first, second] = works;
    if (!first || !second) throw new Error('two works expected');
    expect(treeInProgress([first, { ...second, archived: true }])?.id).toBe(first.id);
    expect(treeInProgress([{ ...first, missing: true }, second])?.id).toBe(second.id);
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
    expect(rows.map((row) => row.label).slice(-3)).toEqual(['Parte (I)', 'Capítulo 6', '4 · El temporal']);
  });

  it('says a state for a leaf and a count for a closed branch, and draws the open outermost one in bold', () => {
    const rows = visibleRows(tide.nodes, openAtStart(tide.nodes, tideResume), unitOf(tide));
    const byLabel = (label: string) => rows.find((row) => row.label === label);
    expect(byLabel('1 · Primera marea')).toMatchObject({ meta: '3 partes', container: true, open: false, strong: false });
    expect(byLabel('3 · La fiesta')).toMatchObject({ meta: null, open: true, strong: true });
    expect(byLabel('Parte (I)')).toMatchObject({ meta: 'borrador', container: false });
  });

  it('shows the follow card and the heading from the payloads', () => {
    const model = ramasModel(tide, summary, tideResume, openAtStart(tide.nodes, tideResume));
    expect(model.title).toBe('Tidewater');
    expect(model.follow).toMatchObject({ eyebrow: 'Sigues con', title: 'Capítulo 5 (I)', line: '14 de diciembre. Falta decidir si Marta ya sabe lo de las cartas.' });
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

  it('says the state of each part as the Mac does: with its day it is an approved part (P16)', () => {
    const part = 'branches/ep1-first-tide/ch-01-nora/part-1.md';
    const said = (status: BranchNode['status']) =>
      visibleRows(tide.nodes.map((node) => (node.id === part ? { ...node, status } : node)), new Set(ancestorsOf(tide.nodes, part)), unitOf(tide)).find((row) => row.id === part)?.meta;
    expect([said('draft'), said('approved'), said('scheduled'), said('published'), said('empty')]).toEqual(['borrador', 'aprobada', 'aprobada', 'publicada', null]);
  });

  it('says a branch that holds nothing is still to write', () => {
    const last = tide.nodes.find((node) => node.label === '4 · El temporal')?.id;
    const chapters = new Set(tide.nodes.filter((node) => node.parentId === last).map((node) => node.id));
    const empty = tide.nodes.map((node) => (chapters.has(node.id) ? { ...node, container: true } : node));
    const trimmed = empty.filter((node) => !chapters.has(node.parentId ?? ''));
    const rows = visibleRows(trimmed, openAtStart(trimmed, null), unitOf(tide));
    expect(rows.find((row) => row.label === '4 · El temporal')?.meta).toBe('por escribir');
  });
});
