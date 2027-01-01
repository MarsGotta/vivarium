import { readFileSync } from 'node:fs';
import { join } from 'node:path';

type Written = Map<string, string>;
const mockWritten: Written = new Map();
let mockExists = false;

jest.mock('expo-file-system', () => {
  class Directory {
    uri: string;
    constructor(...parts: Array<string | { uri: string }>) {
      this.uri = `file://${parts.map((part) => (typeof part === 'string' ? part : part.uri.replace('file://', ''))).join('/')}`;
    }
    get exists() {
      return mockExists;
    }
    create() {
      mockExists = true;
    }
  }
  class File {
    path: string;
    parentDirectory = { create: () => undefined };
    constructor(directory: { uri: string }, ...parts: string[]) {
      this.path = [directory.uri.replace('file://', ''), ...parts].join('/');
    }
    create() {}
    // `write` would be done some time after the engine opens the folder.
    writeSync(text: string) {
      mockWritten.set(this.path.split('/').slice(3).join('/'), text);
    }
  }
  return { Directory, File, Paths: { document: { uri: 'file:///Documents' } } };
});

function prepare(flag: string | undefined): string {
  mockWritten.clear();
  mockExists = false;
  const before = process.env.EXPO_PUBLIC_E2E;
  if (flag === undefined) delete process.env.EXPO_PUBLIC_E2E;
  else process.env.EXPO_PUBLIC_E2E = flag;
  let folder = '';
  jest.isolateModules(() => {
    folder = (require('../src/space/space') as typeof import('../src/space/space')).prepareSpace();
  });
  if (before === undefined) delete process.env.EXPO_PUBLIC_E2E;
  else process.env.EXPO_PUBLIC_E2E = before;
  return folder;
}

describe('the author space on first launch', () => {
  it('starts empty in a normal build: the marker and nothing else, in a folder named for no one', () => {
    const folder = prepare(undefined);
    expect(folder).toBe('/Documents/Espacio de autoría');
    expect([...mockWritten.keys()]).toEqual(['vivarium.yml']);
    expect(mockWritten.get('vivarium.yml')).toBe('vivarium: 1\nkind: author-space\n');
    expect(folder).not.toContain('Montero');
  });

  it('copies the invented fixture only in a build made with the flag', () => {
    prepare('1');
    expect(mockWritten.has('vivarium.yml')).toBe(true);
    expect(mockWritten.size).toBeGreaterThan(5);
  });

  it('keeps the fixture behind the flag in the source, so a normal build leaves it out of the bundle', () => {
    const source = readFileSync(join(__dirname, '../src/space/space.ts'), 'utf8');
    const reads = source.split('\n').filter((line) => line.includes('e2e/fixture'));
    expect(reads).toHaveLength(1);
    expect(source).toContain("process.env.EXPO_PUBLIC_E2E === '1'");
    expect(source).not.toContain('generated/space-fixture');
    expect(source).not.toContain('Lía');
  });
});
