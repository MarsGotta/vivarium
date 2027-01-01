/** What the selects of «Qué modelo hace cada tarea» and the menu of a conversation offer: for each tool its own
 * choice and the models it lists (Claude's aliases until its list comes), and a name a file holds that no list has. */
import type { Effort, ListedModel, Model, ModelCatalogue, TaskRoute } from '../../engine/bindings';

/** Every level of effort, from the least to the most; which of them a model admits is its tool's to say. */
export const EFFORT_CHOICES: readonly Effort[] = ['low', 'medium', 'high', 'xhigh', 'max', 'ultra'];
/** What is offered while the model's levels are not known. */
const BASE_EFFORTS: readonly Effort[] = ['low', 'medium', 'high'];

/** The value of a select that means «Predeterminado». */
export const BY_DEFAULT = '';

/** What is offered of Claude while it has not said what it has. */
const ALIASES: readonly string[] = ['opus', 'sonnet', 'haiku'];

export const NO_MODELS: ModelCatalogue = { claude: [], codex: [] };

/** One model to choose: what is kept, and what she reads. */
export interface ModelOption {
  value: string;
  label: string;
  /** The first of a tool's earlier versions: a thin rule parts it from the present ones. */
  ruled?: boolean;
}

/** A tool and what it offers. */
export interface ModelGroup {
  tool: Model;
  label: string;
  choices: ModelOption[];
}

/** The names the app has when no list says them: the two tools and Claude's aliases. */
export type ModelWords = Readonly<Record<string, string>>;

/** Which tool a name belongs to, as the engine reads it. */
export function toolOf(name: string): Model {
  const base = (name.split('[')[0] ?? name).toLowerCase();
  const claude = ['claude', 'opus', 'sonnet', 'haiku', 'fable', 'opusplan', 'best', 'default'].includes(base)
    || base.startsWith('claude-') || base.includes('anthropic.');
  return claude ? 'claude' : 'codex';
}

/** The tool's own name for a model when its list has it. */
export function nameOf(model: string, list: ModelCatalogue, words: ModelWords): string {
  const listed = list[toolOf(model)].find((candidate) => candidate.id === model);
  return listed?.name ?? (Object.hasOwn(words, model) ? words[model] ?? model : model);
}

/** The earlier versions go after the others, each in the tool's order. */
function inOrder(models: readonly ListedModel[]): ListedModel[] {
  return [...models].sort((left, right) => Number(left.earlier) - Number(right.earlier));
}

function group(tool: Model, list: ModelCatalogue, words: ModelWords): ModelGroup {
  const listed = inOrder(list[tool]).map((model, at, all) => ({
    value: model.id, label: model.name, ruled: model.earlier && all[at - 1]?.earlier === false,
  }));
  const aliases = tool === 'claude' && !listed.length ? ALIASES : [];
  const label = words[tool] ?? tool;
  const own = { value: tool as string, label };
  return { tool, label, choices: [own, ...listed, ...aliases.map((value) => ({ value, label: words[value] ?? value }))] };
}

/** The groups to choose from: Claude, Codex where it can be chosen, and what a file holds that neither offers. */
export function modelGroups(held: string | null, codex: boolean, list: ModelCatalogue, words: ModelWords): ModelGroup[] {
  const groups = codex ? [group('claude', list, words), group('codex', list, words)] : [group('claude', list, words)];
  if (!held || groups.some(({ choices }) => choices.some((choice) => choice.value === held))) return groups;
  const tool = toolOf(held);
  const kept = { value: held, label: nameOf(held, list, words) };
  const home = groups.find((candidate) => candidate.tool === tool);
  if (home) home.choices.push(kept);
  else groups.push({ tool, label: words[tool] ?? tool, choices: [kept] });
  return groups;
}

/** What a select holds: nothing when the value is the default one, otherwise the value. */
export function shown(value: string | null, byDefault: string | null): string {
  return value === null || value === byDefault ? BY_DEFAULT : value;
}

/** The value a select has chosen, as the engine takes it: null is the default. */
export function chosen(value: string): string | null {
  return value === BY_DEFAULT ? null : value;
}

/** The levels the model that runs admits, when the list says them. */
function admitted(tool: Model, name: string | null, list: ModelCatalogue): readonly Effort[] | undefined {
  if (name === null || name === tool) return tool === 'claude' ? list.claudeOwn : list.codexOwn;
  return list[tool].find((model) => model.id === name)?.efforts;
}

/**
 * The levels the effort of a task offers: those of the model it runs on, chosen or by default, and what a file holds
 * that is none of them, so that nothing hides. None for a model that takes no effort.
 */
export function routeEfforts(route: TaskRoute, list: ModelCatalogue): Effort[] {
  const name = (route.away ? null : route.chosen.model) ?? route.default.model;
  const tool = name ? toolOf(name) : route.away ? 'claude' : route.byDefault;
  const levels = admitted(tool, name, list) ?? BASE_EFFORTS;
  const held = route.chosen.effort === route.default.effort ? null : route.chosen.effort;
  if (!levels.length) return [];
  return EFFORT_CHOICES.filter((effort) => levels.includes(effort) || effort === held);
}
