import { es, fill } from '../copy/es';
import type { HealthFinding } from '../engine/bindings';

const copy = es.health;

/** What a project health check found, in a line. */
export function describeFinding(finding: HealthFinding): string {
  switch (finding.kind) {
    case 'missingFile':
    case 'malformedRoot':
      return fill(copy[finding.kind], { path: finding.path });
    case 'brokenLink':
      return fill(copy.brokenLink, { name: finding.rootName });
    case 'repeatedAlias':
      return fill(copy.repeatedAlias, { alias: finding.alias, roots: finding.roots.join(', ') });
    case 'ignoredType':
      return fill(copy.ignoredType, { id: finding.id });
    case 'connectionDown':
    case 'dictationModelPartial':
    case 'indexStale':
      return rowOfFinding(finding).title;
  }
}

/** How to put right what a project health check found. */
export function fixOfFinding(finding: HealthFinding): string {
  switch (finding.kind) {
    case 'brokenLink': {
      const fix = finding.editable ? copy.fixes.brokenLink : copy.fixInFile;
      return fill(fix, { target: finding.target, path: finding.rootId });
    }
    case 'connectionDown':
    case 'dictationModelPartial':
    case 'indexStale':
      return rowOfFinding(finding).detail;
    default:
      return copy.fixes[finding.kind];
  }
}

/** A finding as a row of the Settings list draws it: what it is, and what is the matter. */
export function rowOfFinding(finding: HealthFinding): { title: string; detail: string } {
  const rows = copy.rows;
  switch (finding.kind) {
    case 'missingFile':
      return { title: rows.missingFile, detail: fill(rows.missingFileDetail, { path: finding.path }) };
    case 'malformedRoot':
      return { title: rows.malformedRoot, detail: fill(rows.malformedRootDetail, { path: finding.path }) };
    case 'brokenLink':
      return { title: rows.brokenLink, detail: fill(rows.brokenLinkDetail, { name: finding.rootName, target: finding.target }) };
    case 'repeatedAlias':
      return { title: rows.repeatedAlias, detail: fill(rows.repeatedAliasDetail, { alias: finding.alias, roots: finding.roots.join(' y ') }) };
    case 'ignoredType':
      return { title: rows.ignoredType, detail: fill(rows.ignoredTypeDetail, { id: finding.id }) };
    case 'connectionDown': {
      const names = rows.connectionDown[finding.service] as Readonly<Record<string, string>>;
      return { title: names[finding.problem] ?? rows.connections, detail: rows.connectionDownDetail };
    }
    case 'dictationModelPartial':
      return { title: rows.dictationPartial, detail: rows.dictationPartialDetail };
    case 'indexStale':
      return { title: rows.indexStale, detail: rows.indexStaleDetail };
  }
}
