// Ajustes as the phone draws it: the board's rows (La IA, Escribir), the models of the tasks as the Mac last said them, her own
// dictionary and the norm rules, the look of the app and of her text. The choices are the desktop's own (`@ui/rules/task-models`, the
// themes, fonts and sizes of its Apariencia) and the words are its copy; this file only turns the engine's payloads, and what waits for
// the Mac, into what the screens draw. Pure, so Jest runs it without the phone.
import type { Appearance, Effort, Font, ModelCatalogue, NormKind, OutlineView, SpellingSettings, Task, TaskRoute, TextSettings } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { BY_DEFAULT, EFFORT_CHOICES, NO_MODELS, chosen, modelGroups, nameOf, routeEfforts, shown } from '@ui/rules/task-models';

import { ai } from './copy';
import { waitingWord, type Queued, type Standing } from './ai';
import { settingsCopy as copy } from './settings-copy';

const tasks = es.taskModels;

// ---------------------------------------------------------------------------------------------------------------------
// The look: Apariencia, Letra y tamaño
// ---------------------------------------------------------------------------------------------------------------------

/** The desktop's three themes, fonts and sizes, in its order. Its width is left out: the phone's column is the screen's. */
export const APPEARANCES: readonly Appearance[] = ['light', 'dark', 'system'];
export const FONTS: readonly Font[] = ['literata', 'georgia', 'sans'];
export const SIZES: readonly number[] = [17, 18, 20];
export const DEFAULT_TEXT: TextSettings = { font: 'literata', width: 'medium', size: 18 };

export function appearanceLabel(appearance: Appearance): string {
  return { light: es.settings.light, dark: es.settings.dark, system: es.settings.system }[appearance];
}

export function fontLabel(font: Font): string {
  return es.settings.fonts[font];
}

/** «Literata · 18», the meta of the board's «Letra y tamaño». */
export function textMeta(text: TextSettings): string {
  return fill(copy.textMeta, { font: fontLabel(text.font), size: String(text.size) });
}

export function parseAppearance(text: string): Appearance {
  const value: unknown = JSON.parse(text);
  return value === 'light' || value === 'dark' || value === 'system' ? value : 'system';
}

export function parseText(text: string): TextSettings {
  const value = JSON.parse(text) as Partial<TextSettings>;
  return {
    font: FONTS.includes(value.font as Font) ? (value.font as Font) : DEFAULT_TEXT.font,
    width: value.width ?? DEFAULT_TEXT.width,
    size: typeof value.size === 'number' ? value.size : DEFAULT_TEXT.size,
  };
}

/** What React Native's `Appearance.setColorScheme` is told: a choice of hers, or the system's again. */
export function colorSchemeOf(appearance: Appearance): 'light' | 'dark' | 'auto' {
  return appearance === 'system' ? 'auto' : appearance;
}

// ---------------------------------------------------------------------------------------------------------------------
// «Qué modelo hace cada tarea»
// ---------------------------------------------------------------------------------------------------------------------

/** What she chose for a task, as the Mac's `choose_agent_model` takes it: null is the default. */
export interface ModelChoice {
  readonly task: Task;
  readonly model: string | null;
  readonly effort: Effort | null;
}

/** The request that changes a task on the Mac, or only reads them all (`null`). */
export function modelsCall(choice: ModelChoice | null): string {
  return JSON.stringify({ type: 'models', id: '', choice });
}

/** The request that reads her dictionary and the norm rules from the Mac. */
export function spellingReadCall(): string {
  return JSON.stringify({ type: 'spelling', id: '', edits: [] });
}

export function parseRoutes(text: string | null | undefined): TaskRoute[] | null {
  if (!text) return null;
  const value: unknown = JSON.parse(text);
  return Array.isArray(value) ? (value as TaskRoute[]) : null;
}

export interface Option {
  readonly value: string;
  readonly label: string;
  /** The first of a tool's earlier versions, parted from the present ones. */
  readonly ruled?: boolean | undefined;
}

/** The models the Mac says each tool offers; none from a Mac that does not say, and what is offered is what was. */
export function parseModelList(text: string | null | undefined): ModelCatalogue {
  const value = (text ? JSON.parse(text) : null) as Partial<ModelCatalogue> | null;
  return Array.isArray(value?.claude) && Array.isArray(value.codex) ? { ...value, claude: value.claude, codex: value.codex } : NO_MODELS;
}

export interface OptionGroup {
  readonly title: string;
  readonly options: readonly Option[];
}

export interface TaskRow {
  readonly task: Task;
  readonly name: string;
  readonly hint: string;
  /** What the model select holds, as the desktop's: `''` is «Predeterminado». */
  readonly model: string;
  readonly effort: string;
  /** «Predeterminado» and every model, as one list; `groups` is the same without the first, under each tool. */
  readonly models: readonly Option[];
  readonly groups: readonly OptionGroup[];
  readonly efforts: readonly Option[];
  /** The row's quiet word: «Predeterminado», or «Opus · Alto». */
  readonly meta: string;
  /** Her choice that waits for the Mac. */
  readonly waiting: Queued | null;
  readonly note: string | null;
  readonly route: TaskRoute;
}

function effortName(effort: string): string {
  return (tasks.efforts as Record<string, string>)[effort] ?? effort;
}

/** The desktop's select: Claude while the Codex the file asks for is away, as the runs go. */
function modelOf(route: TaskRoute): string {
  return route.away ? 'claude' : shown(route.chosen.model, route.default.model);
}

