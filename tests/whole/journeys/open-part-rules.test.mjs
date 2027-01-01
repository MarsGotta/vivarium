// The text of the open part and its file: plain rules (ui/src/rules/writing/open-part.ts), with an editor, a file and a clock the test holds.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';
import { handClock, turn } from '../support/hand-clock.mjs';

const { OpenPart } = await import('../../../ui/src/rules/writing/open-part.ts');

const WORK = 'tidewater';
const PART = 'ch-05-iris/part-2.md';
const START = 1_800_000_000_000;

/** The part open in the editor over its file, which another program writes too. A revision is what the file says. */
function openPart({ keepsVersions = true, now = null } = {}) {
  const clock = handClock(START);
  const world = {
    clock, file: 'El muelle', modifiedAt: START / 1000, screen: 'El muelle', calls: [], kept: [], shown: [],
    // What the engine last read or wrote: a save goes over it, unless she chose to keep hers.
    held: 'El muelle',
    busy: false, onScreen: true, refuses: false, unreadable: false, unopened: false, paragraph: null, answers: {},
  };
  const look = () => ({ id: PART, blocks: [world.file], revision: world.file, modifiedAt: world.modifiedAt });
  const read = () => { world.held = world.file; return look(); };
  /** The engine does what it is asked at once; its answer waits for `hold(name)` to be let go. */
  const answer = async (name, ask) => { world.calls.push(name); const done = ask(); await world.answers[name]; return done; };
  const editor = {
    edits: () => [world.screen],
    acknowledge: () => undefined,
    paragraph: {
      written: () => world.paragraph !== null,
      fits: ([text]) => world.paragraph !== null && text.includes(world.paragraph.place),
      letGo: () => { world.paragraph = null; },
    },
  };
  const show = (view, outside) => {
    world.shown.push({ text: view.blocks[0], outside });
    text.reread(() => {
      world.screen = view.blocks[0];
      // What the editor does with a paragraph open in its Vista: its words go back in the text, which is an edit.
      if (world.paragraph) world.write(world.paragraph.words);
    });
    world.part = { workId: WORK, view, revision: view.revision };
  };
  const text = new OpenPart({
    part: () => world.part,
    editor: () => editor,
    onScreen: () => world.onScreen,
    busy: () => world.busy,
    keepsVersions: () => keepsVersions,
    save: (_, [words], base, keepMine) => answer('save', () => {
      if (world.refuses) return { result: 'failed' };
      if (world.file !== base || (world.held !== base && !keepMine)) return { result: 'conflict' };
      world.written(words);
      return { result: 'saved', revision: words };
    }),
    read: () => answer('read', () => (world.file === null || world.unreadable || world.unopened ? null : read())),
    peek: () => answer('peek', () => (world.file === null ? 'gone' : world.unreadable ? null : look())),
    keep: (_, [words]) => world.kept.push(words),
    show,
    changed: () => undefined,
    now: now ?? clock.now,
  }, clock.timers);
  world.part = { workId: WORK, view: look(), revision: world.file };
  /** The engine writes the file. */
  world.written = (words) => { world.file = words; world.held = words; };
  /** She types at the end of the text. */
  world.write = (words) => { world.screen += words; text.edited(); };
  /** Another program writes the file; the watcher tells it. */
  world.outside = (words) => { world.file = words; world.modifiedAt = clock.now() / 1000; };
  world.tell = async (workId = WORK) => { void text.changedOutside({ workId, branchId: PART, modifiedAt: world.modifiedAt }); await turn(); };
  world.hold = (name) => { const { promise, resolve } = Promise.withResolvers(); world.answers[name] = promise; return async () => { delete world.answers[name]; resolve(); await turn(); }; };
  return { text, world, clock };
}

const count = (world, name) => world.calls.filter((call) => call === name).length;

test('open-part-1 · what she types is saved two seconds after the last key, each time over what the last save left', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  await clock.advance(1500);
  world.write(' a sal');
  await clock.advance(1999);
  assert.equal(world.file, 'El muelle');
  assert.deepEqual([text.typed, text.saved, text.unsaved], [2, 0, true]);
  await clock.advance(1);
  assert.equal(world.file, 'El muelle olía a sal');
  assert.deepEqual([text.typed, text.saved, text.unsaved, text.state], [2, 2, false, 'saved']);
  world.write('.');
  assert.equal(await text.settle(), true, 'leaving saves at once');
  assert.equal(world.file, 'El muelle olía a sal.');
});

