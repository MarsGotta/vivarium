/**
 * @jest-environment jsdom
 *
 * What the app puts in the text is not saved as the author's; what she has corrected is. When one of the app's edits fails halfway, what
 * she types next is still saved.
 */
import type { Block, NormSlip } from '../../../ui/src/engine/bindings';
import { ProseEditor } from '../../../ui/src/editor/prose-editor';
import type { SpellingTarget } from '../../../ui/src/editor/spelling-marks';

const paragraph = (text: string) => ({ kind: 'paragraph', id: 'b0', runs: [{ text, marks: [] }] }) as unknown as Block;
const slips = [{ blockId: 'b0', pieces: [{ start: 0, end: 4, replacement: 'Iris' }] }] as unknown as NormSlip[];

let editor: ProseEditor | null = null;
let failing = false;
let saves = 0;

function open(): ProseEditor {
  failing = false;
  saves = 0;
  document.body.innerHTML = '<div id="editor"></div>';
  editor = new ProseEditor({
    element: document.getElementById('editor') as HTMLElement,
    label: '',
    placeholder: '',
    onEdit: () => { saves += 1; },
    onSelection: () => undefined,
    onComment: () => undefined,
    // Whatever listens to a change of the text and fails, fails in the middle of the edit that made it.
    mentionsChanged: () => { if (failing) throw new Error('a listener failed'); },
  });
  editor.load([paragraph('Nora left the radio on.')]);
  return editor;
}

afterEach(() => {
  editor?.destroy();
  editor = null;
});

/** Runs an edit of the app's that fails, and then types. */
function typesAfter(edit: () => void): number {
  failing = true;
  expect(edit).toThrow('a listener failed');
  failing = false;
  editor?.writing.dictation('Theo waited.');
  return saves;
}

describe('an edit of the app that fails halfway', () => {
  it('an accepted proposal leaves what she types next to be saved', () => {
    const shown = open();
    expect(typesAfter(() => shown.proposals.apply([paragraph('Nora left the lamp on.')], [{ blockId: 'b0', start: 14, end: 19 }], 'before', 'after'))).toBe(1);
  });

  it('a fix of the norm leaves what she types next to be saved', () => {
    const shown = open();
    expect(typesAfter(() => shown.norm.applyFix(slips))).toBe(1);
  });
});

describe('a fix of the norm', () => {
  it('is not saved back when the file holds it already, and is saved with a word she corrected', () => {
    const shown = open();
    shown.norm.applyFix(slips);
    expect(saves).toBe(0);
    const target = { from: 6, to: 10, word: 'left' } as unknown as SpellingTarget;
    shown.norm.applyFix([], [{ target, correction: 'kept' }]);
    expect(shown.texts()).toEqual(['Iris kept the radio on.']);
    expect(saves).toBe(1);
  });
});
