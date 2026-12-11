// Plain TypeScript, no framework: the cards of the roots metrics, worked out from what the index counted.
import type { RootMetrics, RootPair } from '../engine/bindings';

/** How many grouping branches in a row a root has to miss to be listed as one that has not been seen for a while. */
export const DORMANT_AFTER = 3;

export interface Dormant {
  readonly root: RootMetrics;
  readonly missed: number;
}

/** The roots that were named before and not in the latest `DORMANT_AFTER` grouping branches, the longest away first. */
export function dormantRoots(rows: readonly RootMetrics[], after = DORMANT_AFTER): Dormant[] {
  return rows
    .flatMap((root) => {
      let missed = 0;
      while (missed < root.presence.length && root.presence[root.presence.length - 1 - missed] === 'absent') missed += 1;
      const seenBefore = root.presence.slice(0, root.presence.length - missed).some((presence) => presence !== 'absent');
      return missed >= after && seenBefore ? [{ root, missed }] : [];
    })
    .sort((a, b) => b.missed - a.missed || a.root.name.localeCompare(b.root.name, 'es'))
    .slice(0, 4);
}

/** "Nora e Iris": the conjunction becomes «e» before a word that starts with the sound «i». */
export function pairName(pair: RootPair): string {
  const second = pair.secondName.trim().toLocaleLowerCase('es').normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const sound = /^(i|hi)(?![aeouy])/.test(second);
  return `${pair.firstName} ${sound ? 'e' : 'y'} ${pair.secondName}`;
}