test('open-part-2 · a key pressed while the text is being saved is still to be saved, and goes in the next save', async () => {
  const { text, world, clock } = openPart();
  const arrives = world.hold('save');
  world.write(' olía');
  await clock.advance(2000);
  assert.equal(text.saving, true);
  world.write(' a sal');
  await arrives();
  assert.deepEqual([text.saving, text.typed, text.saved, text.unsaved], [false, 2, 1, true]);
  await clock.advance(2000);
  assert.deepEqual([world.file, text.saved, text.unsaved], ['El muelle olía a sal', 2, false]);
});

test('open-part-3 · a save the folder does not take leaves the text unsaved, and the next edit tries again', async () => {
  const { text, world, clock } = openPart();
  world.refuses = true;
  world.write(' olía');
  await clock.advance(2000);
  assert.deepEqual([text.state, text.unsaved, text.conflict], ['unsaved', true, null]);
  assert.equal(await text.settle(), false, 'there is something she must not lose by leaving');
  world.refuses = false;
  world.write(' a sal');
  await clock.advance(2000);
  assert.deepEqual([world.file, text.state, text.unsaved], ['El muelle olía a sal', 'saved', false]);
});

test('open-part-4 · what another program writes is shown, with what is new marked, when nothing of hers is unsaved', async () => {
  const { text, world } = openPart();
  world.outside('El muelle, de noche');
  await world.tell();
  assert.deepEqual(world.shown, [{ text: 'El muelle, de noche', outside: true }]);
  assert.deepEqual([text.conflict, text.unsaved], [null, false]);
  await world.tell();
  assert.equal(world.shown.length, 1, 'told again of what it shows, it stays as it is');
});

test('open-part-5 · with words of hers unsaved she is asked once she stops, nothing is saved meanwhile and her words go into a version', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await world.tell();
  await world.tell();
  await clock.advance(1000);
  assert.equal(text.conflict, null, 'she is still writing');
  world.write(' a sal');
  await clock.advance(1999);
  assert.equal(text.conflict, null);
  await clock.advance(1);
  assert.equal(text.conflict.theirs.revision, 'El muelle, de noche');
  assert.equal(text.conflict.differences, false, 'both are kept, so the question opens with its versions folded');
  assert.deepEqual(world.kept, ['El muelle olía a sal']);
  assert.deepEqual([world.file, count(world, 'save')], ['El muelle, de noche', 1], 'the engine has refused hers: the file is another');
  assert.equal(text.waitsForHer, true);
  const told = world.modifiedAt;
  assert.deepEqual([text.wasAskedAbout(PART, told), text.wasAskedAbout(PART, told)], [true, false], 'the notice does not tell it again');
});

test('open-part-6 · leaving the text asks at once, and she stays', async () => {
  const { text, world } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await world.tell();
  const left = text.settle();
  await turn();
  assert.equal(await left, false);
  assert.deepEqual([text.conflict.theirs.revision, world.file], ['El muelle, de noche', 'El muelle, de noche']);
  const other = openPart();
  other.world.outside('El muelle, de noche');
  other.text.askWhichToKeep();
  await turn();
  assert.equal(await other.text.settle(), false, 'with nothing of hers unsaved the question is still to be answered');
});

test('open-part-7 · a save that finds the file changed asks which to keep, and hers is written over the version she was shown and no other', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  assert.equal(text.conflict.theirs.revision, 'El muelle, de noche');
  world.outside('El muelle, de día');
  await text.keepMine();
  assert.equal(world.file, 'El muelle, de día', 'she had not been shown this one');
  assert.deepEqual([text.conflict.theirs.revision, text.conflict.differences], ['El muelle, de día', true]);
  await text.keepMine();
  assert.equal(world.file, 'El muelle olía');
  assert.deepEqual([text.conflict, text.unsaved, text.typed === text.saved], [null, false, true]);
});

