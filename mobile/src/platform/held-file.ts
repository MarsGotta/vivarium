// What she wrote and no file of hers holds yet, as a list in a file of the device: beside the space and never in it, so that closing
// the app loses none of it and none of it travels.
import { File } from 'expo-file-system';

import { isOf } from './held';
import { deviceFolder } from './device-folder';
import { gaveUp } from './record';

export class HeldFile<Held> {
  /** The last list when the disk had no room for it: it is still the one that counts, as long as the app lives. */
  private refused: readonly Held[] | null = null;
  private readonly listeners = new Set<() => void>();
  /** The list as it was last read or written, for what draws it. */
  private last: readonly Held[] | null = null;

  constructor(private readonly name: string) {}

  /** For what draws it: `shown` is the same list until one changes. */
  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  readonly shown = (): readonly Held[] => (this.last ??= this.read());

  read(): Held[] {
    if (this.refused) return [...this.refused];
    const held = this.whole(this.file('-new')) ?? this.whole(this.file());
    if (!held) this.putAside();
    return held ?? [];
  }

  /** Whether it is on the device. */
  write(all: readonly Held[]): boolean {
    const held = this.put(all);
    this.last = all;
    this.listeners.forEach((listener) => listener());
    return held;
  }

  private put(all: readonly Held[]): boolean {
    try {
      this.replace(all);
      this.refused = null;
      return true;
    } catch {
      this.refused = all;
      gaveUp(`${this.name}-write`);
      return false;
    }
  }

  /**
   * The list is written whole in a file of its own, which then takes the place of the last one: closing the app halfway, or a full
   * disk, leaves one of the two.
   */
  private replace(all: readonly Held[]): void {
    const [file, next] = [this.file(), this.file('-new')];
    if (all.length === 0 && !file.exists && !next.exists) return;
    if (!next.exists) next.create({ intermediates: true });
    next.writeSync(JSON.stringify(all));
    next.moveSync(file, { overwrite: true });
  }

  private file(which = ''): File {
    return new File(deviceFolder(), `${this.name}${which}.json`);
  }

  private whole(file: File): Held[] | null {
    try {
      return file.exists ? (JSON.parse(file.textSync()) as Held[]) : null;
    } catch {
      return null;
    }
  }

  /** What cannot be read is kept under another name: the next list does not take its place. */
  private putAside(): void {
    try {
      const file = this.file();
      if (!file.exists) return;
      gaveUp(`${this.name}-read`);
      file.moveSync(this.file(`-unreadable-${Date.now()}`));
    } catch {
      // It stays where it was.
    }
  }
}

/** One held text for each document of a work: `Doc` is the field that says which. */
export class HeldTexts<Held extends { readonly space: string | null; readonly work: string }, Doc extends keyof Held> {
  private readonly file: HeldFile<Held>;

  constructor(name: string, private readonly doc: Doc) {
    this.file = new HeldFile(name);
  }

  all(): Held[] {
    return this.file.read();
  }

  get subscribe(): HeldFile<Held>['subscribe'] {
    return this.file.subscribe;
  }

  get shown(): HeldFile<Held>['shown'] {
    return this.file.shown;
  }

  /** What waits for the texts of a space. */
  of(space: string | null): Held[] {
    return this.all().filter((one) => isOf(one, space));
  }

  /** The space is gone from the device, and what waited for it goes with it. */
  forget(space: string | null): void {
    this.file.write(this.all().filter((one) => !isOf(one, space)));
  }

  find(place: Pick<Held, 'space' | 'work' | Doc>): Held | null {
    return this.all().find((one) => this.same(one, place)) ?? null;
  }

  hold(text: Held): boolean {
    return this.file.write([...this.all().filter((one) => !this.same(one, text)), text]);
  }

  /** The two documents have changed places, and what waits for each goes with it. */
  swap(one: Pick<Held, 'space' | 'work' | Doc>, other: Pick<Held, 'space' | 'work' | Doc>): void {
    this.file.write(this.all().map((text) => (this.same(text, one) ? { ...text, ...other } : this.same(text, other) ? { ...text, ...one } : text)));
  }

  /** The document of `from` is at `to` by now: what waits for it goes with it, unless something waits there already. Whether it went. */
  follow(from: Pick<Held, 'space' | 'work' | Doc>, to: Pick<Held, 'space' | 'work' | Doc>): boolean {
    const goes = this.find(from) !== null && this.find(to) === null;
    if (goes) this.swap(from, to);
    return goes;
  }

  /** Whether there was one. */
  drop(place: Pick<Held, 'space' | 'work' | Doc>): boolean {
    const texts = this.all();
    const others = texts.filter((one) => !this.same(one, place));
    if (others.length === texts.length) return false;
    this.file.write(others);
    return true;
  }

  private same(one: Held, place: Pick<Held, 'space' | 'work' | Doc>): boolean {
    return isOf(one, place.space) && one.work === place.work && one[this.doc] === place[this.doc];
  }
}
