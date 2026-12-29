// The Spanish copy of the interface. Every user-facing string lives in `copy/`, none inline in a component.
// Kit words (episodio, capítulo, parte…) never appear: they come from the kit's data with each level.
// One file per area, merged here, so that two areas never edit the same lines: a string is still read as
// `es.<namespace>.<key>`.
import type { Gender } from '../engine/bindings';
import type { ByGender } from './gender';
import { propertiesCopy } from './properties';
import { templatesCopy } from './templates';
import { rootsCopy } from './roots';
import { workspaceCopy } from './workspace';
import { outsideCopy } from './outside';
import { agentsCopy } from './agents';
import { canonCopy } from './canon';
import { materialCopy } from './material';
import { languageCopy } from './language';
import { textMenuCopy } from './text-menu';
import { settingsCopy } from './settings';
import { libraryCopy } from './library';
import { scenesCopy } from './scenes';
import { editorCopy } from './editor';
import { blocksCopy } from './blocks';
import { styleCopy } from './style';
import { decisionsCopy } from './decisions';
import { notebookCopy } from './notebook';
import { outlineCopy } from './outline';
import { publicationCopy } from './publication';
import { storyChecksCopy } from './story-checks';
import { storyCopy } from './story';
import { secondReadingCopy } from './second-reading';
import { presenceCopy } from './presence';
import { memoryCopy } from './memory';
import { trayCopy } from './tray';
import { viewsCopy } from './views';
import { cloudCopy } from './cloud';
import { waitsCopy } from './waits';
import { insertCopy } from './insert';
import { mediaCopy } from './media';
import { rootMediaCopy } from './root-media';
import { documentsCopy } from './documents';
import { whereWeAreCopy } from './where-we-are';
import { viewMarksCopy } from './view-marks';
import { metricsCopy } from './metrics';
import { toneGuideCopy } from './tone-guide';
import { outlineViewsCopy } from './outline-views';
import { searchCopy } from './search';
import { levelsCopy } from './levels';

export type { ByGender } from './gender';

export const es = {
  ...metricsCopy,
  ...propertiesCopy,
  ...templatesCopy,
  ...rootsCopy,
  ...workspaceCopy,
  ...outsideCopy,
  ...materialCopy,
  ...agentsCopy,
  ...canonCopy,
  ...languageCopy,
  ...cloudCopy,
  ...textMenuCopy,
  ...settingsCopy,
  ...libraryCopy,
  ...scenesCopy,
  ...editorCopy,
  ...blocksCopy,
  ...styleCopy,
  ...decisionsCopy,
  ...notebookCopy,
  ...outlineCopy,
  ...publicationCopy,
  ...storyChecksCopy,
  ...storyCopy,
  ...secondReadingCopy,
  ...presenceCopy,
  ...memoryCopy,
  ...trayCopy,
  ...viewsCopy,
  ...waitsCopy,
  ...insertCopy,
  ...mediaCopy,
  ...rootMediaCopy,
  ...documentsCopy,
  ...whereWeAreCopy,
  ...viewMarksCopy,
  ...toneGuideCopy,
  ...outlineViewsCopy,
  ...searchCopy,
  ...levelsCopy,
} as const;

/** Replaces each `{name}` of a copy string with its value. */
export function fill(template: string, values: Readonly<Record<string, string>>): string {
  return template.replace(/\{(\w+)\}/g, (whole, name: string) => values[name] ?? whole);
}

/** The form of a gendered phrase that agrees with the kit's gender for a level. */
export function agree(forms: ByGender, gender: Gender): string {
  return forms[gender];
}
