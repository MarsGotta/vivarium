// Every method of the bridge is one of three: a write that is told (`WRITES`), a call that is deliberately not (`QUIET`), or a read.
// A new method of the bridge fails here until it is placed, so no write can be left without its sync.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

import { QUIET, WRITES } from '../src/lib/space-writes';

const READS = [
  'aiQueue', 'bringInOffers', 'bringInView', 'broughtFrom', 'canonDocument', 'canonDocuments', 'canonSearch', 'checkNorm', 'checkSpelling',
  'cycleClose', 'documentBytes', 'documentMarkdown', 'documentView', 'documents', 'guideView', 'linkedSpace', 'macModels', 'mapEdge', 'newTreeOptions',
  'newTreeOutline', 'notebook', 'openPart', 'partComments', 'partMentions', 'partStamp', 'partVersions', 'partWords', 'phoneBase',
  'projectHealth', 'publishInfo', 'relationScenes', 'resume', 'retiredEverywhere', 'root', 'rootKnowledge', 'rootMentions',
  'rootRelations', 'roots', 'spaceStatus', 'spellingSettings', 'spellingSuggestions', 'storyWarnings', 'syncState', 'unknownNames',
  'voice', 'whereWeAreView', 'workCalendar', 'workMap', 'workMetrics', 'workTimeline', 'workTree', 'works',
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
