// All that can happen to a part while she writes in it, in any order: the real session and saver over an engine and a page that behave
// as theirs do. Whatever comes first, each word the page has said is in the file of its part, in a version, on the device or in the app's
// memory, and never in the file of another part; and what another hand wrote goes from its file only into a version.
// A failure names the seed of its order: `SEED=31 RUNS=1 pnpm exec jest part-orders` runs that one alone.
import { disk } from '../jest/files-fake';
import type { EditorHandle, Held, Shown } from '../src/editor/EditorView';
import { wordsOf } from '../src/space/held-words';
import type { Block, BlockEdit } from '../src/platform/blocks';
import { PartSession } from '../src/features/writing/part-session';

jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('../src/features/writing/part-bridge', () => ({ savedFrom: (outcome: unknown) => outcome }));

/** A text as the only block of its part, named by the round it was opened in. */
const blocks = (text: string, names: number): Block[] => [{ kind: 'paragraph', id: `${names}`, runs: [{ text, bold: false, italic: false } as never] }];
const textOf = ([block]: readonly Block[]): string => (block as Extract<Block, { kind: 'paragraph' }>).runs[0]!.text;
const namesOf = ([block]: readonly Block[]): number => Number(block!.id);

/** The engine: the files, and the one part it has open, whose blocks have the names of the round it was opened in. */
class Engine {
  files = new Map([['a.md', 'A'], ['b.md', 'B']]);
  deleted = new Map<string, string>();
  versions: string[] = [];
  /** What it has written in each file and is in no version yet: only the last text of each. */
  private waits = new Map<string, string>();
  open: { part: string; base: string; names: number } | null = null;
  full = false;
  locked = false;
  private rounds = 0;

  openPart = (_work: string, part: string) => {
    const revision = this.partStamp('w', part).revision;
    if (this.open?.part !== part || this.open.base !== revision) this.open = { part, base: revision, names: (this.rounds += 1) };
    const blocksJson = JSON.stringify(blocks(revision, this.open.names));
    return { id: part, label: part, gender: 'feminine', status: 'draft', locked: this.locked, blocksJson, verse: false, words: 1, readingMinutes: 1, revision, modifiedAt: 0 };
  };
  openPlace = () => this.open && JSON.stringify({ work: 'w', part: this.open.part });
  partStamp = (_work: string, part: string) => {
    const text = this.files.get(part);
    if (text === undefined) throw new Error('not found');
    return { revision: text, modifiedAt: 0 };
  };
  savePart = (_work: string, part: string, edits: string, revision: string, keepMine: boolean) => {
    const text = this.edited(part, edits);
    if (this.locked) return { result: 'locked' };
    if (this.full || !this.files.has(part)) return { result: 'failed', detail: 'no space left on device' };
    if (this.files.get(part) !== revision || (!keepMine && this.open!.base !== revision)) return { result: 'conflict' };
    this.write(part, text);
    this.open!.base = text;
    return { result: 'saved', revision: text, readingMinutes: 1 };
  };
  keepUnsavedText = (_work: string, part: string, edits: string) => this.versions.push(this.edited(part, edits)) > 0;
  recoverPart = (_work: string, part: string) => {
    if (!this.deleted.has(part)) return { tag: 'Failed', inner: { detail: 'not found' } };
    this.write(part, this.deleted.get(part)!);
    return { tag: 'Done', inner: { json: 'null' } };
  };
  recordVersion = () => {
    this.versions.push(...this.waits.values());
    this.waits.clear();
  };
  linkedSpace = () => 'el-mac';

  write(part: string, text: string): void {
    this.files.set(part, text);
    this.waits.set(part, text);
  }

  private edited(part: string, edits: string): string {
    if (this.open?.part !== part) throw new Error('the branch is not the open one');
    const text = JSON.parse(edits) as Block[];
    if (namesOf(text) !== this.open.names) throw new Error('the edit refers to a block the document does not have');
    return textOf(text);
  }
}

/** The page, which takes its time to load and may take it to answer. */
class Page {
  text = '';
  private names = 0;
  private has: Shown | null = null;
  private given: Shown | null = null;
  private loading: ReturnType<typeof setTimeout> | undefined;
  /** The names it was sent while it loaded, which it takes after its text. */
  private renamed: number | null = null;
  private slow = false;
  private asked: { resolve: (held: Held) => void; reject: (error: Error) => void }[] = [];