test('open-part-8 · with the question open, a newer change is what it presents, with the differences shown', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  text.showDifferences(false);
  world.outside('El muelle, de día');
  await world.tell();
  assert.deepEqual([text.conflict.theirs.revision, text.conflict.differences], ['El muelle, de día', true]);
  assert.deepEqual(world.kept, ['El muelle olía'], 'the same words of hers go into a version once');
  const older = world.hold('peek');
  world.outside('El muelle, a media tarde');
  await world.tell();
  const newer = world.hold('peek');
  world.outside('El muelle, al alba');
  await world.tell();
  await newer();
  await older();
  assert.equal(text.conflict.theirs.revision, 'El muelle, al alba', 'an answer that comes late does not take the place of a newer one');
});

test('open-part-9 · choosing the other program\'s version shows it and lets hers go; without versions the question shows both at once', async () => {
  const { text, world, clock } = openPart({ keepsVersions: false });
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  assert.equal(text.conflict.differences, true, 'the choice is for good');
  world.paragraph = { place: 'muelle', words: ' olía' };
  await text.followOutside();
  assert.equal(world.screen, 'El muelle, de noche');
  assert.deepEqual([text.conflict, text.unsaved], [null, false]);
});

test('open-part-10 · a change that arrives while an operation holds the editor is looked at when it ends, and none under a root', async () => {
  const { text, world } = openPart();
  world.outside('El muelle, de noche');
  world.busy = true;
  await world.tell();
  assert.equal(count(world, 'read'), 0);
  world.busy = false;
  text.replay();
  await turn();
  assert.equal(world.screen, 'El muelle, de noche');
  world.outside('El muelle, de día');
  const arrives = world.hold('read');
  await world.tell();
  world.busy = true;
  await arrives();
  assert.equal(world.screen, 'El muelle, de noche', 'the operation began while the file was being read');
  world.busy = false;
  text.replay();
  await turn();
  assert.equal(world.screen, 'El muelle, de día');
  world.outside('El muelle, al alba');
  await world.tell('another-work');
  await text.changedOutside({ workId: WORK, branchId: 'ch-05-iris/part-3.md', modifiedAt: world.modifiedAt });
  world.onScreen = false;
  await world.tell();
  assert.equal(world.screen, 'El muelle, de día', 'it is read again when the text comes back');
});

test('open-part-11 · the paragraph she writes in its Vista goes to its place in the file as it is now; with no sure place she is asked', async () => {
  const { text, world, clock } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  world.outside('De noche, el muelle');
  await clock.advance(2000);
  assert.equal(world.screen, 'De noche, el muelle olía');
  assert.deepEqual([text.conflict, text.typed, text.saved], [null, 2, 1], 'her words are an edit of the text as it is now');
  await clock.advance(2000);
  assert.equal(world.file, 'De noche, el muelle olía');
  world.write('.');
  world.outside('De noche, nada');
  await clock.advance(2000);
  assert.equal(text.conflict.theirs.revision, 'De noche, nada');
  assert.equal(world.screen, 'De noche, el muelle olía.');
});

test('open-part-12 · the place of her paragraph is looked for again in the text that is shown: when it is gone by then she is asked', async () => {
  const { text, world, clock } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  world.outside('De noche, el muelle');
  const looked = world.hold('peek');
  await clock.advance(2000);
  world.outside('De noche, nada');
  await looked();
  assert.equal(world.screen, 'El muelle olía');
  assert.equal(text.conflict.theirs.revision, 'De noche, nada');
});

test('open-part-13 · a text read before she saved over it is not shown: her words would go from the screen', async () => {
  const { text, world, clock } = openPart();
  const arrives = world.hold('read');
  const reading = text.readAgain();
  await turn();
  world.write(' olía');
  await clock.advance(2000);
  assert.deepEqual(world.calls, ['read', 'save']);
  await arrives();
  await reading;
  assert.deepEqual([world.screen, world.file], ['El muelle olía', 'El muelle olía']);
});

