// Every method of the bridge is one of three: a write that is told (`WRITES`), a call that is deliberately not (`QUIET`), or a read.
// A new method of the bridge fails here until it is placed, so no write can be left without its sync.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

import { QUIET, SYNCS, WRITES } from '../src/space/space-writes';

const READS = [
  'additionOptions', 'additionTarget', 'bookChanges', 'bookSummary', 'readNote', 'whoKnows', 'discoveries',
  'cloudArrived', 'cloudChange', 'cloudChanges', 'cloudDeletedTrees', 'cloudStatus', 'cloudWouldLose', 'findCloudCopy', 'githubCopies',
  'githubPage', 'githubSignIn', 'materialAddress', 'materialFile', 'materialUsage', 'missingBeside',
  'previewRootTemplate', 'previewTemplateHolds', 'rootMoments', 'rootPage', 'rootProperties', 'species', 'templates', 'understandDate', 'understandMoment', 'usedProperties',
  'aiQueue', 'approvedChanges', 'arrivals', 'arrivedPassages', 'bringInOffers', 'bringInView', 'broughtFrom', 'canonDocument', 'canonDocuments', 'canonSearch',
  'checkNorm', 'checkSpelling', 'cycleClose', 'deliveries', 'documentBytes', 'documentMarkdown', 'documentView', 'documents', 'folderOffers', 'guideView', 'leaving',
  'linkedSpace', 'macModels', 'macModelList', 'mapEdge', 'newTreeOptions',
  'newTreeOutline', 'notebook', 'openPart', 'outlineMoveCheck', 'openPlace', 'outputsFolder', 'partCover', 'partComments', 'partMentions', 'partStamp', 'partVersions', 'partWords', 'versionBlocks', 'phoneBase',
  'firstMentions', 'projectHealth', 'publishInfo', 'recentSearches', 'searchPage', 'searchRecheck', 'searchWork', 'storedConversation', 'relationScenes', 'resume', 'retiredEverywhere', 'root', 'rootKnowledge', 'rootMentions',
  'rootRelations', 'roots', 'spaceStatus', 'spellingSettings', 'spellingSuggestions', 'storyWarnings', 'syncState', 'unknownNames',
  'voice', 'voiceHistory', 'voiceSentences', 'whereWeAreView', 'workCalendar', 'workMap', 'workMetrics', 'workTimeline', 'workTree', 'workViews', 'works',
];

const sources = join(__dirname, '../../crates/mobile/src');
const camel = (name: string) => name.replace(/_(\w)/g, (_, letter: string) => letter.toUpperCase());
const methods = readdirSync(sources)
  .filter((file) => file.endsWith('.rs'))
  .flatMap((file) => [...readFileSync(join(sources, file), 'utf8').matchAll(/^ {4}pub (?:async )?fn (\w+)\s*\(\s*&self/gm)].map((found) => camel(found[1]!)));

test('every method of the bridge is a told write, a quiet call or a read', () => {
  const placed = [...Object.keys(WRITES), ...Object.keys(QUIET), ...READS];
  expect(methods.filter((name) => !placed.includes(name))).toEqual([]);
  expect(placed.filter((name) => !methods.includes(name))).toEqual([]);
});

test('every call that goes to the Mac with her space is watched for what it brings', () => {
  // The engine syncs inside these: `sync_with_mac` itself, and what asks for it before a request.
  const engine = readdirSync(sources)
    .filter((file) => file.endsWith('.rs'))
    .flatMap((file) => [...readFileSync(join(sources, file), 'utf8').matchAll(/^ {4}pub async fn (\w+)\s*\(\s*&self[\s\S]*?^ {4}\}/gm)])
    .filter((found) => /\.(sync_with_mac|ai_flush|ask_mac\w*)\s*\(/.test(found[0]))
    .map((found) => camel(found[1]!));
  expect([...SYNCS].sort()).toEqual(engine.sort());
});
