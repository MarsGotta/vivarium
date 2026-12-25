import type { KnowsCell, KnowsPerson, KnowsSecret } from '../../engine/bindings';

/** The crossing she chose: a secret, a person, and what that person knows of it. */
export interface Chosen {
  readonly secret: KnowsSecret;
  readonly person: KnowsPerson;
  readonly cell: KnowsCell;
}
