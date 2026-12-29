// What the page of a root and the templates ask of the bridge: the desktop's payloads as JSON text, parsed with the desktop's own
// types. A write is refused as `Moved` when the file changed since it was read, and as an error when it was not taken.
import type {
  HoldsPreview,
  RemovedProperty,
  RootPageData,
  RootProperties,
  RootType,
  TemplateSwitch,
  TemplateView,
  Understanding,
  UsedProperty,
} from '@engine/bindings';
import type { RootFile } from '@ui/rules/root-writer';

import { outcomeOf, type ReviewedLike } from '../lib/review-bridge';

export interface PagesSpace {
  root(work: string, root: string): string;
  saveRootText(work: string, root: string, base: string, blocks: string): ReviewedLike;
  createRootGroup(work: string, type: string, name: string): void;
  linkedSpace?(): string | null | undefined;
  rootProperties(work: string, root: string): string;
  rootPage(work: string, root: string): string;
  usedProperties(work: string): string;
  understandDate(work: string, key: string, text: string): string;
  understandMoment(work: string, text: string): string;
  changeRootProperty(work: string, root: string, base: string, change: string): ReviewedLike;
  describeRoot(work: string, root: string, base: string, words: string): ReviewedLike;
  addRootAlias(work: string, root: string, alias: string): ReviewedLike;
  removeRootAlias(work: string, root: string, alias: string): ReviewedLike;
  renameRoot(work: string, root: string, base: string, name: string): ReviewedLike;
  removeRootProperty(work: string, root: string, base: string, name: string): ReviewedLike;
  undoRootRemoval(work: string, undo: string): ReviewedLike;
  createConnectionRoot(work: string, root: string, base: string, other: string): ReviewedLike;
  createRoot(work: string, type: string, name: string, today: string): string;
  templates(work: string): string;
  species(work: string): string;
  createTemplate(work: string, title: string, group: string | undefined, from: string | undefined): ReviewedLike;
  renameTemplate(work: string, id: string, title: string, group: string | undefined): ReviewedLike;
  arrangeTemplate(work: string, id: string, places: string): ReviewedLike;
  addTemplateProperty(work: string, id: string, edit: string): ReviewedLike;
  changeTemplateProperty(work: string, id: string, name: string, edit: string): ReviewedLike;
  removeTemplateProperty(work: string, id: string, name: string): ReviewedLike;
  previewTemplateHolds(work: string, id: string, name: string, holds: string): string;
  changeTemplateHolds(work: string, id: string, name: string, holds: string): ReviewedLike;
  deleteTemplate(work: string, id: string): ReviewedLike;
  previewRootTemplate(work: string, root: string, id: string): string;
  changeRootTemplate(work: string, root: string, id: string): ReviewedLike;
  resetTemplate(work: string, id: string): ReviewedLike;
  copyTemplate(work: string, id: string, to: string): ReviewedLike;
  undoTemplateChange(work: string): ReviewedLike;
}

/** The file changed since it was read: nothing was written. */
export class Moved extends Error {}

/** The payload of a write, or why nothing was written. */
export function done<T>(reviewed: ReviewedLike): T {
  const outcome = outcomeOf<T>(reviewed);
  if (outcome.kind === 'done') return outcome.value;
  if (outcome.kind === 'stale') throw new Moved('stale');
  throw new Error(outcome.detail);
}

const parse = <T>(json: string): T => JSON.parse(json) as T;

export const readProperties = (space: PagesSpace, work: string, root: string): RootProperties => parse(space.rootProperties(work, root));
export const readPage = (space: PagesSpace, work: string, root: string): RootPageData => parse(space.rootPage(work, root));
export const readUsed = (space: PagesSpace, work: string): UsedProperty[] => parse(space.usedProperties(work));
export const readTemplates = (space: PagesSpace, work: string): TemplateView[] => parse(space.templates(work));
export const readSpecies = (space: PagesSpace, work: string): { title: string } => parse(space.species(work));
export const readHolds = (space: PagesSpace, work: string, id: string, name: string, holds: string): HoldsPreview =>
  parse(space.previewTemplateHolds(work, id, name, holds));
export const readSwitch = (space: PagesSpace, work: string, root: string, id: string): TemplateSwitch => parse(space.previewRootTemplate(work, root, id));
export const readMoment = (space: PagesSpace, work: string, text: string): Understanding | null => parse(space.understandMoment(work, text));
export const readDate = (space: PagesSpace, work: string, key: string, text: string): Understanding | null => parse(space.understandDate(work, key, text));
export type { RootType };

/** One root's file, as the shared writer asks for it. `clash` is the refusal that asks her. */
export function rootFile(space: PagesSpace, work: string, root: string, clash: () => Error): RootFile {
  return {
    read: async () => ({ data: readProperties(space, work, root), description: readPage(space, work, root).description }),
    change: async (base, write) => done(space.changeRootProperty(work, root, base, JSON.stringify(write))),
    describe: async (base, words) => done(space.describeRoot(work, root, base, words)),
    remove: async (base, name) => done<RemovedProperty>(space.removeRootProperty(work, root, base, name)),
    stale: (error) => error instanceof Moved,
    clash,
  };
}
