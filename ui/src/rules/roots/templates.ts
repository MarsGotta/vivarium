// Plain TypeScript, no framework: what the «+» of Raíces offers and how the templates are counted and ordered (P26).
import type { RootType, TemplatePlace, TemplatePropertyView, TemplateView } from '../../engine/bindings';
import { plainName } from './properties';

/** The type a root with no template has. */
export const BLANK = 'Root';
const QUICK = 4;

/** The four most used templates of the work, the species' order deciding between equals, and the rest. */
export function quickAndMore(templates: readonly TemplateView[]): { quick: TemplateView[]; more: TemplateView[] } {
  const quick = [...templates].sort((left, right) => right.uses - left.uses).slice(0, QUICK);
  return { quick, more: templates.filter((one) => !quick.includes(one)) };
}

/** The template called like `name`, without case or accents, other than `but`. */
export function templateCalled(templates: readonly TemplateView[], name: string, but: string | null = null): TemplateView | null {
  return templates.find((one) => one.id !== but && plainName(one.title) === plainName(name)) ?? null;
}

/** A name no property of the template has: `base`, then `base 2`. */
export function freeName(properties: readonly TemplatePropertyView[], base: string): string {
  const taken = new Set(properties.map((one) => plainName(one.name)));
  let number = 1;
  let name = base;
  while (taken.has(plainName(name))) name = `${base} ${(number += 1)}`;
  return name;
}

/** The properties as places: those seen when a root is made, then those offered later. */
export function places(properties: readonly TemplatePropertyView[]): TemplatePlace[] {
  const all = properties.map((one) => ({ name: one.name, shownAtCreation: one.shownAtCreation }));
  return [...all.filter((one) => one.shownAtCreation), ...all.filter((one) => !one.shownAtCreation)];
}

/**
 * The places with `name` moved one step: within its group, or over to the next one when it stands at that edge. The group
 * seen when a root is made stands above.
 */
export function stepped(order: readonly TemplatePlace[], name: string, down: boolean): TemplatePlace[] {
  const next = order.map((one) => ({ ...one }));
  const at = next.findIndex((one) => one.name === name);
  const moving = next[at];
  if (!moving) return next;
  const other = next[at + (down ? 1 : -1)];
  if (other && other.shownAtCreation === moving.shownAtCreation) {
    next[at] = other;
    next[at + (down ? 1 : -1)] = moving;
  } else if (moving.shownAtCreation === down) moving.shownAtCreation = !down;
  return next;
}

/** The places with `name` put before `before`, or at the end of the group when none is named. */
export function dropped(order: readonly TemplatePlace[], name: string, shown: boolean, before: string | null): TemplatePlace[] {
  const rest = order.filter((one) => one.name !== name);
  const moving = { name, shownAtCreation: shown };
  const at = before === null ? -1 : rest.findIndex((one) => one.name === before);
  if (at >= 0) rest.splice(at, 0, moving);
  else rest.splice(shown ? rest.filter((one) => one.shownAtCreation).length : rest.length, 0, moving);
  return rest;
}

/** The kind a root with no template is made as, for the form of a new one. */
export function blankKind(label: string, plural: string): RootType {
  return {
    id: BLANK, label, plural, icon: 'file', avatar: null, navigatorGroup: null, folder: 'root', fields: [], proseHint: '',
    mapStyle: 'plain', mapHidden: false, metricsRank: null, relationMember: true, relation: false, linkLabels: [],
  };
}