test('open-part-14 · another write that finds the file changed shows it, or asks when words of hers would go, with nothing saved until she says', async () => {
  const { text, world, clock } = openPart();
  world.outside('El muelle, de noche');
  await text.foundChanged();
  assert.equal(world.screen, 'El muelle, de noche');
  world.write(' olía');
  world.outside('El muelle, de día');
  await text.foundChanged();
  await turn();
  assert.equal(text.conflict.theirs.revision, 'El muelle, de día');
  await clock.advance(5000);
  assert.deepEqual([world.file, count(world, 'save')], ['El muelle, de día', 1], 'the engine refused hers once, and it is not tried again');
});

test('open-part-15 · a question that waited for her to stop is dropped with the text it was about', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await world.tell();
  text.reread(() => { world.screen = 'Otra parte'; });
  await clock.advance(5000);
  assert.deepEqual([text.conflict, text.unsaved, count(world, 'save')], [null, false, 0]);

  world.write(' olía');
  const question = world.hold('peek');
  await clock.advance(2000);
  text.reread(() => { world.screen = 'Otra parte'; });
  await question();
  assert.equal(text.conflict, null, 'nor does the one that was being prepared');
});

test('open-part-16 · a publication takes the words that wait, and the text is saved up to them', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  await text.hold();
  await clock.advance(5000);
  assert.equal(count(world, 'save'), 0, 'nothing is saved while she decides');
  const pending = text.pending();
  assert.deepEqual(pending.edits, ['El muelle olía']);
  world.written('El muelle olía');
  world.part.revision = world.file;
  text.taken(pending);
  text.release();
  assert.deepEqual([text.typed, text.saved, text.unsaved, text.pending()], [1, 1, false, null]);
});

test('open-part-17 · with the file gone there is nothing to choose: the text says it is not saved, and it is saved again where the file is now', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside(null);
  await clock.advance(2000);
  assert.deepEqual([text.conflict, text.state, text.unsaved], [null, 'unsaved', true]);
  world.file = 'El muelle';
  text.goOn();
  await clock.advance(2000);
  assert.deepEqual([world.file, text.state], ['El muelle olía', 'saved']);
});

test('open-part-18 · she answers once: another press while her answer is on its way does nothing', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  const first = world.hold('read');
  void text.followOutside();
  const second = world.hold('read');
  void text.followOutside();
  void text.keepMine();
  await first();
  assert.equal(world.screen, 'El muelle, de noche');
  world.write(', al alba');
  await second();
  assert.equal(world.screen, 'El muelle, de noche, al alba', 'what she types next is hers to keep');
  await clock.advance(2000);
  assert.equal(world.file, 'El muelle, de noche, al alba');
});

test('open-part-19 · keeping hers with two quick presses writes it once, and no question comes back', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  const written = world.hold('save');
  void text.keepMine();
  void text.keepMine();
  await written();
  assert.deepEqual([world.file, text.conflict, text.unsaved], ['El muelle olía', null, false]);
});

test('open-part-20 · the version she chose is not shown in a part that has another file by then', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  const read = world.hold('read');
  void text.followOutside();
  world.part = { ...world.part, view: { ...world.part.view, id: 'ch-05-iris/part-3.md' } };
  await read();
  assert.deepEqual([world.screen, text.unsaved], ['El muelle olía', true]);
  assert.notEqual(text.conflict, null, 'she can answer again');
});

test('open-part-21 · the text is not read again while an operation holds the editor, but once it ends', async () => {
  const { text, world } = openPart();
  world.outside('El muelle, de noche');
  world.busy = true;
  await text.readAgain();
  // Reading a part makes it the one the engine saves: the part being opened could not be saved any more.
  assert.equal(count(world, 'read'), 0);
  world.busy = false;
  text.replay();
  await turn();
  assert.equal(world.screen, 'El muelle, de noche');
});

test('open-part-22 · an operation that begins while the file is read for the paragraph she writes keeps the text it began with', async () => {
  const { text, world, clock } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  await clock.advance(2000);
  world.outside('De noche, el muelle');
  const answers = [world.hold('peek'), world.hold('read')];
  await world.tell();
  // What it writes goes over the revision it began with: a text put in the editor meanwhile would keep the old one.
  world.busy = true;
  for (const arrives of answers) await arrives();
  assert.deepEqual(world.shown, []);
  world.busy = false;
  text.replay();
  await turn();
  assert.deepEqual([world.shown, world.screen], [[{ text: 'De noche, el muelle', outside: false }], 'De noche, el muelle olía']);
  assert.equal(text.conflict, null);
});

