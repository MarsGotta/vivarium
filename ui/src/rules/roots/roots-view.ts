// Plain TypeScript, no framework: what a view of the roots inside a text shows of each root (P20): its state, the one field
// beside its name, and the day it says, when it says one.
import type { RootType, RootValue, RootView } from '../../engine/bindings';
import { es } from '../../copy/es';

/** What one root shows. */
export interface RootLine {
  readonly view: RootView;
  readonly id: string;
  readonly name: string;
  /** The field beside the name; none when no root of the view has one. */
  readonly key: string | null;
  readonly label: string;
  readonly value: string;
  /** Whether the value can be changed here. */
  readonly editable: boolean;
  readonly state: string;
  /** The day it says, as `YYYY-MM-DD`. */
  readonly day: string | null;
}

function words(value: RootValue): string {
  const listed = value.records.map((cells) => cells[0]?.label ?? '').filter(Boolean);
  return (listed.length > 0 ? listed : value.values).join(', ');
}

const fieldOf = (view: RootView, key: string): RootValue | undefined => view.fields.find((value) => value.field.key === key);

/** The field shown beside the names: the first of the type's, in the kit's order, that one of the roots says something in. */
function shownKey(type: RootType, views: readonly RootView[]): string | null {
  const said = (key: string): boolean => views.some((view) => {
    const value = fieldOf(view, key);
    return value !== undefined && words(value) !== '';
  });
  return type.fields.find((field) => field.key !== 'sources' && said(field.key))?.key ?? null;
}

export function stateOf(status: string | null): string {
  if (status === 'stable') return es.roots.firm.toLocaleLowerCase('es');
  if (status === 'draft') return es.roots.draft.toLocaleLowerCase('es');
  return status ?? '';
}

/** A day written `2026-12-13` or «3 de octubre de 1998», as `YYYY-MM-DD`; null when the words hold none. */
export function dayIn(text: string): string | null {
  const iso = /\b(\d{4}-\d{2}-\d{2})\b/.exec(text);
  if (iso) return iso[1]!;
  const months: readonly string[] = es.when.months;
  const long = new RegExp(`\\b(\\d{1,2}) de (${months.join('|')}) de (\\d{4})\\b`, 'i').exec(text);
  if (!long) return null;
  const month = String(months.indexOf(long[2]!.toLowerCase()) + 1).padStart(2, '0');
  return `${long[3]!}-${month}-${long[1]!.padStart(2, '0')}`;
}

function lineOf(view: RootView, key: string | null): RootLine {
  const field = key ? fieldOf(view, key) : undefined;
  return {
    view,
    id: view.summary.id,
    name: view.summary.name,
    key,
    label: field?.field.label ?? '',
    value: field ? words(field) : '',
    editable: field !== undefined && field.editable && !field.field.structured && !field.fromText && field.own === null,
    state: stateOf(view.status),
    day: view.fields.map((value) => dayIn(words(value))).find((day) => day !== null) ?? null,
  };
}

export function rootLines(type: RootType, views: readonly RootView[]): RootLine[] {
  const key = shownKey(type, views);
  return views.map((view) => lineOf(view, key));
}
