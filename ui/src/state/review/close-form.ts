import { effect, untracked } from '@angular/core';
import type { CloseProposal } from '../../engine/bindings';
import { type HeldForm, type HeldPlace, heldForm } from '../library/held-forms';

/** Her words for a change proposed for her files: what it should say instead, or why she turns it down. */
export interface CloseForm {
  readonly kind: 'accept' | 'reject';
  readonly text: string;
}

/** The form of a proposed change, held until she decides the change or cancels. */
export function closeForm(proposal: () => CloseProposal, place: () => HeldPlace): HeldForm<CloseForm | null> {
  const form = heldForm<CloseForm | null>(() => `close/${proposal().id}`, place, null);
  effect(() => {
    if (proposal().status !== 'pending') untracked(() => form.drop());
  });
  return form;
}