test('open-part-23 · what is written in the text while it is published, or while hers is kept, is saved after', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  const pending = text.pending();
  world.write(' a sal');
  world.written(pending.edits[0]);
  world.part.revision = world.file;
  text.taken(pending);
  assert.deepEqual([text.typed, text.saved, text.unsaved], [2, 1, true]);
  await clock.advance(2000);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía a sal', false]);

  world.write('.');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  const written = world.hold('save');
  void text.keepMine();
  // Dictated words that arrive then, for the question covers the text.
  world.write(' Y a brea.');
  await written();
  assert.deepEqual([world.file, text.conflict, text.unsaved], ['El muelle olía a sal.', null, true]);
  await clock.advance(2000);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía a sal. Y a brea.', false]);
});

test('open-part-24 · a change taken back before she was asked about it is not asked about, and her words are saved', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await world.tell();
  // «Deshacer» in the notice: the file says again what hers came from.
  world.outside('El muelle');
  await text.readAgain();
  await clock.advance(2000);
  assert.deepEqual([text.conflict, count(world, 'peek')], [null, 0]);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía', false]);

  world.write(' a sal');
  world.outside('El muelle, de noche');
  await world.tell();
  const question = world.hold('peek');
  await clock.advance(2000);
  world.outside('El muelle olía');
  await text.readAgain();
  await question();
  assert.equal(text.conflict, null, 'the question was being prepared');
  await clock.advance(2000);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía a sal', false]);
});

test('open-part-25 · of two changes one after the other, the last is the one that shows', async () => {
  const { text, world, clock } = openPart();
  const first = world.hold('read');
  world.outside('El muelle, de noche');
  await world.tell();
  const second = world.hold('read');
  world.outside('El muelle, al alba');
  await world.tell();
  await first();
  await second();
  assert.equal(world.screen, 'El muelle, al alba');
  assert.equal(world.part.revision, world.file, 'she can go on writing in it');

  world.write(' olía');
  world.outside('El muelle, de día');
  await clock.advance(2000);
  const chosen = world.hold('read');
  void text.followOutside();
  world.outside('El muelle, a media tarde');
  await world.tell();
  await chosen();
  await turn();
  assert.deepEqual([world.screen, text.conflict], ['El muelle, a media tarde', null], 'nothing of hers is left to ask about');
});

test('open-part-26 · words she begins while the file is being read are asked about once she stops, too', async () => {
  const { text, world, clock } = openPart();
  const arrives = world.hold('read');
  world.outside('El muelle, de noche');
  await world.tell();
  world.write(' olía');
  await arrives();
  await clock.advance(1500);
  assert.equal(text.conflict, null, 'the question does not take the caret from her');
  await clock.advance(500);
  assert.deepEqual([text.conflict.theirs.revision, world.file], ['El muelle, de noche', 'El muelle, de noche']);
});

test('open-part-27 · a file that cannot be read when her paragraph is to go in it: she is asked, and nothing is said to be saved', async () => {
  const { text, world, clock } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  world.outside('De noche, el muelle');
  const looked = world.hold('peek');
  await clock.advance(2000);
  world.unreadable = true;
  await looked();
  assert.deepEqual([text.conflict?.theirs, text.unsaved, text.waitsForHer], [null, true, true]);
  world.unreadable = false;
  await text.followOutside();
  assert.deepEqual([world.screen, text.conflict], ['De noche, el muelle', null]);
});

test('open-part-28 · the version she chose cannot be read: she is asked again with what the file holds now, and nothing is asked with no file', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  world.unreadable = true;
  await text.followOutside();
  assert.deepEqual([text.conflict?.theirs, world.screen], [null, 'El muelle olía']);
  world.file = null;
  await text.followOutside();
  assert.deepEqual([text.conflict, text.state, text.unsaved], [null, 'unsaved', true], 'the notice says that the file is not there');
});