function effortOf(route: TaskRoute, list: ModelCatalogue): string {
  return routeEfforts(route, list).length ? shown(route.chosen.effort, route.default.effort) : BY_DEFAULT;
}

function groupsOf(route: TaskRoute, list: ModelCatalogue): OptionGroup[] {
  const held = route.away ? null : route.chosen.model;
  return modelGroups(held, route.offers.includes('codex'), list, tasks.models).map((group) => ({ title: group.label, options: group.choices }));
}

function byDefaultModel(route: TaskRoute, list: ModelCatalogue): Option {
  return { value: BY_DEFAULT, label: fill(tasks.byDefaultWith, { value: nameOf(route.default.model ?? route.byDefault, list, tasks.models) }) };
}

function effortChoices(route: TaskRoute, list: ModelCatalogue): Option[] {
  const levels = routeEfforts(route, list);
  const effort = levels.length ? route.default.effort : null;
  const byDefault = effort ? fill(tasks.byDefaultWith, { value: effortName(effort) }) : tasks.byDefault;
  return [{ value: BY_DEFAULT, label: byDefault }, ...levels.map((option) => ({ value: option, label: effortName(option) }))];
}

/** «Predeterminado», «Opus», «Opus · Alto» or «Predeterminado · Alto». */
function choiceWords(model: string, effort: string, list: ModelCatalogue): string {
  const first = model === BY_DEFAULT ? tasks.byDefault : nameOf(model, list, tasks.models);
  return effort === BY_DEFAULT ? first : `${first} · ${effortName(effort)}`;
}

/** Her choice for a task that waits for the Mac, the newest if she made more than one. */
export function waitingChoice(queue: readonly Queued[], task: Task): Queued | null {
  const mine = queue.filter((item) => item.kind === 'models' && item.call?.choice?.task === task);
  return mine[mine.length - 1] ?? null;
}

function queueWord(item: Queued): string {
  return item.state === 'refused' ? ai.refused : waitingWord(item);
}

function taskRow(route: TaskRoute, queue: readonly Queued[], list: ModelCatalogue): TaskRow {
  const waiting = waitingChoice(queue, route.task);
  const asked = waiting?.call?.choice;
  const note = asked ? fill(copy.asked, { choice: choiceWords(asked.model ?? BY_DEFAULT, asked.effort ?? BY_DEFAULT, list), state: queueWord(waiting) }) : null;
  const model = modelOf(route);
  const effort = effortOf(route, list);
  const groups = groupsOf(route, list);
  return {
    task: route.task,
    name: tasks.tasks[route.task],
    hint: tasks.taskHints[route.task],
    model,
    effort,
    models: [byDefaultModel(route, list), ...groups.flatMap((group) => group.options)],
    groups,
    efforts: effortChoices(route, list),
    meta: choiceWords(model, effort, list),
    waiting,
    note,
    route,
  };
}

export function taskRows(routes: readonly TaskRoute[], queue: readonly Queued[], list: ModelCatalogue = NO_MODELS): TaskRow[] {
  return routes.map((route) => taskRow(route, queue, list));
}

/** The whole route she asks for when she changes one half of it, as the desktop's store keeps the other half. */
export function modelChoice(route: TaskRoute, change: { readonly model: string } | { readonly effort: string }): ModelChoice {
  const held = {
    model: route.chosen.model !== route.default.model ? route.chosen.model : null,
    effort: route.chosen.effort !== route.default.effort ? route.chosen.effort : null,
  };
  if ('model' in change) return { task: route.task, model: chosen(change.model), effort: held.effort };
  const effort = EFFORT_CHOICES.find((candidate) => candidate === change.effort) ?? null;
  return { task: route.task, model: held.model, effort };
}

/** The line above the tasks: why there are none, or that they are what the Mac last said. */
export function modelsNote(standing: Standing, heard: boolean, connected: boolean): string | null {
  if (!heard) return standing === 'none' ? copy.noMac : copy.macNever;
  return connected ? null : copy.macAway;
}

// ---------------------------------------------------------------------------------------------------------------------
// «Ortografía y norma»
// ---------------------------------------------------------------------------------------------------------------------

/** The desktop's five rules, in its order. */
export const NORM_RULES: readonly NormKind[] = ['dash', 'quotes', 'opening', 'dots', 'space'];

export interface SpellingPage {
  readonly words: readonly string[];
  readonly enabled: boolean;
  readonly rules: readonly { readonly rule: NormKind; readonly label: string; readonly on: boolean }[];
  /** Her changes that wait for the Mac. */
  readonly note: string | null;
}

export function spellingPage(settings: SpellingSettings, queue: readonly Queued[]): SpellingPage {
  const waiting = queue.find((item) => item.kind === 'spelling') ?? null;
  return {
    words: settings.words,
    enabled: settings.enabled,
    rules: NORM_RULES.map((rule) => ({ rule, label: es.spelling.normRule[rule], on: !settings.normDisabled.includes(rule) })),
    note: waiting ? fill(copy.spellingWaiting, { state: queueWord(waiting) }) : null,
  };
}

// ---------------------------------------------------------------------------------------------------------------------
// «Hilos que se ven» on the Escaleta
// ---------------------------------------------------------------------------------------------------------------------

/** Draws a line or stops drawing it, starting from what is drawn now, as the desktop's «Hilos que se ven» does. */
export function toggleLine(view: OutlineView, visible: readonly number[], root: string): string[] {
  const drawn = visible.map((at) => view.lines[at]?.root ?? '');
  return drawn.includes(root) ? drawn.filter((id) => id !== root) : [...drawn, root];
}
