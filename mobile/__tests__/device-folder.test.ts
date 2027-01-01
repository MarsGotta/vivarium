// What is this device's own stays out of the documents, which Files shows, and what an earlier build held there is brought over.
import { disk } from '../jest/files-fake';

jest.mock('expo-file-system', () => require('../jest/files-fake').files);

const { deviceFolder } = require('../src/platform/device-folder') as typeof import('../src/platform/device-folder');

const OLD = 'device-container/Documents/device';
const HOME = 'device-container/Library/Application Support/device';
const held = (files: Record<string, string>) => {
  disk.clear();
  for (const [path, text] of Object.entries(files)) disk.set(path, text);
};
const all = () => Object.fromEntries(disk);

it('is in the container’s own support folder, and nothing is brought where there was nothing', () => {
  held({});
  expect(deviceFolder().uri).toBe(HOME);
  expect(all()).toEqual({});
});

it('moves the old folder whole, with its recordings, before anything reads it', () => {
  held({ [`${OLD}/held-notes.json`]: 'notas', [`${OLD}/recordings/tidewater--1.caf`]: 'voz' });
  expect(deviceFolder().uri).toBe(HOME);
  expect(all()).toEqual({ [`${HOME}/held-notes.json`]: 'notas', [`${HOME}/recordings/tidewater--1.caf`]: 'voz' });
});

it('with both there, brings only what the new one lacks, deletes nothing and leaves nothing in the documents', () => {
  jest.spyOn(Date, 'now').mockReturnValue(7);
  held({ [`${OLD}/held-notes.json`]: 'viejas', [`${OLD}/recordings/tidewater--1.caf`]: 'voz', [`${HOME}/held-notes.json`]: 'nuevas' });
  deviceFolder();
  expect(all()).toEqual({
    [`${HOME}/held-notes.json`]: 'nuevas',
    [`${HOME}/recordings/tidewater--1.caf`]: 'voz',
    'device-container/Library/Application Support/device-before-7/held-notes.json': 'viejas',
  });
});
