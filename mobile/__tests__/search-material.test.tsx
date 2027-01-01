// ⇧⌘F in Material on a touch screen (29 December 2026): the Mac's words and order, the work's own name for the group, and where
// a result opens. A made-up space.
import type { SearchResult } from '@engine/bindings';

import { es } from '@ui/copy/es';
import { AREAS } from '@ui/rules/search/search';
import { type FaceWork, areaName, faceOf, introWords, saidAs, unreadNames } from '@ui/rules/search/search-faces';
import { openResult } from '../src/features/search/open';

const mockPush = jest.fn();
jest.mock('expo-router', () => ({ router: { push: (to: unknown) => mockPush(to) } }));
jest.mock('expo-secure-store', () => ({}));

const result = {
  ordinal: 0,
  text: 'El fanal quedó encendido.',
  matches: [{ start: 3, end: 8 }],
  before: null,
  after: null,
  section: null,
  at: { kind: 'line', lineId: 'l0061', speaker: 'Lena', time: '12:05', page: null },
  place: { area: 'material', documentId: 'material/2026-12-01-1.md', title: 'Charla con Lena', thing: 'interview' },
} as unknown as SearchResult;

it('the material stands after the Cuaderno and before the conversations, by the name the work gives it', () => {
  expect(AREAS.indexOf('material')).toBe(AREAS.indexOf('notebook') + 1);
  expect(AREAS.indexOf('conversations')).toBe(AREAS.indexOf('material') + 1);
  expect(areaName('material', 'Canon')).toBe('Canon');
  expect(areaName('material', '')).toBe(es.material.viewName);
  expect(areaName('roots', 'Canon')).toBe(es.search.areas.roots);
  expect(introWords(null)).toBe(es.search.intro);
  expect(introWords('Canon')).toContain('el Cuaderno, Canon y las conversaciones');
  expect(unreadNames([{ area: 'material', id: 'material/x.md', label: 'x', parentLabel: null }])).toBe('x');
});

it('says what the thing is, when or on what page, and who speaks', () => {
  const work = {} as FaceWork;
  expect(faceOf(result, work)).toEqual({ icon: 'mic', title: 'Charla con Lena', small: 'Entrevista · 12:05' });
  const paged = { ...result, place: { ...result.place, thing: 'document' }, at: { kind: 'line', lineId: 'l2', speaker: null, time: null, page: 2 } } as unknown as SearchResult;
  expect(faceOf(paged, work).small).toBe('Documento · página 2');
  expect(saidAs(result.text, result.at)).toBe('Lena: El fanal quedó encendido.');
});

it('opens the thing in Material at its line', () => {
  openResult(result, { work: 'mareas', view: null, partOfConversation: () => null });
  expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/canon', params: expect.objectContaining({ work: 'mareas', doc: 'material/2026-12-01-1.md', line: 'l0061' }) });
});
