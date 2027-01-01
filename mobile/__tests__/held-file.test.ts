// What she wrote and no file of hers holds yet is on the device as soon as it is held, whole, and nothing that cannot be read is
// written over.
import { disk, fault } from '../jest/files-fake';

jest.mock('expo-file-system', () => require('../jest/files-fake').files);
const mockGaveUp: string[] = [];
jest.mock('../src/platform/record', () => ({ gaveUp: (what: string) => void mockGaveUp.push(what) }));

const { HeldFile, HeldTexts } = require('../src/platform/held-file') as typeof import('../src/platform/held-file');

const HOME = 'device-container/Library/Application Support/device';
const texts = new HeldFile<string>('held-texts');
/** As the app reads it after it was closed. */
const afterClosing = () => new HeldFile<string>('held-texts').read();

beforeEach(() => {
  disk.clear();
  fault.at = null;
  mockGaveUp.length = 0;
});

it('holds what she wrote as soon as it is asked to, and lets go of it', () => {
  expect(texts.read()).toEqual([]);
  expect(texts.write(['Vuelve al faro.'])).toBe(true);
  expect(afterClosing()).toEqual(['Vuelve al faro.']);
  expect(texts.write([])).toBe(true);
  expect(afterClosing()).toEqual([]);
});

it('makes no file while there is nothing to hold', () => {
  expect(texts.write([])).toBe(true);
  expect(disk.size).toBe(0);
});

it('keeps what it held when the disk is full, and says that the new words are not on it', () => {
  texts.write(['Vuelve al faro.']);
  fault.at = 'write';
  expect(texts.write(['Vuelve al faro.', 'Sube la marea.'])).toBe(false);
  expect(mockGaveUp).toEqual(['held-texts-write']);
  expect(afterClosing()).toEqual(['Vuelve al faro.']);
});

it('goes on giving back what the disk had no room for while the app lives', () => {
  texts.write(['Vuelve al faro.']);
  fault.at = 'write';
  texts.write(['Vuelve al faro.', 'Sube la marea.']);
  expect(texts.read()).toEqual(['Vuelve al faro.', 'Sube la marea.']);
  fault.at = null;
  expect(texts.write(texts.read())).toBe(true);
  expect(afterClosing()).toEqual(['Vuelve al faro.', 'Sube la marea.']);
});

it('has the last words also when the app is closed halfway through', () => {
  texts.write(['Vuelve al faro.']);
  fault.at = 'move';
  texts.write(['Vuelve al faro.', 'Sube la marea.']);
  fault.at = null;
  expect(afterClosing()).toEqual(['Vuelve al faro.', 'Sube la marea.']);
  expect(texts.write([])).toBe(true);
  expect(afterClosing()).toEqual([]);
});

it('puts aside what it cannot read, and never writes over it', () => {
  jest.spyOn(Date, 'now').mockReturnValue(7);
  disk.set(`${HOME}/held-texts.json`, '["Vuelve al fa');
  expect(texts.read()).toEqual([]);
  texts.write(['Sube la marea.']);
  expect(disk.get(`${HOME}/held-texts-unreadable-7.json`)).toBe('["Vuelve al fa');
  expect(mockGaveUp).toEqual(['held-texts-read']);
  expect(afterClosing()).toEqual(['Sube la marea.']);
});

it('gives back what was held before the space had an id once it has one, and never what is of another', () => {
  const parts = new HeldTexts<{ space: string | null; work: string; part: string; words: string }, 'part'>('held-parts', 'part');
  const faro = { work: 'mareas', part: 'faro.md' };
  parts.hold({ ...faro, space: null, words: 'Vuelve al faro.' });
  expect(parts.find({ ...faro, space: 'the-mac' })?.words).toBe('Vuelve al faro.');
  parts.hold({ ...faro, space: 'the-mac', words: 'Vuelve al faro de noche.' });
  expect(parts.all().map(({ words }) => words)).toEqual(['Vuelve al faro de noche.']);
  expect(parts.find({ ...faro, space: 'another' })).toBeNull();
  expect(parts.find({ ...faro, space: null })).toBeNull();
  parts.hold({ work: 'mareas', part: 'zarpa.md', space: null, words: 'Zarpa.' });
  parts.forget('the-mac');
  expect(parts.all()).toEqual([]);
});
