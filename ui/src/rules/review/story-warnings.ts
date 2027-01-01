// Plain TypeScript, no framework: how a warning about the scenes reads, with its place and what to do.
import { es, fill } from '../../copy/es';
import type { SceneRef, StoryWarning } from '../../engine/bindings';

const copy = es.storyChecks;

/** Where a scene is: its part, its number and the place the author gave it. */
export function sceneWhere(scene: SceneRef): string {
  const values = { part: scene.partLabel, n: String(scene.scene + 1), place: scene.place ?? '' };
  return fill(scene.place ? copy.placeWith : copy.place, values);
}

/** Whether the warning is about the story's time, not about who knows what. */
export function isTime(warning: StoryWarning): boolean {
  return warning.kind === 'outOfOrder' || warning.kind === 'cueContradicts' || warning.kind === 'outsideSpan';
}

const TEXTS: Record<StoryWarning['kind'], string> = {
  outOfOrder: copy.outOfOrder,
  cueContradicts: copy.cueContradicts,
  outsideSpan: copy.outsideSpan,
  restrictedAlias: copy.restrictedAlias,
  unknownFact: copy.unknownFact,
};

const FIXES: Record<StoryWarning['kind'], string> = {
  outOfOrder: copy.outOfOrderFix,
  cueContradicts: copy.cueContradictsFix,
  outsideSpan: copy.outsideSpanFix,
  restrictedAlias: copy.restrictedAliasFix,
  unknownFact: copy.unknownFactFix,
};

/** The days an episode covers and, when they are dates, the first and the last of them. */
function spanRange(warning: StoryWarning): string {
  return warning.spanFrom && warning.spanTo ? fill(copy.outsideSpanRange, { from: warning.spanFrom, to: warning.spanTo }) : '';
}

/** A value that may be missing, as the text a sentence takes. */
function word(value: string | null | undefined): string {
  return value ?? '';
}

/** The words a sentence about the warning takes. */
function values(warning: StoryWarning): Record<string, string> {
  const other = warning.other;
  return {
    when: word(warning.at.when ?? copy.unknownWhen),
    other: other ? String(other.scene + 1) : '',
    otherWhen: word(other?.when ?? copy.unknownWhen),
    cue: word(warning.cue),
    speaker: word(warning.speakerName),
    root: word(warning.rootName),
    word: word(warning.word),
    where: other ? sceneWhere(other) : '',
    days: word(warning.spanDays?.toString()),
    range: spanRange(warning),
  };
}

/** What the warning says. */
export function warningText(warning: StoryWarning): string {
  const never = warning.kind === 'unknownFact' && !warning.other;
  return fill(never ? copy.unknownFactNever : TEXTS[warning.kind], values(warning));
}

/** What to do about it. */
export function warningFix(warning: StoryWarning): string {
  const never = warning.kind === 'unknownFact' && !warning.other;
  return fill(never ? copy.unknownFactNeverFix : FIXES[warning.kind], values(warning));
}
