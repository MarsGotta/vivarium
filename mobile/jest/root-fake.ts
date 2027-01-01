// A space in memory for the page of a root: it keeps the properties of one root and applies the changes as the engine tells them
// apart, refusing a write made on another revision.
import type { PropertyView, RootPageData, RootProperties, TemplateView, UsedProperty } from '@engine/bindings';

import type { RootWrite } from '@ui/rules/roots/root-writes';
import catalogue from '../__tests__/payloads/roots/roots.json';
import views from '../__tests__/payloads/roots/root-views.json';
import pages from '../__tests__/payloads/roots/pages.json';

export const NORA = 'roots/characters/nora.md';
export const IRIS = 'roots/characters/iris.md';

type Reviewed = { tag: 'Done'; inner: { json: string } } | { tag: 'Stale' } | { tag: 'Failed'; inner: { detail: string } };
const done = (value: unknown = null): Reviewed => ({ tag: 'Done', inner: { json: JSON.stringify(value) } });

const emptyProperty = (name: string, holds: string): PropertyView => ({ name, holds, values: [], options: [] });

function applied(properties: PropertyView[], change: Exclude<RootWrite, { kind: 'describe' }>): PropertyView[] {
  if (change.kind === 'add') return [...properties, emptyProperty(change.name, change.holds)];
  if (change.kind === 'remove') return properties.filter((one) => one.name !== change.name);
  if (change.kind === 'connect' || change.kind === 'disconnect' || change.kind === 'label') return properties;
  return properties.map((one) => {
    if (one.name !== change.name) return one;
    if (change.kind === 'put') return { ...one, values: [...one.values.filter((value) => value.since !== change.value.since || value.who !== change.value.who), change.value] };
    if (change.kind === 'replace') return { ...one, values: one.values.map((value, at) => (at === change.index ? change.value : value)) };
    if (change.kind === 'removeValue') return { ...one, values: one.values.filter((_, at) => at !== change.index) };
    return one;
  });
}

