// The device's files as the tests need them: held in memory, by their path, so that what is written is read back.
export const disk = new Map<string, string>();

/** What the disk does to the next writes: takes half of the text and fails, as a full one, or all of it and fails to move it. */
export const fault: { at: 'write' | 'move' | null } = { at: null };

const path = (parts: readonly (string | { uri: string })[]): string => parts.map((part) => (typeof part === 'string' ? part : part.uri)).join('/');

/** A folder is there while a file is under it; moving one moves what it holds. */
class Directory {
  readonly uri: string;
  constructor(...parts: (string | { uri: string })[]) {
    this.uri = path(parts);
  }
  get name(): string {
    return this.uri.split('/').at(-1) ?? '';
  }
  get parentDirectory(): Directory {
    return new Directory(this.uri.split('/').slice(0, -1).join('/') || 'device-container');
  }
  get exists(): boolean {
    return [...disk.keys()].some((key) => key.startsWith(`${this.uri}/`));
  }
  create(): void {}
  list(): (Directory | File)[] {
    const under = [...disk.keys()].filter((key) => key.startsWith(`${this.uri}/`)).map((key) => key.slice(this.uri.length + 1));
    const names = [...new Set(under.map((rest) => rest.split('/')[0]!))];
    return names.map((name) => (under.includes(name) ? new File(this, name) : new Directory(this, name)));
  }
  moveSync(to: { uri: string }): void {
    for (const key of [...disk.keys()].filter((one) => one.startsWith(`${this.uri}/`))) moved(key, `${to.uri}${key.slice(this.uri.length)}`);
  }
}

function moved(from: string, to: string): void {
  disk.set(to, disk.get(from)!);
  disk.delete(from);
}

class File {
  readonly uri: string;
  constructor(...parts: (string | { uri: string })[]) {
    this.uri = path(parts);
  }
  get name(): string {
    return this.uri.split('/').at(-1) ?? '';
  }
  get exists(): boolean {
    return disk.has(this.uri);
  }
  create(): void {
    disk.set(this.uri, '');
  }
  textSync(): string {
    return disk.get(this.uri) ?? '';
  }
  /** It is on the disk only some time after the call, and only who waits for it hears that it failed. */
  async write(text: string): Promise<void> {
    await Promise.resolve();
    this.writeSync(text);
  }
  writeSync(text: string): void {
    disk.set(this.uri, fault.at === 'write' ? text.slice(0, text.length / 2) : text);
    if (fault.at === 'write') throw new Error('no space left on device');
  }
  moveSync(to: { uri: string }, options?: { overwrite?: boolean }): void {
    if (disk.has(to.uri) && !options?.overwrite) throw new Error('there is a file there');
    disk.delete(to.uri);
    if (fault.at === 'move') throw new Error('the app was closed');
    moved(this.uri, to.uri);
  }
}

export const files = { Directory, File, Paths: { document: new Directory('device-container/Documents') } };