  /** Whether she sees her text in it. */
  get shows(): boolean {
    return this.has !== null;
  }
  held(): Held {
    return { edits: blocks(this.text, this.names) as unknown as BlockEdit[], typed: 1, review: null as never, shown: this.has };
  }
  show(shown: Shown): void {
    if (shown === this.given) return;
    this.given = shown;
    if (!this.loading) this.take();
  }
  private take(): void {
    if (!this.given) return;
    this.has = this.given;
    this.text = textOf(this.given.blocks);
    this.names = this.renamed ?? namesOf(this.given.over ?? this.given.blocks);
    this.renamed = null;
  }
  answers(at: 'once' | 'later'): void {
    this.slow = at === 'later';
    if (!this.slow && !this.loading) this.asked.splice(0).forEach(({ resolve }) => resolve(this.held()));
  }
  /** iOS ends its process: it loads again, empty until it has the text. */
  ends(): void {
    this.asked.splice(0).forEach(({ reject }) => reject(new Error('the editor page was closed by the system')));
    this.has = null;
    clearTimeout(this.loading);
    this.loading = setTimeout(() => {
      this.loading = undefined;
      this.take();
      this.answers(this.slow ? 'later' : 'once');
    }, 300);
  }
  readonly handle = {
    send: (message: { type: string; blocks: Block[] }) => {
      if (message.type !== 'renumber') return;
      if (this.loading) this.renamed = namesOf(message.blocks);
      else this.names = namesOf(message.blocks);
    },
    edits: () => (this.slow || this.loading ? new Promise((resolve, reject) => void this.asked.push({ resolve, reject })) : Promise.resolve(this.held())),
  } as unknown as EditorHandle;
}

type Whose = 'a' | 'b';
const whose = (part: string): Whose => (part.endsWith('a.md') ? 'a' : 'b');
const wordsIn = (text: string | undefined): string[] => text?.split(' ') ?? [];
/** What a part says, wherever its file is. */
const wordsOfPart = (files: ReadonlyMap<string, string>, of: Whose): string[] => [...files].flatMap(([part, text]) => (whose(part) === of ? wordsIn(text) : []));

/** The writing screen, as `useOpenPart` and React do for the session. */
class Screen {
  page = new Page();
  readonly session: PartSession;
  /** What she was asked each time it was drawn, over which part. */
  readonly drawn: (readonly [part: string | undefined, theirs: PartSession['theirs']])[] = [];
  private drawing = false;
  private last: readonly unknown[] = [];

  constructor(engine: Engine, public asks: string) {
    this.session = new PartSession(engine as never, {
      page: () => this.page.handle,
      asked: () => ({ work: 'w', part: this.asks }),
      go: ({ part }) => this.goTo(part),
      changed: () => this.draw(),
    });
    this.draw();
  }
  goTo(part: string): void {
    this.asks = part;
    this.draw();
  }
  readAgain(): void {
    void this.session.look();
    this.session.ask();
  }
  private draw(): void {
    if (this.drawing) return;
    this.drawing = true;
    void Promise.resolve().then(() => {
      this.drawing = false;
      const { opened, saver, place, theirs } = this.session;
      this.drawn.push([place.current?.part, theirs]);
      // Without the part there is a line of text in its place, and no page.
      if (opened && 'part' in opened) this.page.show(opened.shown);
      else this.page = new Page();
      const [asks, current, changed] = this.last;
      this.last = [this.asks, saver.current, saver.current?.changedOutside];
      if (this.last[0] !== asks) void this.session.open();
      if (this.last[1] !== current || this.last[2] !== changed) this.session.ask();
    });
  }
}

class World {
  engine = new Engine();
  screen = new Screen(this.engine, 'a.md');
  /** Where each part is now. */
  private at: Record<Whose, string> = { a: 'a.md', b: 'b.md' };
  /** What she typed, in which part; and what the page has not said yet, which goes with it. */
  private hers: { word: string; in: Whose; said: boolean }[] = [];
  private theirs = new Set<string>();
  private count = 0;
  private pause: ReturnType<typeof setTimeout> | undefined;