export function fakeSpace(options: { properties?: PropertyView[]; templates?: TemplateView[]; unknownTemplate?: boolean; page?: Partial<RootPageData> } = {}) {
  const state = {
    round: 1,
    description: '',
    /** The text of the file is another one by the time hers is written. */
    textMoved: false,
    unread: [] as string[],
    properties: options.properties ?? (pages.properties as unknown as RootProperties).properties,
    connections: [] as RootProperties['connections'],
    templates: options.templates ?? (pages.templates as unknown as TemplateView[]),
  };
  const told = (): RootProperties => ({
    revision: `r${state.round}`,
    properties: state.properties,
    connections: state.connections,
    label: [],
    unread: state.unread,
    template: options.unknownTemplate ? null : 'Character',
    unknownTemplate: options.unknownTemplate ?? false,
  });
  const dropped: string[] = [];
  const writes: { method: string; args: unknown[] }[] = [];
  const write = (method: string, args: unknown[]) => writes.push({ method, args });
  const on = (base: string, run: () => unknown): Reviewed => {
    if (base !== `r${state.round}`) return { tag: 'Stale' };
    state.round += 1;
    return done(run());
  };
  const space = {
    recordVersion: () => undefined,
    catchUpCloud: () => undefined,
    roots: () => JSON.stringify(catalogue),
    root: (_: string, id: string) => {
      const read = (views as unknown as Record<string, { summary: { aliases: string[] } } | undefined>)[id];
      return JSON.stringify(read && { ...read, summary: { ...read.summary, aliases: read.summary.aliases.filter((name) => !dropped.includes(name)) } });
    },
    saveRootText: (_: string, root: string, base: string, edits: string) => {
      write('saveRootText', [root, base, JSON.parse(edits)]);
      return state.textMoved ? ({ tag: 'Stale' } as Reviewed) : done({});
    },
    rootRelations: () => '[]',
    relationScenes: () => JSON.stringify({ members: [], scenes: 0, groups: [] }),
    rootMentions: () => 'null',
    rootProperties: () => JSON.stringify(told()),
    rootPage: () => JSON.stringify({ ...(pages.page as unknown as RootPageData), description: state.description, ...options.page }),
    usedProperties: () => JSON.stringify(pages.used as unknown as UsedProperty[]),
    templates: () => JSON.stringify(state.templates),
    species: () => JSON.stringify(pages.species),
    understandDate: () => 'null',
    mapEdge: () => JSON.stringify({ first: { person: true }, second: { person: true }, scenes: 4 }),
    createRootGroup: (...args: unknown[]) => void write('createRootGroup', args),
    changeRootProperty: (_: string, _root: string, base: string, json: string) => {
      write('changeRootProperty', [base, JSON.parse(json)]);
      return on(base, () => {
        const change = JSON.parse(json) as Exclude<RootWrite, { kind: 'describe' }>;
        state.properties = applied(state.properties, change);
        if (change.kind === 'connect') state.connections = [...state.connections, { with: change.with, labels: [{ value: change.label, since: change.since, branch: null as never }] }];
        return told();
      });
    },
    describeRoot: (_: string, _root: string, base: string, words: string) => {
      write('describeRoot', [base, words]);
      return on(base, () => ((state.description = words), `r${state.round}`));
    },
    removeRootProperty: (_: string, _root: string, base: string, name: string) => {
      write('removeRootProperty', [base, name]);
      return on(base, () => ((state.properties = state.properties.filter((one) => one.name !== name)), { properties: told(), undo: 'u1' }));
    },
    undoRootRemoval: (...args: unknown[]) => (write('undoRootRemoval', args), done()),
    createRoot: (...args: unknown[]) => (write('createRoot', args), JSON.stringify({ summary: { id: 'roots/characters/bruno.md' } })),
    addRootAlias: (...args: unknown[]) => (write('addRootAlias', args), done()),
    removeRootAlias: (_: string, root: string, alias: string) => {
      write('removeRootAlias', [root, alias]);
      dropped.push(alias);
      return on(`r${state.round}`, () => null);
    },
    renameRoot: (...args: unknown[]) => (write('renameRoot', args), done({})),
    createConnectionRoot: (...args: unknown[]) => (write('createConnectionRoot', args), done({ view: { summary: { id: 'x' } } })),
    createTemplate: (...args: unknown[]) => (write('createTemplate', args), done('nueva')),
    renameTemplate: (...args: unknown[]) => (write('renameTemplate', args), done()),
    arrangeTemplate: (...args: unknown[]) => (write('arrangeTemplate', args), done()),
    addTemplateProperty: (...args: unknown[]) => (write('addTemplateProperty', args), done()),
    changeTemplateProperty: (...args: unknown[]) => (write('changeTemplateProperty', args), done(3)),
    removeTemplateProperty: (...args: unknown[]) => (write('removeTemplateProperty', args), done()),
    previewTemplateHolds: () => JSON.stringify({ linked: 2, kept: 1, roots: 3 }),
    changeTemplateHolds: (...args: unknown[]) => (write('changeTemplateHolds', args), done()),
    deleteTemplate: (...args: unknown[]) => (write('deleteTemplate', args), done(5)),
    previewRootTemplate: () => JSON.stringify({ gains: ['Dónde está'], keeps: ['Edad'] }),
    changeRootTemplate: (...args: unknown[]) => (write('changeRootTemplate', args), done()),
    resetTemplate: (...args: unknown[]) => (write('resetTemplate', args), done()),
    copyTemplate: (...args: unknown[]) => (write('copyTemplate', args), done()),
    undoTemplateChange: (...args: unknown[]) => (write('undoTemplateChange', args), done()),
  };
  /** Another program writes the file: what was read is old. */
  const elsewhere = (properties: PropertyView[]) => {
    state.properties = properties;
    state.round += 1;
  };
  return { space, writes, state, elsewhere };
}
