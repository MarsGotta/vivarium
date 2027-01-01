import type { Division } from '../../../rules/tree/divisions';
import type { TreeDraft } from '../../../engine/bindings';
import { level, type LevelDraft } from '../../../rules/tree/level-form';

/** What she has typed for a new tree: its details, the conversation about its seed, and the messages of hers with no answer yet. */
export interface TreeForm {
  readonly name: string;
  readonly kitId: string;
  readonly form: string;
  /** How a free tree is divided: which division she picked, and its levels from the outside in. */
  readonly division: Division;
  readonly levels: readonly LevelDraft[];
  readonly conversation: TreeDraft | null;
  /** The one she has not sent. */
  readonly message: string;
  /** The one she sent, until its answer comes: with none, it goes back to the field. */
  readonly asked: string;
}

export type { Division };

export const NO_TREE: TreeForm = { name: '', kitId: '', form: '', division: 'solo', levels: [level('Texto', 'Textos')], conversation: null, message: '', asked: '' };

/** The form of a tree left for later. */
export function formOf(draft: TreeDraft): TreeForm {
  const { name, kitId, form } = draft.details;
  const levels = (draft.details.levels ?? []).map((one) => ({ ...one, proposed: false }));
  return { ...NO_TREE, name, kitId, form, ...(levels.length ? { division: 'own' as const, levels } : {}), conversation: draft, message: '' };
}
