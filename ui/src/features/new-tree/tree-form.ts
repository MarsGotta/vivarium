import type { TreeDraft } from '../../engine/bindings';

/** What she has typed for a new tree: its details, the conversation about its seed, and the message she has not sent. */
export interface TreeForm {
  readonly name: string;
  readonly kitId: string;
  readonly form: string;
  readonly conversation: TreeDraft | null;
  readonly message: string;
}

export const NO_TREE: TreeForm = { name: '', kitId: '', form: '', conversation: null, message: '' };

/** The form of a tree left for later. */
export function formOf(draft: TreeDraft): TreeForm {
  const { name, kitId, form } = draft.details;
  return { name, kitId, form, conversation: draft, message: '' };
}
