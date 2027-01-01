import { es, fill } from '../../copy/es';
import type { CharacterFunction, FunctionCell, SetupItem, StoryFunctions, StorySetups } from '../../engine/bindings';

/** One thing the story checks say, as a card row shows it: where, the quote and what to do. */
export interface StoryRow {
  key: string;
  text: string;
  /** The author's sentence the row is about, when there is one. */
  quote: string | null;
  fix: string;
  /** The root the row opens. */
  rootId: string;
  /** The part the row goes to, when it names one. */
  branchId: string | null;
}

/** The warnings about the characters and the arcs, as rows. */
export function functionRows(found: StoryFunctions | null): StoryRow[] {
  const copy = es.story;
  return (found?.warnings ?? []).map((warning, at) => {
    if (warning.kind === 'quietCharacter') {
      return {
        key: `quiet-${warning.rootId}-${at}`,
        text: fill(copy.quiet, { name: warning.name, count: String(warning.parts), first: warning.first, last: warning.last }),
        quote: warning.quote ? fill(copy.quote, { quote: warning.quote }) : null,
        fix: copy.quietFix,
        rootId: warning.rootId,
        branchId: warning.branchId,
      };
    }
    return {
      key: `stalled-${warning.rootId}-${at}`,
      text: [
        fill(copy.stalled, { name: warning.name, count: String(warning.parts) }),
        warning.since ? fill(copy.stalledSince, { part: warning.since }) : copy.stalledNever,
      ].join(' '),
      quote: warning.quote ? fill(copy.quote, { quote: warning.quote }) : null,
      fix: fill(copy.stalledFix, { place: warning.place }),
      rootId: warning.rootId,
      branchId: null,
    };
  });
}

/** What a setup or payoff gap says: the part, the scene (counted from 1) and where it happens. */
export function setupText(item: SetupItem): string {
  const copy = es.story;
  const values = {
    name: item.name,
    part: item.partLabel,
    scene: String(item.sceneIndex + 1),
    place: item.place ? fill(copy.atPlace, { place: item.place }) : '',
  };
  return fill(item.kind === 'paidWithoutSetup' ? copy.paidWithoutSetup : copy.plantedNotPaid, values);
}

/** The setups and payoffs worth saying, as rows. */
export function setupRows(found: StorySetups | null): StoryRow[] {
  const copy = es.story;
  return (found?.items ?? []).map((item) => ({
    key: `setup-${item.kind}-${item.rootId}`,
    text: setupText(item),
    quote: item.quote ? fill(copy.quote, { quote: item.quote }) : null,
    fix: item.kind === 'paidWithoutSetup' ? copy.paidWithoutSetupFix : copy.plantedNotPaidFix,
    rootId: item.rootId,
    branchId: item.branchId,
  }));
}

/** What one cell of a character's strip says, for its tooltip. */
export function cellText(cell: FunctionCell, part: string): string {
  const copy = es.story;
  const what = ((): string => {
    switch (cell.state) {
      case 'absent': return copy.absent;
      case 'unseen': return copy.unseen;
      case 'quiet': return copy.quietCell;
      default: return cell.moves
        .map((move) => (move.arc ? fill(copy.movedArc, { arc: move.arc, what: move.text }) : fill(copy.moved, { what: move.text })))
        .join('; ');
    }
  })();
  return fill(copy.stripCell, { part, what });
}

/** The strip of a character, or none when the work has not seen it in any part. */
export function stripOf(found: StoryFunctions | null, rootId: string): CharacterFunction | null {
  return found?.characters.find((row) => row.id === rootId) ?? null;
}

/** For an arc: whether each part advanced it. */
export function arcCells(found: StoryFunctions | null, rootId: string): boolean[] | null {
  const arc = found?.arcs.find((row) => row.id === rootId);
  return arc && found ? found.parts.map((_, at) => arc.advancedIn.includes(at)) : null;
}
