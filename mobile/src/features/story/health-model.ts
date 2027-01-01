// Salud: what the project asks to have put right, in the words of the desktop's `ui/src/rules/story/health.ts`. Nothing here is a score and
// nothing is red: a warning shows as a quiet dot, and only what asks for a fix shows at all.
import type { HealthFinding } from '@engine/bindings';
import { healthItems, type HealthItem } from '@ui/rules/story/health';
import { fill } from '@ui/copy/es';

import { healthCopy } from '../../copy/notebook-copy';

export function parseHealth(json: string): HealthFinding[] {
  return JSON.parse(json) as HealthFinding[];
}

/** What the phone can do about an item itself. */
export type Fix =
  | { readonly kind: 'alias'; readonly alias: string; readonly choices: readonly { readonly rootId: string; readonly root: string }[] }
  | { readonly kind: 'rebuild' };

export interface HealthRow {
  readonly key: string;
  readonly text: string;
  readonly fix: Fix | null;
}

/** The kinds the phone cannot read: they depend on the connections and the dictation model, which live on the Mac. */
function onThePhone(finding: HealthFinding): boolean {
  return finding.kind !== 'connectionDown' && finding.kind !== 'dictationModelPartial';
}

function fixOf(item: HealthItem): Fix | null {
  const finding = item.finding;
  if (item.members) return null;
  if (finding.kind === 'repeatedAlias') {
    return { kind: 'alias', alias: finding.alias, choices: finding.roots.map((root, at) => ({ root, rootId: finding.rootIds[at] ?? '' })) };
  }
  if (finding.kind === 'indexStale') return { kind: 'rebuild' };
  return null;
}

/** One row for each distinct problem of the tree, said as the Mac says it. */
export function healthRows(findings: readonly HealthFinding[], work: string): HealthRow[] {
  return healthItems(findings.filter(onThePhone), work).map((item) => ({ key: item.key, text: item.text, fix: fixOf(item) }));
}

/** «Salud · 1 aviso», «Salud · 3 avisos». */
export function healthTitle(count: number): string {
  return count === 1 ? healthCopy.one : fill(healthCopy.many, { n: String(count) });
}

/** «1 aviso», for the row of Tú; nothing when nothing asks for a fix. */
export function healthMeta(count: number): string | undefined {
  if (count === 0) return undefined;
  return count === 1 ? healthCopy.rowOne : fill(healthCopy.rowMany, { n: String(count) });
}
