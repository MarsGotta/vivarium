import { firstNote, runSteps, stepAction, type NoteStep } from '../src/e2e/notes';
import { parsePlan } from '../src/e2e/plan';

const blocks = JSON.stringify([{ type: 'paragraph', id: 'b0', runs: [{ text: 'Nora ' }, { text: 'mira el mar.' }] }]);
const step = (over: Partial<NoteStep> = {}): NoteStep => ({ work: 'tidewater', part: 'p.md', id: 'n1', kind: 'note', text: 'Ritmo.', ...over });

describe('the notes of a journey', () => {
  it('writes a note on the first word of the first paragraph, and decides on a card as the review does', () => {
    expect(stepAction(step(), blocks)).toEqual({ kind: 'note', id: 'n1', ranges: [{ blockId: 'b0', start: 0, end: 4 }], text: 'Ritmo.' });
    expect(stepAction(step({ kind: 'resolve' }), blocks)).toEqual({ kind: 'resolve', id: 'n1' });
    expect(stepAction(step({ kind: 'reject' }), blocks)).toEqual({ kind: 'reject', id: 'n1', proposal: null, reason: null });
    expect(stepAction(step(), '[]')).toBeNull();
  });

  it('takes each step over the revision it read, and says what each came to', () => {
    const calls: string[] = [];
    const bridge = {
      openPart: () => ({ revision: 'r1', blocksJson: blocks }),
      commentAction: (_w: string, _p: string, revision: string, action: string) => {
        calls.push(`${revision} ${JSON.parse(action).kind}`);
        return calls.length === 1 ? { tag: 'Done', inner: { json: '{}' } } : { tag: 'Stale' };
      },
    };
    expect(runSteps(bridge, [step(), step({ id: 'n2', kind: 'resolve' })], '2026-12-15', 'x')).toEqual(['n1: done', 'n2: stale']);
    expect(calls).toEqual(['r1 note', 'r1 resolve']);
  });

  it('finds the first note that waits on the sheet, and passes texts by', () => {
    const text = { path: 'a/b.md', binary: false, hunks: [], hasMac: true, stamp: 's' };
    expect(firstNote([text])).toBeNull();
    expect(firstNote([text, { ...text, note: { id: 'n1', mine: null, mac: null } }])).toEqual({ path: 'a/b.md', id: 'n1' });
  });

  it('reads the steps and her choice from the plan, and nothing that is not one', () => {
    const notes = [{ work: 'w', part: 'p.md', id: 'n1', kind: 'note', text: 'x' }];
    expect(parsePlan(JSON.stringify({ notes, choose: 'mine' }))).toEqual({ notes, choose: 'mine' });
    expect(parsePlan(JSON.stringify({ notes: [{ kind: 'delete' }], choose: 'both' }))).toEqual({});
  });
});
