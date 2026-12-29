import type { Division } from '../../rules/divisions';
import type { TreeDraft } from '../../engine/bindings';
import { level, type LevelDraft } from '../../rules/level-form';

/** What she has typed for a new tree: its details, the conversation about its seed, and the message she has not sent. */
export interface TreeForm {
  readonly name: string;
  readonly kitId: string;
  readonly form: string;
  /** How a free tree is divided: which division she picked, and its levels from the outside in. */
  readonly division: Division;
  readonly levels: readonly LevelDraft[];
  readonly conversation: TreeDraft | null;
  readonly message: string;
}

export type { Division };

export const NO_TREE: TreeForm = { name: '', kitId: '', form: '', division: 'solo', levels: [level('Texto', 'Textos')], conversation: null, message: '' };

/** The form of a tree left for later. */
export function formOf(draft: TreeDraft): TreeForm {
  const { name, kitId, form } = draft.details;
  const levels = (draft.details.levels ?? []).map((one) => ({ ...one, proposed: false }));
  return { ...NO_TREE, name, kitId, form, ...(levels.length ? { division: 'own' as const, levels } : {}), conversation: draft, message: '' };
}
