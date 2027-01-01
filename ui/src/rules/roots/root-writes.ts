// Plain TypeScript, no framework: what a change to a root's header touches, and whether it can still be made once the file
// has moved on. A change that names a value by its place is only safe while the values of that piece are the same.
import type { PropertyChange, RootProperties } from '../../engine/bindings';
import { sameName } from './properties';

/** One change waiting to be written: to the root's properties and connections, or to the line that says what it is. */
export type RootWrite = PropertyChange | { readonly kind: 'describe'; readonly words: string };

/** A root as the page had it: what its header says, and its line. */
export interface RootSeen {
  readonly data: RootProperties;
  readonly description: string;
}

/** `apply` over the file as it is now; `done`, it already says so; `clash`, somebody else changed the same piece. */
export type Verdict = 'apply' | 'done' | 'clash';

/** The piece a change touches: a property with all its values and options, a connection, the label or the line. */
function piece(write: RootWrite, seen: RootSeen): unknown {
  const property = (name: string): unknown => seen.data.properties.find((one) => sameName(one.name, name)) ?? null;
  switch (write.kind) {
    case 'describe':
      return seen.description;
    case 'connect':
    case 'disconnect':
      return seen.data.connections.find((one) => one.with === write.with) ?? null;
    case 'label':
      return seen.data.label;
    case 'rename':
      return [property(write.name), property(write.to)];
    default:
      return property(write.name);
  }
}

/** The connection already says, from the same moment, what was about to be written on it. */
function alreadySaid(write: RootWrite, now: RootSeen): boolean {
  if (write.kind !== 'connect') return false;
  const labels = now.data.connections.find((one) => one.with === write.with)?.labels ?? [];
  return labels.some((label) => label.value === write.label && (label.since ?? null) === write.since);
}

export function verdict(write: RootWrite, had: RootSeen, now: RootSeen): Verdict {
  if (JSON.stringify(piece(write, had)) === JSON.stringify(piece(write, now))) return 'apply';
  return alreadySaid(write, now) ? 'done' : 'clash';
}
