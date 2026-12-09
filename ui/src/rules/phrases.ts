// Plain TypeScript, no framework: sentences built from the copy catalog and the kit's levels.
import { agree, es, fill } from '../copy/es';
import type { AddOption, BranchNode, BranchStatus, LevelInfo, NodeStatus } from '../engine/bindings';
import { clockOf } from './time';

function capitalize(text: string): string {
  return text.charAt(0).toLocaleUpperCase('es') + text.slice(1);
}

function lowerFirst(text: string): string {
  return text.charAt(0).toLocaleLowerCase('es') + text.slice(1);
}

function joinWith(words: readonly string[], last: string): string {
  if (words.length < 2) return words.join('');
  return `${words.slice(0, -1).join(', ')} ${last} ${words[words.length - 1]}`;
}

/** "Episodios, capítulos y partes": the kit's levels, plural. */
export function levelsHeading(levels: readonly LevelInfo[]): string {
  return capitalize(joinWith(levels.map((level) => level.plural), 'y'));
}

/** The help of the navigator's «?»: the kit's levels, singular. */
export function branchHelp(levels: readonly LevelInfo[]): string {
  return fill(es.navigator.helpTip, { levels: levels.map((level) => level.noun).join(', ') });
}

/** "Añadir un episodio, un capítulo o una parte". */
export function addTip(levels: readonly LevelInfo[]): string {
  const withArticle = levels.map((level) => `${level.gender === 'feminine' ? 'una' : 'un'} ${level.noun}`);
  return fill(es.navigator.addTip, { levels: joinWith(withArticle, 'o') });
}

/** "Nueva parte en el capítulo 5", or "Nueva parte" when it goes at the top of the work. */
export function newBranchLabel(option: AddOption): string {
  const fresh = agree(es.newBranch.new, option.level.gender);
  const { parent } = option;
  if (parent === null) return fill(es.newBranch.top, { new: fresh, noun: option.level.noun });
  return fill(es.newBranch.pattern, {
    new: fresh,
    noun: option.level.noun,
    article: agree(es.newBranch.article, parent.level.gender),
    parentNoun: parent.level.noun,
    parentNumber: parent.number,
  });
}

/** The word on a row for its status, or null when the row says nothing. */
export function statusWord(node: BranchNode): string | null {
  const status: NodeStatus | null = node.status;
  if (status === 'draft') return es.status.draft;
  if (status === 'published') return agree(es.status.published, node.level.gender);
  if (status === 'empty') return agree(es.status.empty, node.level.gender);
  return null;
}

/** The badge above the prose, from the branch's own status. */
export function badgeWord(status: BranchStatus | null, level: LevelInfo): string | null {
  if (status === 'draft') return es.badge.draft;
  if (status === 'published') return agree(es.badge.published, level.gender);
  return null;
}

/** The title of the question about a branch that changed outside: "La parte (II) cambió fuera de Vivarium". */
export function outsideTitle(label: string, level: LevelInfo): string {
  return fill(es.outside.title, { Article: agree(es.outside.article, level.gender), label: lowerFirst(label) });
}

/** "Otro programa la editó a las 14:52. Elige con cuál sigues." */
export function outsideBody(level: LevelInfo, modifiedAt: number): string {
  const { time, hour } = clockOf(modifiedAt);
  const at = fill(hour === 1 ? es.outside.atOne : es.outside.atMany, { time });
  return fill(es.outside.body, { it: agree(es.outside.edited, level.gender), at });
}
