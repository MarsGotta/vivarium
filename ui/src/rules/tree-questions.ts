// What «Ajustes del árbol» asks before it moves branches or changes the species (EstadosEspecie).
import { es, fill } from '../copy/es';
import type { BranchNode, KitChoice, SpeciesLevel } from '../engine/bindings';

export interface Question {
  readonly title: string;
  readonly lines: readonly string[];
  readonly confirm: string;
  run(): Promise<unknown>;
}

const lower = (word: string): string => word.toLocaleLowerCase('es');

export function ofLevel(nodes: readonly BranchNode[], id: string): number {
  return nodes.filter((node) => node.level.id === id).length;
}

/** The level a new one above the others starts as: «Parte», or «Bloque» when that name is taken. */
export function levelAbove(levels: readonly SpeciesLevel[]): SpeciesLevel {
  const words = es.treeSettings.over;
  const taken = levels.some((one) => lower(one.singular) === lower(words.name[0]));
  const [singular, plural] = taken ? words.other : words.name;
  return { id: '', singular, plural, gender: taken ? 'masculine' : 'feminine', numbered: true };
}

/** The question before a level is put over everything; null when the tree is empty and nothing moves. */
export function aboveQuestion(levels: readonly SpeciesLevel[], nodes: readonly BranchNode[], over: SpeciesLevel): Omit<Question, 'run'> | null {
  const [top] = levels;
  const held = nodes.filter((node) => node.parentId === null).length;
  if (!top || !held) return null;
  const words = es.treeSettings.over;
  const forms = over.gender === 'feminine' ? words.feminine : words.masculine;
  const values = { count: String(held), unit: lower(top.singular), units: lower(top.plural), over: lower(over.singular) };
  return {
    title: fill(held === 1 ? forms.one : forms.title, values),
    lines: [fill(forms.body, { over: over.singular })],
    confirm: words.confirm,
  };
}

/** The question before a level that groups something is taken away; null when it holds nothing. */
export function dropQuestion(levels: readonly SpeciesLevel[], nodes: readonly BranchNode[], at: number): Omit<Question, 'run'> | null {
  const gone = levels[at];
  const unit = levels.at(-1);
  const groups = gone ? ofLevel(nodes, gone.id) : 0;
  if (!gone || !unit || !groups) return null;
  const words = es.treeSettings.drop;
  return {
    title: fill(words.title, { level: gone.singular }),
    lines: [fill(words.body, { count: String(ofLevel(nodes, unit.id)), units: lower(unit.plural), groups: String(groups), grouping: lower(gone.plural) })],
    confirm: words.confirm,
  };
}

/** What a species brings: its templates if it has any, what a hyphen does in it and its questions in the Semilla. */
function gains(species: KitChoice, name: string): string {
  const words = es.treeSettings.swap;
  const count = species.rootTypes.filter((kind) => !kind.unlisted).length;
  const templates = count === 1 ? words.templates.one : fill(words.templates.many, { n: String(count) });
  const questions = species.zeed.length ? fill(words.named, { names: species.zeed.join(', ') }) : words.questions;
  const things = [...(count ? [templates] : []), words.dash[species.dash === 'dialogue' ? 'dialogue' : 'list'], questions];
  return fill(words.gains, { name, things: `${things.slice(0, -1).join(', ')}${words.and}${things.at(-1) ?? ''}` });
}

export function swapQuestion(species: string, known: KitChoice | undefined): Omit<Question, 'run'> {
  const words = es.treeSettings.swap;
  const name = es.treeSettings.names[species] ?? species;
  return {
    title: fill(words.title, { name }),
    lines: [words.stays, ...(known ? [gains(known, name)] : []), words.keeps, words.version],
    confirm: words.confirm,
  };
}