  constructor(private readonly random: () => number) {}

  readonly events: readonly (readonly [string, number, () => void | Promise<void>])[] = [
    ['she types', 10, () => this.type()],
    ['time goes by', 8, () => jest.advanceTimersByTime([100, 450, 1500, 2500, 6000][Math.floor(this.random() * 5)]!)],
    ['another hand writes', 2, () => this.anotherHand()],
    ['the disk is full, or has room again', 2, () => void (this.engine.full = !this.engine.full)],
    ['the part is locked, or open again', 1, () => void (this.engine.locked = !this.engine.locked)],
    ['the engine lets it go', 2, () => void (this.engine.open = null)],
    ['another screen opens the other part, and goes', 1, () => this.another()],
    ['a sync moves it', 2, () => this.move()],
    ['it is deleted', 1, () => this.remove()],
    ['the works are read again', 2, () => this.screen.readAgain()],
    ['she opens the other part', 2, () => this.screen.goTo(whose(this.screen.asks) === 'a' ? this.at.b : this.at.a)],
    ['she leaves the screen', 1, () => void this.screen.session.leave()],
    ['the app leaves', 1, () => this.leaves()],
    ['the app is closed', 1, () => this.close()],
    ['iOS ends the page', 1, () => this.endPage()],
    ['the page is slow to answer', 1, () => this.screen.page.answers('later')],
    ['the page answers', 3, () => this.screen.page.answers('once')],
    ['she chooses', 3, () => this.choose()],
  ];

  private type(): void {
    const { page, session } = this.screen;
    if (!page.shows || !session.place.current) return;
    const word = `h${(this.count += 1)}`;
    page.text += ` ${word}`;
    this.hers.push({ word, in: whose(session.place.current.part), said: false });
    session.saver.current?.edited();
    clearTimeout(this.pause);
    this.pause = setTimeout(() => this.say(), 400);
  }
  private say(): void {
    const { page, session } = this.screen;
    if (page.shows) session.typed(page.held());
    for (const one of this.hers) one.said ||= wordsIn(page.text).includes(one.word);
  }
  private async another(): Promise<void> {
    const { session } = new Screen(this.engine, this.at.b);
    await settle();
    session.close();
  }
  private anotherHand(): void {
    const part = this.at[this.random() < 0.7 ? 'a' : 'b'];
    const text = this.engine.files.get(part);
    if (text === undefined) return;
    const word = `o${(this.count += 1)}`;
    this.theirs.add(word);
    // A sync brings it, a proposal is accepted: it goes through the engine.
    this.engine.write(part, `${text} ${word}`);
  }
  private move(): void {
    const { files, open } = this.engine;
    const [from, to] = this.at.a === 'a.md' ? ['a.md', 'arco/a.md'] : ['arco/a.md', 'a.md'];
    const text = files.get(from!);
    // She may have had it back there meanwhile: nothing goes over a file.
    if (text === undefined || files.has(to!)) return;
    files.delete(from!);
    files.set(to!, text);
    if (open?.part === from) open.part = to!;
    this.at.a = to!;
  }
  private remove(): void {
    const text = this.engine.files.get(this.at.a);
    if (text === undefined) return;
    this.engine.deleted.set(this.at.a, text);
    this.engine.files.delete(this.at.a);
  }
  /** What the page had not said by then goes with it: she typed it less than half a second before. */
  private forgetUnsaid(): void {
    clearTimeout(this.pause);
    this.hers = this.hers.filter((one) => one.said || this.kept(one));
  }
  private endPage(): void {
    this.forgetUnsaid();
    this.screen.page.ends();
    this.screen.session.lost();
  }
  private leaves(): void {
    void this.screen.session.putAway().then(() => this.engine.recordVersion());
  }
  /** It left the front first, as it always does. She opens it again on the same part. */
  private async close(): Promise<void> {
    this.leaves();
    this.forgetUnsaid();
    await settle();
    // Nothing of it goes on.
    this.screen.session.close();
    jest.clearAllTimers();
    this.engine.open = null;
    this.screen = new Screen(this.engine, this.screen.asks);
  }
  private choose(): void {
    const { session } = this.screen;
    if (!session.theirs) return;
    if (session.theirs !== 'gone' && this.random() < 0.5) void session.follow();
    else session.keepMine();
  }