test('open-part-29 · a change in the part that is being opened is looked at once it is open', async () => {
  const { text, world } = openPart();
  const NEXT = 'ch-05-iris/part-3.md';
  world.busy = true;
  await text.changedOutside({ workId: WORK, branchId: NEXT, modifiedAt: world.modifiedAt });
  world.part = { workId: WORK, view: { id: NEXT }, revision: 'La marea' };
  world.outside('La marea, de noche');
  world.busy = false;
  text.replay();
  await turn();
  assert.deepEqual(world.shown, [{ text: 'La marea, de noche', outside: true }]);
});

test('open-part-30 · her paragraph is in the file already and another program takes it out: she is asked, always about the last version', async () => {
  const { text, world, clock } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  await clock.advance(2000);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía', false]);
  const question = world.hold('peek');
  world.outside('De noche');
  await world.tell();
  // The file has another name meanwhile: it does not hold her paragraph yet.
  text.goOn();
  await question();
  assert.equal(text.conflict?.theirs.revision, 'De noche');
  assert.deepEqual(world.kept, ['El muelle olía']);
  world.outside('Al alba');
  await world.tell();
  assert.equal(text.conflict.theirs.revision, 'Al alba');
  world.write(' a sal');
  text.goOn();
  await clock.advance(4000);
  assert.deepEqual([world.file, count(world, 'save')], ['Al alba', 1], 'nothing is saved until she says');
});

test('open-part-31 · hers is not written because the folder does not take it: the question stays, and it is written when she asks again', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  world.refuses = true;
  await text.keepMine();
  assert.deepEqual([text.conflict?.theirs.revision, text.state, text.unsaved], ['El muelle, de noche', 'unsaved', true]);
  world.refuses = false;
  await text.keepMine();
  assert.deepEqual([world.file, text.conflict, text.state], ['El muelle olía', null, 'saved']);
});

test('open-part-32 · a file that cannot be read when another program has changed it leaves the text as it is', async () => {
  const { text, world } = openPart();
  world.outside('El muelle, al alba');
  world.unreadable = true;
  await world.tell();
  await text.readAgain();
  assert.deepEqual([world.screen, world.shown, text.conflict], ['El muelle', [], null]);
});

test('open-part-33 · the file is not read while her paragraph is being saved, nor at all once she is in another part', async () => {
  const { world, clock } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  const saved = world.hold('save');
  await clock.advance(2000);
  world.outside('De noche, el muelle olía');
  await world.tell();
  assert.equal(count(world, 'read'), 0);
  world.part = { workId: WORK, view: { id: 'ch-05-iris/part-3.md' }, revision: 'La marea' };
  await saved();
  assert.equal(count(world, 'read'), 0, 'reading it would leave the part she is in now without its saves');
});

test('open-part-34 · asked with nothing of hers unsaved, the change that arrives meanwhile does not answer for her', async () => {
  const { text, world } = openPart();
  world.outside('El muelle, de noche');
  const question = world.hold('peek');
  text.askWhichToKeep();
  await world.tell();
  await question();
  assert.deepEqual([text.conflict?.theirs.revision, world.shown], ['El muelle, de noche', []]);
  const looked = world.calls.length;
  await text.readAgain();
  assert.equal(world.calls.length, looked, 'the question on the screen is told of every change: it needs no other reading');
});

test('open-part-35 · told late of a change her text has already, what she has written since is saved as ever and she is asked nothing', async () => {
  const { text, world, clock } = openPart();
  world.outside('El muelle, de noche');
  await text.readAgain();
  world.write(' olía');
  await world.tell();
  await clock.advance(2000);
  assert.deepEqual([text.conflict, text.unsaved, world.file], [null, false, 'El muelle, de noche olía']);
  world.write(' a sal');
  await world.tell();
  assert.equal(await text.settle(), true, 'nor does it keep her from leaving the text');
  await clock.advance(5000);
  assert.deepEqual([text.conflict, world.file], [null, 'El muelle, de noche olía a sal']);
  assert.equal(text.wasAskedAbout(PART), false, 'the notice has still to tell it');
});

