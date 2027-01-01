// What a change to a template or to the settings of the tree says, in the words their own screens use.
import { fill } from '../../copy/es';
import { levelsCopy } from '../../copy/levels';
import { proposedCopy as copy } from '../../copy/proposed';
import { propertiesCopy } from '../../copy/properties';
import { templatesCopy } from '../../copy/templates';
import type { ChangeItem, TemplateChange, TreeSetting } from '../../engine/bindings';
import { lowerFirst } from '../phrases';

type Names = ChangeItem['names'];
type Template<K extends TemplateChange['kind']> = Extract<TemplateChange, { kind: K }>;
type Say<K extends TemplateChange['kind']> = (template: string, change: Template<K>, names: Names) => string;

/** What a property holds, in the words a root's page offers. */
export function holdsSaid(holds: string): string {
  const kinds: Readonly<Record<string, { readonly label: string }>> = propertiesCopy.rootPage.kinds;
  return (Object.hasOwn(kinds, holds) ? kinds[holds]?.label : undefined) ?? holds;
}

const grouped = (line: string, group: string | null | undefined): string => (group ? fill(copy.templateGroup, { line, group }) : line);

function made({ title, group, from }: Template<'new'>, names: Names): string {
  const line = fill(copy.templateNew, { title });
  return grouped(from ? fill(copy.templateFrom, { line, from: names['from'] ?? from }) : line, group);
}

function changed(template: string, { name, to, help, options }: Template<'changeProperty'>): string {
  const said = [
    to == null ? '' : fill(copy.templateName, { template, name, to }),
    help == null ? '' : fill(copy.templateHelp, { template, name, help }),
    options == null ? '' : fill(copy.templateOptions, { template, name, options: options.join(', ') }),
  ];
  return said.filter(Boolean).join('\n');
}

const templateLines: { readonly [K in TemplateChange['kind']]: Say<K> } = {
  new: (_, change, names) => made(change, names),
  rename: (template, { title, group }) => grouped(fill(copy.templateRename, { template, title }), group),
  arrange: (template) => fill(copy.templateArrange, { template }),
  addProperty: (template, { name, holds }) => fill(copy.templateAdd, { template, name: fill(copy.kinded, { name, kind: holdsSaid(holds) }) }),
  changeProperty: changed,
  holds: (template, { name, holds }) => fill(copy.templateHolds, { template, name, kind: holdsSaid(holds) }),
  removeProperty: (template, { name }) => fill(copy.templateRemove, { template, name }),
  reset: (template) => fill(copy.templateReset, { template }),
};

export const templateLine = (change: TemplateChange, names: Names): string =>
  (templateLines[change.kind] as Say<TemplateChange['kind']>)(names['template'] ?? '', change, names);

/** That roots change too, and how many, as the templates page says it. */
function rewrittenRoots(change: TemplateChange, names: Names): readonly string[] {
  const count = names['roots'] ?? '';
  const one = count === '1';
  const templates = templatesCopy.templates;
  if (change.kind === 'changeProperty') return [one ? templates.renameOne : fill(templates.renameMany, { count })];
  return [one
    ? fill(templates.writtenOne, { template: lowerFirst(names['template'] ?? '') })
    : fill(templates.writtenMany, { count, group: lowerFirst(names['group'] ?? '') })];
}

/** What a change to a template writes besides what its line says. */
export function templateDetails(change: TemplateChange, names: Names): readonly string[] {
  if (names['roots']) return rewrittenRoots(change, names);
  if (change.kind === 'arrange') return change.places.map(({ name, shown }) => fill(shown ? copy.templateShown : copy.templateOffered, { name }));
  if (change.kind !== 'addProperty') return [];
  return [change.help ?? '', (change.options ?? []).join(', ')].filter(Boolean);
}

const settings = levelsCopy.treeSettings;
const article = (gender: string): string => (gender === 'feminine' ? levelsCopy.levels.la : levelsCopy.levels.el);
const valued = (pattern: string, value: string | null | undefined, said: Readonly<Record<string, string>>): string =>
  value == null ? '' : fill(pattern, { value: said[value] ?? value });
const namedAs = (pattern: string, name: string | null | undefined): string => (name == null ? '' : fill(pattern, { name }));

function dials({ numbers, outlineName, materialName, released, goesOut, dash }: Extract<TreeSetting, { kind: 'set' }>): readonly string[] {
  return [
    valued(copy.numbers, numbers, { '3.2': settings.numbered, none: settings.unnumbered }),
    namedAs(copy.outlineName, outlineName),
    namedAs(copy.materialName, materialName),
    valued(copy.released, released, { together: settings.together, installments: settings.installments }),
    valued(copy.goesOut, goesOut, { all: settings.all, text: settings.text }),
    valued(copy.dash, dash, { list: settings.list, dialogue: settings.dialogue }),
  ];
}

function levelSaid({ singular, plural, gender, numbered }: Extract<TreeSetting, { kind: 'level' }>, level: string): readonly string[] {
  return [
    singular == null ? '' : fill(copy.levelName, { level, name: singular }),
    plural == null ? '' : fill(copy.levelPlural, { level, name: plural }),
    gender == null ? '' : fill(copy.levelSays, { level, article: article(gender) }),
    numbered == null ? '' : fill(numbered ? copy.levelNumbered : copy.levelUnnumbered, { level }),
  ];
}

export function treeLine(setting: TreeSetting, names: Names): string {
  if (setting.kind === 'addLevel') {
    const { singular, plural, gender, numbered } = setting;
    const line = fill(copy.levelNew, { singular, plural, article: article(gender) });
    return fill(numbered ? copy.levelNumbered : copy.levelUnnumbered, { level: line });
  }
  const said = setting.kind === 'set' ? dials(setting) : levelSaid(setting, names['level'] ?? '');
  return said.filter(Boolean).join('\n');
}

export function templateWords(change: TemplateChange): string | null {
  if (change.kind === 'new' || change.kind === 'rename') return change.title;
  if (change.kind === 'addProperty') return change.name;
  return change.kind === 'changeProperty' ? (change.to ?? change.help ?? null) : null;
}

export function treeWords(setting: TreeSetting): string | null {
  if (setting.kind === 'set') return setting.outlineName ?? setting.materialName ?? null;
  return setting.singular ?? null;
}
