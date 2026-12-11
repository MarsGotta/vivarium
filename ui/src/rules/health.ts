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
  }
}

/** How to put right what a project health check found. */
export function fixOfFinding(finding: HealthFinding): string {
  if (finding.kind !== 'brokenLink') return copy.fixes[finding.kind];
  const fix = finding.editable ? copy.fixes.brokenLink : copy.fixInFile;
  return fill(fix, { target: finding.target, path: finding.rootId });
}