test('open-part-36 · words she begins while the file is read again, or another write is refused, are saved when the file holds what she had', async () => {
  const { text, world, clock } = openPart();
  const arrives = world.hold('read');
  const reading = text.readAgain();
  await turn();
  world.write(' olía');
  await arrives();
  await reading;
  await clock.advance(2000);
  assert.deepEqual([text.conflict, world.file], [null, 'El muelle olía']);
  world.write(' a sal');
  await text.foundChanged();
  assert.deepEqual([text.conflict, text.unsaved, world.file], [null, false, 'El muelle olía a sal']);
});

test('open-part-37 · the file has another name by the time she would be told that it is gone: nothing is said, and hers is saved there', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside(null);
  const looked = world.hold('peek');
  await clock.advance(2000);
  world.outside('El muelle');
  text.goOn();
  await looked();
  assert.deepEqual([text.conflict, text.state], [null, 'saved']);
  await clock.advance(2000);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía', false]);
});

test('open-part-38 · what another program writes once hers is in the file shows, though it is told before the save has answered', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  const answered = world.hold('save');
  await clock.advance(2000);
  world.outside('El muelle olía, de noche');
  await world.tell();
  await answered();
  await clock.advance(2000);
  assert.deepEqual([world.screen, text.unsaved, text.conflict], ['El muelle olía, de noche', false, null]);
});

test('open-part-39 · the question comes two seconds after her last key whatever the clock of the Mac says, and though the file goes on changing', async () => {
  const stopped = openPart({ now: () => START });
  stopped.world.write(' olía');
  stopped.world.outside('El muelle, de noche');
  await stopped.world.tell();
  await stopped.clock.advance(2000);
  assert.equal(stopped.text.conflict?.theirs.revision, 'El muelle, de noche');

  const { text, world, clock } = openPart();
  world.write(' olía');
  for (const moment of ['de noche', 'al alba', 'de día']) {
    world.outside(`El muelle, ${moment}`);
    await world.tell();
    await clock.advance(700);
  }
  assert.equal(text.conflict?.theirs.revision, 'El muelle, de día');
});

test('open-part-40 · a save that is refused when she has begun to write again does not take the caret from her: she is asked once she stops', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  const refused = world.hold('save');
  await clock.advance(2000);
  world.write(' a sal');
  await refused();
  await clock.advance(1999);
  assert.equal(text.conflict, null);
  await clock.advance(1);
  assert.equal(text.conflict?.theirs.revision, 'El muelle, de noche');
  assert.deepEqual(world.kept, ['El muelle olía a sal']);

  const leaving = openPart();
  leaving.world.write(' olía');
  leaving.world.outside('El muelle, de noche');
  const late = leaving.world.hold('save');
  await leaving.clock.advance(2000);
  leaving.world.write(' a sal');
  const left = leaving.text.settle();
  await late();
  assert.equal(await left, false, 'she stays, for her words are not in the file');
  await leaving.clock.advance(2000);
  assert.equal(leaving.text.conflict?.theirs.revision, 'El muelle, de noche');
});

test('open-part-41 · a question being prepared is not lost when the file cannot be read, nor asked when the file holds what hers came from', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  const question = world.hold('peek');
  await clock.advance(2000);
  world.unreadable = true;
  await text.readAgain();
  await question();
  assert.deepEqual([text.conflict?.theirs, text.waitsForHer], [null, true]);

  const other = openPart();
  other.world.outside(null);
  other.text.askWhichToKeep();
  await turn();
  assert.deepEqual([other.text.conflict, other.text.state], [null, 'unsaved'], 'its file is not there');
  other.world.outside('El muelle');
  await other.text.readAgain();
  assert.deepEqual([other.text.conflict, other.text.state], [null, 'saved']);
  other.world.write(' olía');
  await other.clock.advance(2000);
  assert.equal(other.world.file, 'El muelle olía');
});

test('open-part-42 · leaving the text waits for the file that is being read: the engine saves the part it read last', async () => {
  const { text, world } = openPart();
  world.outside('El muelle, de noche');
  const arrives = world.hold('read');
  await world.tell();
  let left = false;
  void text.settle().then(() => { left = true; });
  await turn();
  assert.equal(left, false);
  await arrives();
  assert.deepEqual([left, world.screen], [true, 'El muelle, de noche']);
});

