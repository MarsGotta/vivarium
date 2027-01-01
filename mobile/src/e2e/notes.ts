// The journeys' way through her notes without a finger: a launch can write a note on a part's first word, decide on a card (resolve or
// reject it) and settle the first note that waits on the sync's sheet, by the same bridge calls the review's card and the sheet's
// buttons make. It exists only in a build made with `EXPO_PUBLIC_E2E=1`; a normal build holds none of it.
import { outcomeOfCall, type ReviewedLike } from '../space/reviewed';
import type { ConflictView } from '../features/phone/sync';

/** One step of the journey on a part's cards. */
export interface NoteStep {
  readonly work: string;
  readonly part: string;
  readonly id: string;
  readonly kind: 'note' | 'resolve' | 'reject';
  readonly text?: string;
}

interface Bridge {
  openPart(work: string, part: string): { revision: string; blocksJson: string };
  commentAction(work: string, part: string, revision: string, action: string): ReviewedLike;
}

interface Paragraph {
  readonly id?: string;
  readonly runs?: readonly { readonly text: string }[];
}

/** The review's action for a step (`CommentAction`): a note covers the first word of the part's first paragraph. */
export function stepAction(step: NoteStep, blocksJson: string): object | null {
  if (step.kind === 'resolve') return { kind: 'resolve', id: step.id };
  if (step.kind === 'reject') return { kind: 'reject', id: step.id, proposal: null, reason: null };
  const first = (JSON.parse(blocksJson) as Paragraph[]).find((block) => block.runs && block.id);
  if (!first?.id || !first.runs) return null;
  const text = first.runs.map((run) => run.text).join('');
  const space = text.indexOf(' ');
  const end = space > 0 ? space : text.length;
  return { kind: 'note', id: step.id, ranges: [{ blockId: first.id, start: 0, end }], text: step.text ?? '' };
}

/** Takes each step on its part, in order; says what each came to. */
export function runSteps(bridge: Bridge, steps: readonly NoteStep[]): string[] {
  return steps.map((step) => {
    try {
      const part = bridge.openPart(step.work, step.part);
      const action = stepAction(step, part.blocksJson);
      if (!action) return `${step.id}: no paragraph`;
      const out = outcomeOfCall(() => bridge.commentAction(step.work, step.part, part.revision, JSON.stringify(action)));
      return `${step.id}: ${out.kind}`;
    } catch (error) {
      return `${step.id}: ${String(error)}`;
    }
  });
}

/** The first note that waits for her choice on the sheet, as the sheet shows it. */
export function firstNote(conflicts: readonly ConflictView[]): { path: string; id: string; stamp: string } | null {
  const held = conflicts.find((conflict) => conflict.note);
  return held?.note ? { path: held.path, id: held.note.id, stamp: held.stamp } : null;
}