  /** Whether closing the app would leave it somewhere. */
  private kept(one: { word: string; in: Whose }): boolean {
    const held = wordsOf('el-mac').filter(({ part }) => whose(part) === one.in);
    const { files, deleted, versions } = this.engine;
    const texts = [...wordsOfPart(files, one.in), ...wordsOfPart(deleted, one.in), ...versions.flatMap(wordsIn), ...held.flatMap(({ as }) => wordsIn(textOf(as.blocks)))];
    return texts.includes(one.word);
  }
  check(): void {
    const { page, session } = this.screen;
    const place = session.place.current;
    const { words } = session as unknown as { words: Block[] | null };
    const here = [...(page.shows ? wordsIn(page.text) : []), ...(words ? wordsIn(textOf(words)) : [])];
    for (const one of this.hers) {
      const inHand = place !== null && whose(place.part) === one.in && here.includes(one.word);
      if (!inHand && !this.kept(one)) throw new Error(`${one.word} is nowhere`);
      if (wordsOfPart(this.engine.files, one.in === 'a' ? 'b' : 'a').includes(one.word)) throw new Error(`${one.word} is in the other part`);
    }
    const { files, deleted, versions } = this.engine;
    const texts = [...files.values(), ...deleted.values(), ...versions].flatMap(wordsIn);
    for (const word of this.theirs) if (!texts.includes(word)) throw new Error(`${word}, of another hand, is nowhere`);
  }
  /** How everything is, to read a failure. */
  toString(): string {
    const { page, session, asks } = this.screen;
    const { saver, place, theirs } = session;
    const { words } = session as unknown as { words: Block[] | null };
    const held = wordsOf('el-mac').map(({ part, as }) => [part, textOf(as.blocks)]);
    const { files, open, versions } = this.engine;
    return JSON.stringify({
      files: Object.fromEntries(files), open, page: page.shows && page.text, asks, place: place.current?.part, words: words && textOf(words),
      saver: saver.current && [saver.current.state, saver.current.refusal, saver.current.changedOutside, saver.current.revision], theirs, versions, held,
    });
  }
}

/** The same numbers for the same seed. */
function numbers(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
}

const settle = async () => { for (let i = 0; i < 40; i += 1) await Promise.resolve(); };

/** One order of events, as its seed says. */
async function runs(seed: number, length: number): Promise<void> {
  disk.clear();
  jest.clearAllTimers();
  const random = numbers(seed);
  const world = new World(random);
  await settle();
  const log: string[] = [];
  const weights = world.events.reduce((sum, [, weight]) => sum + weight, 0);
  for (let step = 0; step < length; step += 1) {
    let left = random() * weights;
    const [name, , happens] = world.events.find(([, weight]) => (left -= weight) < 0)!;
    await happens();
    await settle();
    log.push(`${name}: ${world}`);
    try {
      world.check();
    } catch (error) {
      throw new Error(`seed ${seed}, step ${step}: ${String(error)}\n${log.slice(-Number(process.env.LAST ?? 8)).join('\n')}`);
    }
  }
}

beforeAll(() => { (globalThis as unknown as { window: unknown }).window ??= globalThis; });
beforeEach(() => void jest.useFakeTimers());
afterEach(() => void jest.useRealTimers());

it('loses no word of hers, and puts none in another part, in whatever order things happen', async () => {
  const first = Number(process.env.SEED ?? 1);
  for (let seed = first; seed < first + Number(process.env.RUNS ?? 1000); seed += 1) await runs(seed, 40);
});

it('asks nothing of the part she left, whose file was gone, over the next one', async () => {
  disk.clear();
  const engine = new Engine();
  const screen = new Screen(engine, 'a.md');
  await settle();
  screen.page.text += ' h1';
  screen.session.saver.current!.edited();
  engine.files.delete('a.md');
  jest.advanceTimersByTime(2500);
  await settle();
  expect(screen.session.theirs).toBe('gone');
  screen.goTo('b.md');
  await settle();
  expect(screen.drawn.filter(([part, theirs]) => part === 'b.md' && theirs)).toEqual([]);
  expect(screen.session.place.current?.part).toBe('b.md');
});