test('open-part-43 · words the folder did not take are tried again when another program touches the file, and are not said to be saved before', async () => {
  const { text, world, clock } = openPart();
  world.refuses = true;
  world.write(' olía');
  await clock.advance(2000);
  await text.readAgain();
  assert.deepEqual([text.state, text.unsaved], ['unsaved', true]);
  await clock.advance(2000);
  world.refuses = false;
  await world.tell();
  await clock.advance(2000);
  assert.deepEqual([world.file, text.state, text.unsaved], ['El muelle olía', 'saved', false]);
});

test('open-part-44 · a change told while the question is being prepared goes in it, though nothing can be saved: the publication was refused', async () => {
  const { text, world } = openPart();
  world.write(' olía');
  await text.hold();
  world.outside('El muelle, de noche');
  const question = world.hold('peek');
  await text.foundChanged();
  world.outside('El muelle, al alba');
  await world.tell();
  await question();
  assert.equal(text.conflict?.theirs.revision, 'El muelle, al alba');
  assert.equal(count(world, 'read'), 0, 'the engine still holds the text her words belong to, which is the one they are put in a version over');
});

test('open-part-45 · a change taken back while the question is being prepared is not asked about, and her words are saved', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  const question = world.hold('peek');
  await clock.advance(2000);
  world.outside('El muelle');
  await world.tell();
  await question();
  await clock.advance(2000);
  assert.deepEqual([text.conflict, world.file, text.unsaved], [null, 'El muelle olía', false]);
});

test('open-part-46 · a change taken back is not asked about though the engine had read it when she wrote', async () => {
  const { text, world, clock } = openPart();
  world.outside('El muelle, de noche');
  const arrives = world.hold('read');
  await world.tell();
  world.write(' olía');
  await arrives();
  world.outside('El muelle');
  await world.tell();
  await clock.advance(4000);
  assert.deepEqual([text.conflict, world.file, text.unsaved], [null, 'El muelle olía', false]);
});

test('open-part-47 · a publication refused for a change made outside asks at once about the words of a paragraph open in its Vista too', async () => {
  const { text, world } = openPart();
  world.paragraph = { place: 'muelle', words: ' olía' };
  world.write(' olía');
  await text.hold();
  world.outside('La noche');
  await text.foundChanged();
  await turn();
  assert.equal(text.conflict?.theirs.revision, 'La noche');
});

test('open-part-48 · a change taken back while the part cannot be opened again is looked at once, not over and over', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  const question = world.hold('peek');
  await clock.advance(2000);
  world.outside('El muelle');
  world.unopened = true;
  await world.tell();
  const looked = question();
  world.hold('peek');
  await looked;
  assert.deepEqual([count(world, 'peek'), text.conflict, text.unsaved], [2, null, true]);
  await clock.advance(2000);
  assert.deepEqual([world.file, text.unsaved], ['El muelle olía', false]);
});

test('open-part-49 · with the question open, a change taken back is presented as any other, and nothing is saved until she says', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El muelle, de noche');
  await clock.advance(2000);
  world.outside('El muelle');
  await world.tell();
  await clock.advance(4000);
  assert.deepEqual([text.conflict?.theirs.revision, text.waitsForHer, world.file], ['El muelle', true, 'El muelle']);
});

test('open-part-50 · what she was asked about is that change: a later one of the same part is told as any other, though the first never was', async () => {
  const { text, world, clock } = openPart();
  world.write(' olía');
  world.outside('El faro');
  const changed = clock.now() / 1000;
  await world.tell();
  await clock.advance(2000);
  assert.ok(text.conflict, 'she is asked');
  await text.keepMine();
  // She answered, and no notice of that change came: it had gone out before she was asked. The next one is about another.
  await clock.advance(5000);
  assert.equal(text.wasAskedAbout(PART, clock.now() / 1000), false, 'a later change is told');
  assert.equal(text.wasAskedAbout(PART, changed), true, 'and the one she answered is not, however late its notice comes');
});
