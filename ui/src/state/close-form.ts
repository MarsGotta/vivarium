import { effect, untracked } from '@angular/core';
import type { CloseProposal } from '../engine/bindings';
import { restoreLineEndings } from '../rules/close-proposal';
import { type HeldForm, type HeldPlace, heldForm } from './held-forms';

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

/** The form with what its field says now, keeping the line endings of the text she is changing. */
export function withText(form: CloseForm, value: string): CloseForm {
  return { ...form, text: form.kind === 'accept' ? restoreLineEndings(form.text, value) : value };
}
