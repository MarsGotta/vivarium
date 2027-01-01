// The levels a work's sentences are made of, from what its species names (P28).
import type { SpeciesLevel, TypeInfo } from '../../engine/bindings';

/**
 * The levels from the outside in: a species may name kinds of branch that are no step of the division, and those are left
 * out by following what each type holds.
 */
export function chainOf(levels: readonly SpeciesLevel[], types: readonly TypeInfo[]): SpeciesLevel[] {
  const holds = (id: string): readonly string[] => types.find((type) => type.id === id)?.children ?? [];
  const chain: SpeciesLevel[] = [];
  let next: SpeciesLevel | undefined = levels[0];
  while (next && !chain.includes(next)) {
    chain.push(next);
    const inside = levels.filter((level) => holds(next?.id ?? '').includes(level.id) && !chain.includes(level));
    next = inside.find((level) => holds(level.id).length > 0) ?? inside.at(-1);
  }
  return chain;
}
